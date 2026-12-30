// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 simple dialog: a title and a list of choices, taken with one tap.
//!
//! ```rust,ignore
//! OverlayHost::new(page).overlay(
//!     SimpleDialog::new(&self.account, "Account", cx.listener(Self::keep))
//!         .item(DialogOption::new("work", "Work").selected(true).on_click(work))
//!         .item(DialogOption::new("home", "Home").on_click(home)),
//! )
//! ```
//!
//! The app closes the dialog from the click of a choice. The title is the theme's
//! [`DialogTitle`](crate::theme::DialogTitle).
//!
//! <https://m3.material.io/components/dialogs/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`DialogTokens`], and [`ListTokens`] for the choices.
//!
//! [`DialogTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/DialogTokens.kt
//! [`ListTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ListTokens.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, DismissEvent, ElementId, SharedString, Window, div, prelude::*, px, rems,
};

use super::row::{Look, Row};
use crate::icon;
use crate::overlay::{OnDismiss, Overlay, OverlayState};
use crate::pressable::border;
use crate::theme::Theme;

/// Padding inside the container.
const PADDING: f32 = 24.0;
/// Room between the title and the choices.
const GAP: f32 = 16.0;
/// The smallest height of a choice.
const OPTION: f32 = 56.0;
/// Room between the icon and the label.
const ICON_GAP: f32 = 16.0;
/// Label size and line.
const TEXT: (f32, f32) = (1.0, 1.5);

/// One choice of a [`SimpleDialog`].
#[derive(IntoElement)]
pub struct DialogOption {
    id: ElementId,
    row: Row,
    selected: Option<bool>,
}

impl DialogOption {
    /// A choice that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            row: Row::new(label),
            selected: None,
        }
    }

    /// An SVG drawn before the label.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.row.icon = Some(path.into());
        self
    }

    /// Whether it is the current one; a tick marks it.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.row.disabled = disabled;
        self
    }

    /// Runs on release, by touch, enter, space or a screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.row.on_click = Some(Rc::new(on_click));
        self
    }
}

impl RenderOnce for DialogOption {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let (label, icons) = if self.row.disabled {
            let grey = colors.on_surface.opacity(0.38);
            (grey, grey)
        } else if self.selected == Some(true) {
            (colors.primary, colors.primary)
        } else {
            (colors.on_surface, colors.on_surface_variant)
        };
        if let (Some(selected), None) = (self.selected, &self.row.icon) {
            // The others keep the room of the tick.
            let tick = if selected { icon::CHECK } else { "" };
            self.row.icon = Some(tick.into());
        }
        let look = Look {
            radius: 0.0,
            height: OPTION,
            start: PADDING,
            end: PADDING,
            gap: ICON_GAP,
            text: TEXT,
            label,
            icons,
            trailing: icons,
            fill: None,
            ring: colors.primary,
        };
        self.row
            .draw(self.id, Role::Button, &look)
            .when_some(self.selected, |element, selected| {
                element.aria_selected(selected)
            })
    }
}

/// A list of choices that interrupts. Give it to an `OverlayHost`.
pub struct SimpleDialog<'a> {
    state: &'a OverlayState,
    content: Content,
    on_dismiss: OnDismiss,
}

#[derive(IntoElement)]
struct Content {
    title: SharedString,
    options: Vec<DialogOption>,
}

impl<'a> SimpleDialog<'a> {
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
                options: Vec::new(),
            },
            on_dismiss: Rc::new(on_dismiss),
        }
    }

    /// Add a choice.
    pub fn item(mut self, option: DialogOption) -> Self {
        self.content.options.push(option);
        self
    }
}

impl From<SimpleDialog<'_>> for Overlay {
    fn from(dialog: SimpleDialog<'_>) -> Self {
        let title = dialog.content.title.clone();
        Overlay::new(dialog.state, title, dialog.content, dialog.on_dismiss)
    }
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let title = Theme::text(cx).dialog_title;
        let radius = Theme::shapes(cx).dialog;
        div()
            .debug_selector(|| "dialog".into())
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .py(px(PADDING))
            .rounded(px(radius))
            .bg(colors.surface_container_high)
            .child(
                div()
                    .px(px(PADDING))
                    .pb(px(GAP))
                    .debug_selector(|| "dialog-title".into())
                    .text_size(rems(title.size()))
                    .line_height(rems(title.line()))
                    .font_weight(title.weight)
                    .text_color(colors.on_surface)
                    .child(self.title),
            )
            .children(self.options)
            .children(border(Theme::get(cx).borders.dialog, radius, &colors))
    }
}

#[cfg(test)]
mod tests;
