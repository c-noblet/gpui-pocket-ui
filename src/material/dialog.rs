// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 basic dialog: a title, supporting text and up to two actions.
//!
//! ```rust,ignore
//! OverlayHost::new(page).overlay(
//!     Dialog::new(&self.discard, "Discard draft?", cx.listener(Self::keep))
//!         .body("The text will be lost.")
//!         .dismiss("Cancel", cancel)
//!         .confirm("Discard", discard),
//! )
//! ```
//!
//! **Options.** `destructive` draws the confirm action in the error colours;
//! `confirm_variant` and `dismiss_variant` say how much each action stands out (text
//! buttons by default). `child` puts a Component under the text, a text field for instance.
//!
//! ```rust,ignore
//! Dialog::new(&self.rename, "Rename", cx.listener(Self::keep))
//!     .child(self.name.clone())
//!     .dismiss("Cancel", cancel)
//!     .confirm("Rename", rename)
//!     .confirm_variant(Variant::Filled)
//! ```
//!
//! **Room.** The actions stay on screen and what is above them scrolls when the dialog is
//! taller than what the safe area and the keyboard leave; a focused field scrolls into
//! view. Under 240 dp of room the margin and the padding shrink, and when the room is also
//! 480 dp wide the actions sit at the right of the scrolling part.
//!
//! The title is the theme's [`DialogTitle`](crate::theme::DialogTitle), and
//! [`Theme::dialog_action_padding`](crate::theme::Theme) narrows the two actions.
//!
//! <https://m3.material.io/components/dialogs/specs>

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, DismissEvent, Div, ElementId, ScrollHandle, SharedString, Window,
    div, prelude::*, px, relative, rems,
};

use crate::a11y;
use crate::material::button::{Button, Variant};
use crate::material::scroll_page::answer_autoscroll;
use crate::material::text_field::AROUND;
use crate::overlay::{OnDismiss, Overlay, OverlayState, Room};
use crate::pressable::{OnClick, border};
use crate::theme::{Colors, DialogTitle, Theme};

/// Padding inside the container.
const PADDING: f32 = 24.0;
/// Room between the title and the text.
const GAP: f32 = 16.0;
/// Room between two actions.
const ACTION_GAP: f32 = 8.0;
/// Padding and gap in a low window, so that a title and a field of 48 dp fit above each
/// other in about 100 dp.
const LOW_PADDING_X: f32 = 16.0;
const LOW_PADDING_Y: f32 = 6.0;
const LOW_GAP: f32 = 4.0;
/// From this width of free room, in dp, the actions of a low dialog are beside the rest.
const WIDE_ROOM: f32 = 480.0;
/// The most of the width that actions beside the rest take.
const SIDE_ACTIONS: f32 = 0.6;
/// Text size and line.
const BODY_SIZE: f32 = 0.875;
const BODY_LINE: f32 = 1.25;

/// A question or a message that interrupts. Give it to an `OverlayHost`.
pub struct Dialog<'a> {
    state: &'a OverlayState,
    content: Content,
    on_dismiss: OnDismiss,
    scrim_dismisses: bool,
}

#[derive(IntoElement)]
struct Content {
    title: SharedString,
    body: Option<SharedString>,
    children: Vec<AnyElement>,
    dismiss: Action,
    confirm: Action,
    destructive: bool,
    room: Room,
}

/// One of the two buttons at the end.
struct Action {
    label: Option<(SharedString, OnClick)>,
    variant: Variant,
}

impl Default for Action {
    fn default() -> Self {
        Self {
            label: None,
            variant: Variant::Text,
        }
    }
}

impl<'a> Dialog<'a> {
    /// `on_dismiss` runs for Back, escape and the scrim, and closes `state`.
    pub fn new(
        state: &'a OverlayState,
        title: impl Into<SharedString>,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            content: Content {
                title: title.into(),
                body: None,
                children: Vec::new(),
                dismiss: Action::default(),
                confirm: Action::default(),
                destructive: false,
                room: Room::default(),
            },
            on_dismiss: Rc::new(on_dismiss),
            scrim_dismisses: true,
        }
    }

    /// The text under the title.
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.content.body = Some(body.into());
        self
    }

    /// The action that leaves things as they are.
    pub fn dismiss(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.content.dismiss.label = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// The action that does it.
    pub fn confirm(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.content.confirm.label = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// The confirm action is drawn in the error colours: what it does cannot be undone.
    pub fn destructive(mut self) -> Self {
        self.content.destructive = true;
        self
    }

    /// How the confirm action looks; a text button by default.
    pub fn confirm_variant(mut self, variant: Variant) -> Self {
        self.content.confirm.variant = variant;
        self
    }

    /// How the dismiss action looks; a text button by default.
    pub fn dismiss_variant(mut self, variant: Variant) -> Self {
        self.content.dismiss.variant = variant;
        self
    }

    /// Whether a tap on the scrim dismisses it; it does by default.
    pub fn scrim_dismisses(mut self, dismisses: bool) -> Self {
        self.scrim_dismisses = dismisses;
        self
    }
}

/// Children are drawn under the text, and scroll with it.
impl ParentElement for Dialog<'_> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.children.extend(elements);
    }
}

impl From<Dialog<'_>> for Overlay {
    fn from(dialog: Dialog<'_>) -> Self {
        let title = dialog.content.title.clone();
        let room = dialog.content.room.clone();
        Overlay::new(dialog.state, title, dialog.content, dialog.on_dismiss)
            .room(room)
            .scrim_dismisses(dialog.scrim_dismisses)
    }
}

impl Content {
    /// The title, the text and the children.
    fn above(
        (title, style): (SharedString, DialogTitle),
        body: Option<SharedString>,
        children: Vec<AnyElement>,
        low: bool,
        colors: &Colors,
    ) -> Div {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(if low { LOW_GAP } else { GAP }))
            .child(
                div()
                    .debug_selector(|| "dialog-title".into())
                    .text_size(rems(style.size()))
                    .line_height(rems(style.line()))
                    .font_weight(style.weight)
                    .text_color(colors.on_surface)
                    .child(title),
            )
            .children(body.map(|body| {
                a11y::text("dialog-body", body)
                    .text_size(rems(BODY_SIZE))
                    .line_height(rems(BODY_LINE))
                    .text_color(colors.on_surface_variant)
            }))
            .children(children)
    }
}

fn button(
    id: &'static str,
    action: Action,
    destructive: bool,
    padding: Option<f32>,
) -> Option<Button> {
    let (label, on_click) = action.label?;
    let mut button = Button::new(id, label).variant(action.variant);
    if destructive {
        button = button.destructive();
    }
    if let Some(padding) = padding {
        button.set_side_padding(padding);
    }
    button.set_on_click(on_click);
    Some(button)
}

/// `above` in a box that scrolls, and follows the field that is typed in.
fn scrolling(above: Div, key: ElementId, window: &mut Window, cx: &mut App) -> Div {
    let scroll = window
        .use_keyed_state(key, cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    div()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .min_w_0()
        .child(
            div()
                .id("dialog-scroll")
                .debug_selector(|| "dialog-scroll".into())
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .child(above),
        )
        .child(answer_autoscroll(scroll, px(AROUND)))
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let low = self.room.is_low();
        let beside = low && self.room.width() >= px(WIDE_ROOM);
        let key = ElementId::Name(format!("dialog-scroll-{}", self.title).into());
        let title = (self.title, Theme::text(cx).dialog_title);
        let above = Self::above(title, self.body, self.children, low, &colors);
        let above = scrolling(above, key, window, cx);
        let padding = Theme::get(cx).dialog_action_padding;
        let actions = div()
            .flex()
            .flex_none()
            .justify_end()
            .gap(px(ACTION_GAP))
            // One row in a low window: a second one would not fit.
            .when(!low, |element| element.flex_wrap())
            .children(button("dialog-dismiss", self.dismiss, false, padding))
            .children(button(
                "dialog-confirm",
                self.confirm,
                self.destructive,
                padding,
            ));

        let radius = Theme::shapes(cx).dialog;
        let outline = border(Theme::get(cx).borders.dialog, radius, &colors);
        let dialog = div()
            .debug_selector(|| "dialog".into())
            .relative()
            .flex()
            .min_h_0()
            .rounded(px(radius))
            .bg(colors.surface_container_high);
        let dialog = if low {
            dialog
                .gap(px(LOW_GAP))
                .px(px(LOW_PADDING_X))
                .py(px(LOW_PADDING_Y))
        } else {
            dialog.gap(px(GAP)).p(px(PADDING))
        };
        if beside {
            dialog.child(above.flex_1()).child(
                actions
                    .flex_shrink(1.0)
                    .min_w_0()
                    .max_w(relative(SIDE_ACTIONS))
                    .items_center(),
            )
        } else {
            dialog.flex_col().child(above).child(actions)
        }
        .children(outline)
    }
}

#[cfg(test)]
mod option_tests;
#[cfg(test)]
mod tests;
