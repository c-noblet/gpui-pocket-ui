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
//! <https://m3.material.io/components/dialogs/specs>

use std::rc::Rc;

use gpui::{App, ClickEvent, DismissEvent, SharedString, Window, div, prelude::*, px, rems};

use crate::material::button::{Button, Variant};
use crate::overlay::{OnDismiss, Overlay, OverlayState};
use crate::pressable::OnClick;
use crate::theme::Theme;

/// Corner radius of the container.
const RADIUS: f32 = 28.0;
/// Padding inside the container.
const PADDING: f32 = 24.0;
/// Room between the title and the text.
const GAP: f32 = 16.0;
/// Room between two actions.
const ACTION_GAP: f32 = 8.0;
/// Title size and line, in rems so that they follow the text size.
const TITLE_SIZE: f32 = 1.5;
const TITLE_LINE: f32 = 2.0;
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
    dismiss: Option<(SharedString, OnClick)>,
    confirm: Option<(SharedString, OnClick)>,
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
                dismiss: None,
                confirm: None,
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
        self.content.dismiss = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// The action that does it.
    pub fn confirm(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.content.confirm = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// Whether a tap on the scrim dismisses it; it does by default.
    pub fn scrim_dismisses(mut self, dismisses: bool) -> Self {
        self.scrim_dismisses = dismisses;
        self
    }
}

impl From<Dialog<'_>> for Overlay {
    fn from(dialog: Dialog<'_>) -> Self {
        let title = dialog.content.title.clone();
        Overlay::new(dialog.state, title, dialog.content, dialog.on_dismiss)
            .scrim_dismisses(dialog.scrim_dismisses)
    }
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let action = |id: &'static str, action: Option<(SharedString, OnClick)>| {
            action.map(|(label, on_click)| {
                let mut button = Button::new(id, label).variant(Variant::Text);
                button.set_on_click(on_click);
                button
            })
        };

        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .p(px(PADDING))
            .rounded(px(RADIUS))
            .bg(colors.surface_container_high)
            .child(
                div()
                    .text_size(rems(TITLE_SIZE))
                    .line_height(rems(TITLE_LINE))
                    .text_color(colors.on_surface)
                    .child(self.title),
            )
            .children(self.body.map(|body| {
                div()
                    .text_size(rems(BODY_SIZE))
                    .line_height(rems(BODY_LINE))
                    .text_color(colors.on_surface_variant)
                    .child(body)
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(ACTION_GAP))
                    .children(action("dialog-dismiss", self.dismiss))
                    .children(action("dialog-confirm", self.confirm)),
            )
    }
}

#[cfg(test)]
mod tests;
