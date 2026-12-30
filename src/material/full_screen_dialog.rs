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
//! <https://m3.material.io/components/dialogs/specs>
//!
//! androidx.compose.material3 has no full screen dialog. The top bar takes the numbers of
//! its small app bar (Apache-2.0), [`AppBarSmallTokens`].
//!
//! [`AppBarSmallTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/AppBarSmallTokens.kt

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, DismissEvent, Hsla, SharedString, Window, div, prelude::*, px,
    rems,
};

use crate::icon::{self, Icon};
use crate::material::button::{Button, Variant};
use crate::overlay::{OnDismiss, Overlay, OverlayState, Placement};
use crate::pressable::OnClick;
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

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let on_dismiss = self.on_dismiss;
        let close = Button::icon("full-dialog-close", Icon::new(icon::CLOSE, self.close))
            .on_click(move |_, over, app| on_dismiss(&DismissEvent, over, app));
        let action = self.action.map(|(label, on_click)| {
            let mut button = Button::new("full-dialog-action", label).variant(Variant::Text);
            button.set_on_click(on_click);
            button
        });

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .bg(self.fill.map_or(colors.surface, |fill| fill(&colors)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .min_h(px(BAR))
                    .px(px(BAR_PADDING))
                    .child(close)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px(px(BAR_PADDING))
                            .text_size(rems(TITLE_SIZE))
                            .line_height(rems(TITLE_LINE))
                            .text_color(colors.on_surface)
                            .child(self.title),
                    )
                    .children(action.map(|button| div().flex_none().max_w_1_2().child(button))),
            )
            .child(
                div()
                    .id("full-dialog-body")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(PADDING))
                    .text_color(colors.on_surface)
                    .children(self.children),
            )
    }
}

#[cfg(test)]
mod tests;
