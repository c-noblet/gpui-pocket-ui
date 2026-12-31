// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 full screen dialog: a task of its own, with a cross, a title, one action
//! and what the app puts under them.
//!
//! ```rust,ignore
//! OverlayHost::new(page).overlay(
//!     FullScreenDialog::new(&self.event, "New event", "Close", cx.listener(Self::keep))
//!         .action("Save", cx.listener(Self::save))
//!         .child(self.name.clone()),
//! )
//! ```
//!
//! The title stays on one line and is cut after a whole word, with "…"; a screen reader
//! gets the whole of it. When the action does not fit beside the title, it goes under
//! the row, over the whole width.
//!
//! <https://m3.material.io/components/dialogs/specs>
//!
//! androidx.compose.material3 has no full screen dialog. The top bar takes the numbers of
//! its small app bar (Apache-2.0), [`AppBarSmallTokens`].
//!
//! [`AppBarSmallTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/AppBarSmallTokens.kt

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, DismissEvent, Div, Entity, FontWeight, Hsla, Pixels, SharedString,
    Window, canvas, div, prelude::*, px, rems,
};

use crate::icon::{self, Icon};
use crate::material::button::{Button, Variant};
use crate::material::words::line_width;
use crate::overlay::{OnDismiss, Overlay, OverlayState, Placement};
use crate::pressable::{OnClick, TARGET};
use crate::theme::{Colors, Theme};

/// The smallest height of the top bar.
const BAR: f32 = 64.0;
/// Room at the ends of the top bar.
const BAR_PADDING: f32 = 4.0;
/// Padding of what is under the bar.
const PADDING: f32 = 24.0;
/// Title size and line, in rems so that they follow the text size.
const TITLE_SIZE: f32 = 1.375;
const TITLE_LINE: f32 = 1.75;
/// What a text button adds to the width of its label: its padding and its focus ring.
const ACTION_AROUND: f32 = 32.0;

/// A dialog over the whole window. Give it to an `OverlayHost`.
pub struct FullScreenDialog<'a> {
    state: &'a OverlayState,
    content: Content,
}

#[derive(IntoElement)]
struct Content {
    title: SharedString,
    close: SharedString,
    on_dismiss: OnDismiss,
    action: Option<(SharedString, OnClick)>,
    children: Vec<AnyElement>,
    fill: Option<fn(&Colors) -> Hsla>,
}

impl<'a> FullScreenDialog<'a> {
    /// `close` is what a screen reader says for the cross. `on_dismiss` runs for the
    /// cross, Back and escape; it closes `state`, or asks first.
    pub fn new(
        state: &'a OverlayState,
        title: impl Into<SharedString>,
        close: impl Into<SharedString>,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            content: Content {
                title: title.into(),
                close: close.into(),
                on_dismiss: Rc::new(on_dismiss),
                action: None,
                children: Vec::new(),
                fill: None,
            },
        }
    }

    /// The role behind the whole dialog, `surface` without it.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.content.fill = Some(fill);
        self
    }

    /// The action at the end of the top bar.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.content.action = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// Add something under the top bar. It scrolls.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content.children.push(child.into_any_element());
        self
    }
}

impl From<FullScreenDialog<'_>> for Overlay {
    fn from(dialog: FullScreenDialog<'_>) -> Self {
        let title = dialog.content.title.clone();
        let backdrop = dialog.content.fill.unwrap_or(|colors| colors.surface);
        let on_dismiss = dialog.content.on_dismiss.clone();
        Overlay::new(dialog.state, title, dialog.content, on_dismiss)
            .placement(Placement::Full)
            .scrim_dismisses(false)
            .backdrop(backdrop)
    }
}

/// `title` if it fits in `room`, else its first words and "…". A first word that does
/// not fit is left whole, for the line to cut.
fn fitted(title: SharedString, room: Pixels, window: &Window) -> SharedString {
    let wide = |text: &str| line_width(text, TITLE_SIZE, FontWeight::NORMAL, window);
    if wide(&title) <= room {
        return title;
    }
    let ends = title
        .char_indices()
        .filter(|(_, c)| c.is_whitespace())
        .map(|(at, _)| at);
    ends.filter_map(|end| title.get(..end))
        .map(|start| format!("{}…", start.trim_end()))
        .take_while(|cut| wide(cut) <= room)
        .last()
        .map_or(title.clone(), SharedString::from)
}

/// Whether the action named `label` goes beside the whole title, in `room`.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn beside(title: &str, label: &str, room: Pixels, window: &Window, cx: &App) -> bool {
    let text = Theme::text(cx).button;
    let title = line_width(title, TITLE_SIZE, FontWeight::NORMAL, window);
    let label = line_width(label, text.size(), text.weight, window);
    title + (label + px(ACTION_AROUND)).max(px(TARGET)) <= room
}

/// Keeps how wide the bar is drawn, and draws again when that changed.
fn measure(width: Entity<Option<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let drawn = Some(bounds.size.width);
            if *width.read(cx) != drawn {
                window.defer(cx, move |_, app| {
                    width.update(app, |width, context| {
                        *width = drawn;
                        context.notify();
                    });
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

/// The cross, the title and the action.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn bar(
    title: SharedString,
    close: Button,
    action: Option<(SharedString, OnClick)>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let width = window.use_keyed_state("full-dialog-width", cx, |_, _| None::<Pixels>);
    let wide = width.read(cx).unwrap_or(window.viewport_size().width);
    // What the padding of the bar and of the title, and the cross, leave.
    let room = wide - px(4.0 * BAR_PADDING + TARGET);
    let below = action
        .as_ref()
        .is_some_and(|(label, _)| !beside(&title, label, room, window, cx));
    let action = action.map(|(label, on_click)| {
        let mut button = Button::new("full-dialog-action", label).variant(Variant::Text);
        button.set_on_click(on_click);
        button
    });
    let (at_end, under) = if below {
        (None, action.map(Button::full_width))
    } else {
        (action, None)
    };
    let title = div()
        .debug_selector(|| "full-dialog-title".into())
        .flex_1()
        .min_w_0()
        .px(px(BAR_PADDING))
        .text_size(rems(TITLE_SIZE))
        .line_height(rems(TITLE_LINE))
        .truncate()
        .child(fitted(title, room, window));
    let row = div()
        .flex()
        .items_center()
        .min_h(px(BAR))
        .child(close)
        .child(title)
        .children(at_end.map(|button| div().flex_none().child(button)));
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .px(px(BAR_PADDING))
        .child(measure(width))
        .child(row)
        .children(under)
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let on_dismiss = self.on_dismiss;
        let close = Button::icon("full-dialog-close", Icon::new(icon::CLOSE, self.close))
            .on_click(move |_, over, app| on_dismiss(&DismissEvent, over, app));

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .bg(self.fill.map_or(colors.surface, |fill| fill(&colors)))
            .text_color(colors.on_surface)
            .child(bar(self.title, close, self.action, window, cx))
            .child(
                div()
                    .id("full-dialog-body")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(PADDING))
                    .children(self.children),
            )
    }
}

#[cfg(test)]
mod tests;
