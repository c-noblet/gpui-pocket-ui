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
//! [`Menu::header`] titles a group. A [`Submenu`] opens under its item, inside the same
//! menu: a phone has no room for a second menu beside the first. The app owns whether it
//! is open, and Back closes the whole menu.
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
use gpui::{
    App, ClickEvent, DismissEvent, ElementId, FontWeight, SharedString, Window, div, prelude::*,
    px, rems,
};

use super::row::{Look, Row};
use crate::a11y;
use crate::icon;
use crate::overlay::{OnDismiss, Overlay, OverlayState};
use crate::pressable::border;
use crate::theme::{Colors, Theme};

pub use crate::overlay::AnchorState as MenuAnchor;

/// The narrowest and the widest menu.
const MIN_WIDTH: f32 = 112.0;
const MAX_WIDTH: f32 = 280.0;
/// Room above the first item and below the last.
const PADDING_Y: f32 = 8.0;
/// The smallest height of an item.
const ITEM: f32 = 48.0;
/// Padding beside what an item shows.
const ITEM_PADDING: f32 = 12.0;
/// How much further the items of a submenu start.
const NESTED: f32 = 24.0;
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
    /// Under a [`Submenu`].
    nested: bool,
    /// One choice among the others, not a check box.
    single: bool,
    destructive: bool,
}

impl MenuItem {
    /// An item that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            row: Row::new(label),
            checked: None,
            nested: false,
            single: false,
            destructive: false,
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

    /// Make it one choice among the others, ticked when it is the current one.
    pub fn choice(mut self, current: bool) -> Self {
        self.single = true;
        self.checked(current)
    }

    /// Drawn in the error colours: what it does cannot be undone.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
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

fn look(
    colors: &Colors,
    icon: fn(&Colors) -> gpui::Hsla,
    disabled: bool,
    destructive: bool,
) -> Look {
    let paint = |color: gpui::Hsla| {
        if disabled {
            colors.on_surface.opacity(DISABLED)
        } else if destructive {
            colors.error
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
        icons: paint(icon(colors)),
        trailing: paint(colors.on_surface_variant),
        fill: None,
        ring: colors.primary,
    }
}

impl MenuItem {
    /// The measures and colours of its row.
    fn look(&self, colors: &Colors, icon: fn(&Colors) -> gpui::Hsla) -> Look {
        look(colors, icon, self.row.disabled, self.destructive)
    }
}

impl RenderOnce for MenuItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let mut look = self.look(&colors, Theme::roles(cx).icon);
        if self.nested {
            look.start += NESTED;
        }
        let role = match self.checked {
            Some(_) if self.single => Role::MenuItemRadio,
            Some(_) => Role::MenuItemCheckBox,
            None => Role::MenuItem,
        };
        if let Some(checked) = self.checked {
            // An unchecked item keeps the room of the tick.
            let tick = if checked { icon::CHECK } else { "" };
            self.row.icon = Some(tick.into());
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

/// An item of a [`Menu`] that opens more of them under it.
pub struct Submenu {
    header: MenuItem,
    expanded: bool,
    states: (SharedString, SharedString),
    items: Vec<MenuItem>,
}

impl Submenu {
    /// A closed one that shows `label`. A screen reader adds `open` to the label while
    /// the items are shown, and `closed` otherwise.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        open: impl Into<SharedString>,
        closed: impl Into<SharedString>,
    ) -> Self {
        Self {
            header: MenuItem::new(id, label),
            expanded: false,
            states: (open.into(), closed.into()),
            items: Vec::new(),
        }
    }

    /// An SVG drawn before the label.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.header = self.header.icon(path);
        self
    }

    /// Whether the items are shown.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Runs when its item is pressed. The app changes [`Submenu::expanded`].
    pub fn on_toggle(
        mut self,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.header = self.header.on_click(on_toggle);
        self
    }

    /// Add an action under it.
    pub fn item(mut self, mut item: MenuItem) -> Self {
        item.nested = true;
        self.items.push(item);
        self
    }
}

enum Entry {
    Item(MenuItem),
    Header(SharedString),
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

    /// Add a title over a group of actions.
    pub fn header(mut self, text: impl Into<SharedString>) -> Self {
        self.content.entries.push(Entry::Header(text.into()));
        self
    }

    /// Add an item that opens more of them.
    pub fn submenu(mut self, submenu: Submenu) -> Self {
        let Submenu {
            mut header,
            expanded,
            states,
            items,
        } = submenu;
        let (state, chevron) = if expanded {
            (states.0, icon::ARROW_DROP_DOWN)
        } else {
            (states.1, icon::CHEVRON)
        };
        header.row.state = Some(state);
        header.row.end_icon = Some(chevron.into());
        self.content.entries.push(Entry::Item(header));
        if expanded {
            self.content
                .entries
                .extend(items.into_iter().map(Entry::Item));
        }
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
        let radius = Theme::shapes(cx).menu;
        div()
            .debug_selector(|| "menu".into())
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .min_w(px(MIN_WIDTH))
            .max_w(px(MAX_WIDTH))
            .py(px(PADDING_Y))
            .rounded(px(radius))
            .bg(colors.surface_container)
            .shadow_md()
            .children(self.entries.into_iter().enumerate().map(|(index, entry)| {
                match entry {
                    Entry::Item(item) => item.into_any_element(),
                    Entry::Header(text) => a11y::text(("menu-header", index), text)
                        .flex_none()
                        .px(px(ITEM_PADDING))
                        .py(px(ICON_GAP))
                        .text_size(rems(TEXT.0))
                        .line_height(rems(TEXT.1))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(colors.on_surface_variant)
                        .into_any_element(),
                    Entry::Divider => div()
                        .flex_none()
                        .h(px(1.0))
                        .my(px(PADDING_Y))
                        .bg(colors.outline_variant)
                        .into_any_element(),
                }
            }))
            .children(border(Theme::get(cx).borders.menu, radius, &colors))
    }
}

#[cfg(test)]
mod tests;
