// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 menu: a short list of actions next to the element that opened it.
//!
//! The app keeps an [`OverlayState`] and a [`MenuAnchor`] per menu, wraps what opens it
//! and gives the menu to an `OverlayHost`:
//!
//! ```rust,ignore
//! let button = self.anchor.wrap(Button::new("edit", "Edit").on_click(cx.listener(Self::open)));
//! OverlayHost::new(page).overlay(
//!     Menu::new(&self.menu, &self.anchor, "Edit", cx.listener(Self::close))
//!         .item(MenuItem::new("copy", "Copy").on_click(cx.listener(Self::copy)))
//!         .divider()
//!         .item(MenuItem::new("wrap", "Wrap lines").checked(true)),
//! )
//! ```
//!
//! The app closes the menu from the click of an item. Tab and the up and down arrows move
//! between the items.
//!
//! <https://m3.material.io/components/menus/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`Menu.kt`] and [`MenuTokens`].
//!
//! [`Menu.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Menu.kt
//! [`MenuTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/MenuTokens.kt

use std::rc::Rc;

use gpui::accesskit::{Role, Toggled};
use gpui::{App, ClickEvent, DismissEvent, ElementId, SharedString, Window, div, prelude::*, px};

use super::row::{Look, Row};
use crate::icon;
use crate::overlay::{OnDismiss, Overlay, OverlayState};
use crate::theme::{Colors, Theme};

pub use crate::overlay::AnchorState as MenuAnchor;

/// Corner radius of the container.
const RADIUS: f32 = 4.0;
/// The narrowest and the widest menu.
const MIN_WIDTH: f32 = 112.0;
const MAX_WIDTH: f32 = 280.0;
/// Room above the first item and below the last.
const PADDING_Y: f32 = 8.0;
/// The smallest height of an item.
const ITEM: f32 = 48.0;
/// Padding beside what an item shows.
const ITEM_PADDING: f32 = 12.0;
/// Room between the icon and the label.
const ICON_GAP: f32 = 8.0;
/// Label size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.875, 1.25);
/// Opacity of disabled content.
const DISABLED: f32 = 0.38;

/// One action of a [`Menu`].
#[derive(IntoElement)]
pub struct MenuItem {
    id: ElementId,
    row: Row,
    checked: Option<bool>,
}

impl MenuItem {
    /// An item that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            row: Row::new(label),
            checked: None,
        }
    }

    /// An SVG drawn before the label. A checkable item draws its tick there instead.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.row.icon = Some(path.into());
        self
    }

    /// Text at the end, such as a shortcut.
    pub fn trailing(mut self, text: impl Into<SharedString>) -> Self {
        self.row.trailing = Some(text.into());
        self
    }

    /// Make it something that is on or off. The app changes it from `on_click`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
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

fn look(colors: &Colors, disabled: bool) -> Look {
    let paint = |color: gpui::Hsla| {
        if disabled {
            colors.on_surface.opacity(DISABLED)
        } else {
            color
        }
    };
    Look {
        radius: 0.0,
        height: ITEM,
        start: ITEM_PADDING,
        end: ITEM_PADDING,
        gap: ICON_GAP,
        text: TEXT,
        label: paint(colors.on_surface),
        icons: paint(colors.on_surface_variant),
        fill: None,
        ring: colors.primary,
    }
}

impl RenderOnce for MenuItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let look = look(&colors, self.row.disabled);
        let role = if self.checked.is_some() {
            Role::MenuItemCheckBox
        } else {
            Role::MenuItem
        };
        if self.checked == Some(true) {
            self.row.icon = Some(icon::CHECK.into());
        }
        // An unchecked item keeps the room of the tick.
        let blank = self.checked == Some(false);
        if blank {
            self.row.icon = Some(SharedString::default());
        }
        self.row
            .draw(self.id, role, &look)
            .when_some(self.checked, |element, checked| {
                element.aria_toggled(if checked {
                    Toggled::True
                } else {
                    Toggled::False
                })
            })
    }
}

enum Entry {
    Item(MenuItem),
    Divider,
}

#[derive(IntoElement)]
struct Content {
    entries: Vec<Entry>,
}

/// A list of actions over the page. Give it to an `OverlayHost`.
pub struct Menu<'a> {
    state: &'a OverlayState,
    anchor: &'a MenuAnchor,
    label: SharedString,
    content: Content,
    on_dismiss: OnDismiss,
}

impl<'a> Menu<'a> {
    /// `label` names it to screen readers. `on_dismiss` runs for Back, escape and a tap
    /// outside, and closes `state`.
    pub fn new(
        state: &'a OverlayState,
        anchor: &'a MenuAnchor,
        label: impl Into<SharedString>,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            anchor,
            label: label.into(),
            content: Content {
                entries: Vec::new(),
            },
            on_dismiss: Rc::new(on_dismiss),
        }
    }

    /// Add an action.
    pub fn item(mut self, item: MenuItem) -> Self {
        self.content.entries.push(Entry::Item(item));
        self
    }

    /// Add a line between two groups of actions.
    pub fn divider(mut self) -> Self {
        self.content.entries.push(Entry::Divider);
        self
    }
}

impl From<Menu<'_>> for Overlay {
    fn from(menu: Menu<'_>) -> Self {
        Overlay::new(menu.state, menu.label, menu.content, menu.on_dismiss)
            .role(Role::Menu)
            .placement(menu.anchor.placement())
    }
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        div()
            .debug_selector(|| "menu".into())
            .flex()
            .flex_col()
            .flex_none()
            .min_w(px(MIN_WIDTH))
            .max_w(px(MAX_WIDTH))
            .py(px(PADDING_Y))
            .rounded(px(RADIUS))
            .bg(colors.surface_container)
            .shadow_md()
            .children(self.entries.into_iter().map(|entry| {
                match entry {
                    Entry::Item(item) => item.into_any_element(),
                    Entry::Divider => div()
                        .flex_none()
                        .h(px(1.0))
                        .my(px(PADDING_Y))
                        .bg(colors.outline_variant)
                        .into_any_element(),
                }
            }))
    }
}

#[cfg(test)]
mod tests;
