// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The Material 3 FAB menu: a few actions over the floating action button, and a button
//! that closes them in its place.
//!
//! The app keeps an [`OverlayState`] and an [`AnchorState`] around its [`Fab`], opens the
//! state from the FAB and gives the menu to an `OverlayHost`:
//!
//! ```rust,ignore
//! let fab = self.anchor.wrap(Fab::new("add", Icon::new(icon::ADD, "Add")).on_click(open));
//! OverlayHost::new(page).overlay(
//!     FabMenu::new(&self.menu, &self.anchor, "Add", "Close", close)
//!         .item(FabMenuItem::new("note", icon::ADD, "Note").on_click(note)),
//! )
//! ```
//!
//! Back, escape and a touch outside close it too. The close button takes the place of the
//! FAB: hide the FAB while the state is open, or its corners show around it.
//!
//! <https://m3.material.io/components/fab-menu/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`FabMenuBaselineTokens`].
//!
//! [`FabMenuBaselineTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/FabMenuBaselineTokens.kt
//!
//! [`Fab`]: super::fab::Fab

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, Bounds, ClickEvent, DismissEvent, Div, ElementId, FontWeight, SharedString, Stateful,
    Window, div, point, prelude::*, px, rems, size,
};

use crate::icon::{CLOSE, glyph};
use crate::overlay::{AnchorState, OnDismiss, Overlay, OverlayState, Placement};
use crate::pressable::{OnClick, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Height of an item and of the close button.
const HEIGHT: f32 = 56.0;
/// Padding beside what an item shows, and between its icon and its label.
const PADDING: f32 = 24.0;
const GAP: f32 = 8.0;
/// Room between two items, and above the close button, less what `pressable` keeps.
const BETWEEN: f32 = 4.0;
const ABOVE: f32 = 8.0;
const INSET: f32 = 4.0;
const ICON: f32 = 24.0;
const CLOSE_ICON: f32 = 20.0;
/// Label size and line (title medium), in rems.
const LABEL: (f32, f32) = (1.0, 1.5);

/// One action of a [`FabMenu`].
pub struct FabMenuItem {
    id: ElementId,
    icon: SharedString,
    label: SharedString,
    on_click: Option<OnClick>,
}

impl FabMenuItem {
    /// An action with its icon and label.
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            label: label.into(),
            on_click: None,
        }
    }

    /// Runs on release. The app closes the menu from here.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }
}

/// The actions of a floating action button. Give it to an `OverlayHost`.
pub struct FabMenu<'a> {
    state: &'a OverlayState,
    anchor: &'a AnchorState,
    label: SharedString,
    content: Content,
}

#[derive(IntoElement)]
struct Content {
    close: SharedString,
    on_dismiss: OnDismiss,
    items: Vec<FabMenuItem>,
}

impl<'a> FabMenu<'a> {
    /// `label` names the menu and `close` the button that closes it. `anchor` wraps the
    /// floating action button. `on_dismiss` closes `state`.
    pub fn new(
        state: &'a OverlayState,
        anchor: &'a AnchorState,
        label: impl Into<SharedString>,
        close: impl Into<SharedString>,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            anchor,
            label: label.into(),
            content: Content {
                close: close.into(),
                on_dismiss: Rc::new(on_dismiss),
                items: Vec::new(),
            },
        }
    }

    /// Add an action; the first is at the top.
    pub fn item(mut self, item: FabMenuItem) -> Self {
        self.content.items.push(item);
        self
    }
}

/// The bottom edge of the button, so that the menu ends where the button does.
fn over(placement: Placement) -> Placement {
    let Placement::Anchored(button) = placement else {
        return placement;
    };
    let bottom = point(button.left(), button.bottom());
    Placement::Anchored(Bounds::new(bottom, size(button.size.width, px(0.0))))
}

impl From<FabMenu<'_>> for Overlay {
    fn from(menu: FabMenu<'_>) -> Self {
        let on_dismiss = menu.content.on_dismiss.clone();
        Overlay::new(menu.state, menu.label, menu.content, on_dismiss)
            .role(Role::Menu)
            .placement(over(menu.anchor.placement()))
    }
}

/// One action: a pill with its icon and label.
fn action(item: FabMenuItem, colors: &Colors) -> Stateful<Div> {
    let ink = colors.on_primary_container;
    let drawn = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(GAP))
        .min_w_0()
        .min_h(px(HEIGHT))
        .px(px(PADDING))
        .py(px(GAP))
        .rounded(px(HEIGHT / 2.0))
        .bg(colors.primary_container)
        .shadow_md()
        .child(state_layer(ink).rounded(px(HEIGHT / 2.0)))
        .child(glyph(item.icon, ink, Some(ICON)))
        .child(
            div()
                .min_w_0()
                .text_size(rems(LABEL.0))
                .line_height(rems(LABEL.1))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .child(item.label.clone()),
        );
    pressable(
        item.id,
        Role::MenuItem,
        item.label,
        false,
        colors.primary,
        item.on_click,
    )
    .flex_none()
    .rounded(px(HEIGHT / 2.0 + INSET))
    .mb(px(BETWEEN - 2.0 * INSET))
    .child(drawn)
}

/// The round button that closes the menu.
fn closer(label: SharedString, on_dismiss: OnDismiss, colors: &Colors) -> Stateful<Div> {
    let close: OnClick = Rc::new(move |_: &_, window: &mut Window, app: &mut App| {
        on_dismiss(&DismissEvent, window, app);
    });
    let drawn = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(HEIGHT))
        .rounded_full()
        .bg(colors.primary)
        .shadow_md()
        .child(state_layer(colors.on_primary))
        .child(glyph(CLOSE.into(), colors.on_primary, Some(CLOSE_ICON)));
    pressable(
        "fab-menu-close",
        Role::Button,
        label,
        false,
        colors.primary,
        Some(close),
    )
    .flex_none()
    .mt(px(ABOVE))
    .child(drawn)
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let actions: Vec<_> = self
            .items
            .into_iter()
            .map(|item| action(item, &colors))
            .collect();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .items_end()
            .children(actions)
            .child(closer(self.close, self.on_dismiss, &colors))
    }
}

#[cfg(test)]
mod tests;
