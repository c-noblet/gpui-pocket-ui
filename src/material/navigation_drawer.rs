// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 navigation drawer: the destinations of an app, standing beside the page
//! or over it.
//!
//! ```rust,ignore
//! let drawer = NavigationDrawer::new("mail", "Mail")
//!     .item(DrawerItem::new("inbox", "Inbox").selected(true).badge("24").on_click(inbox))
//!     .divider()
//!     .item(DrawerItem::new("sent", "Sent").on_click(sent));
//! // Standing, in a row beside the page:
//! div().flex().size_full().child(drawer).child(page);
//! // Or modal, closed by Back, escape and the scrim:
//! OverlayHost::new(page).overlay(drawer.modal(&self.drawer, cx.listener(Self::close)));
//! ```
//!
//! A standing drawer is 360 dp wide, and narrower when its parent is.
//!
//! <https://m3.material.io/components/navigation-drawer/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`NavigationDrawerTokens`] and [`NavigationDrawer.kt`].
//!
//! [`NavigationDrawerTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationDrawerTokens.kt
//! [`NavigationDrawer.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/NavigationDrawer.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, DismissEvent, ElementId, SharedString, Window, div, prelude::*, px, rems,
};

use super::badge::{BadgeVariant, mark};
use super::row::{Look, Row};
use crate::overlay::{Overlay, OverlayState, Placement};
use crate::theme::Theme;

/// The widest drawer.
const WIDTH: f32 = 360.0;
/// Corner radius of the far side of a modal drawer.
const RADIUS: f32 = 16.0;
/// Room beside the destinations.
const PADDING: f32 = 12.0;
/// Height of a destination, and of a headline.
const ITEM: f32 = 56.0;
/// Padding inside a destination.
const ITEM_START: f32 = 16.0;
const ITEM_END: f32 = 24.0;
/// Room between the icon and the label.
const ICON_GAP: f32 = 12.0;
/// Label and headline size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.875, 1.25);

/// One destination of a [`NavigationDrawer`].
#[derive(IntoElement)]
pub struct DrawerItem {
    id: ElementId,
    row: Row,
    badge: Option<SharedString>,
    selected: bool,
}

impl DrawerItem {
    /// A destination that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            row: Row::new(label),
            badge: None,
            selected: false,
        }
    }

    /// An SVG drawn before the label.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.row.icon = Some(path.into());
        self
    }

    /// A count at the end. It is spoken after the label.
    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(text.into());
        self
    }

    /// Whether it is where the app is.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

impl RenderOnce for DrawerItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let (label, fill) = if self.row.disabled {
            (colors.on_surface.opacity(0.38), None)
        } else if self.selected {
            (
                colors.on_secondary_container,
                Some(colors.secondary_container),
            )
        } else {
            (colors.on_surface_variant, None)
        };
        let look = Look {
            radius: ITEM / 2.0,
            height: ITEM,
            start: ITEM_START,
            end: ITEM_END,
            gap: ICON_GAP,
            text: TEXT,
            label,
            icons: label,
            fill,
            ring: colors.primary,
        };
        let mut row = self.row;
        row.badge = self.badge.map(|text| {
            let badge = mark(text.clone(), BadgeVariant::Alert, &colors);
            (text, Box::new(badge))
        });
        row.draw(self.id, Role::Button, &look)
            .aria_selected(self.selected)
    }
}

enum Entry {
    Item(DrawerItem),
    Headline(SharedString),
    Divider,
}

/// The destinations of an app.
#[derive(IntoElement)]
pub struct NavigationDrawer {
    id: ElementId,
    label: SharedString,
    entries: Vec<Entry>,
    modal: bool,
}

impl NavigationDrawer {
    /// `label` names it to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            entries: Vec::new(),
            modal: false,
        }
    }

    /// Add a title over a group of destinations.
    pub fn headline(mut self, text: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Headline(text.into()));
        self
    }

    /// Add a destination.
    pub fn item(mut self, item: DrawerItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// Add a line between two groups.
    pub fn divider(mut self) -> Self {
        self.entries.push(Entry::Divider);
        self
    }

    /// The same drawer over the page. `on_dismiss` runs for Back, escape and the scrim,
    /// and closes `state`.
    pub fn modal(
        mut self,
        state: &OverlayState,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Overlay {
        self.modal = true;
        let label = self.label.clone();
        Overlay::new(state, label, self, Rc::new(on_dismiss)).placement(Placement::Start)
    }
}

impl RenderOnce for NavigationDrawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let entries = self.entries.into_iter().map(|entry| match entry {
            Entry::Item(item) => item.into_any_element(),
            Entry::Headline(text) => div()
                .flex()
                .flex_none()
                .items_center()
                .min_h(px(ITEM))
                .px(px(ITEM_START))
                .text_size(rems(TEXT.0))
                .line_height(rems(TEXT.1))
                .text_color(colors.on_surface_variant)
                .child(div().min_w_0().child(text))
                .into_any_element(),
            Entry::Divider => div()
                .flex_none()
                .h(px(1.0))
                .mx(px(ITEM_START))
                .my(px(PADDING))
                .bg(colors.outline_variant)
                .into_any_element(),
        });
        let drawer = div()
            .id(self.id)
            .debug_selector(|| "drawer".into())
            .flex()
            .flex_col()
            .min_h_0()
            .h_full()
            .max_w(px(WIDTH))
            .overflow_y_scroll()
            .p(px(PADDING))
            .children(entries);
        if self.modal {
            // The overlay has the role and the name.
            drawer
                .flex_1()
                .rounded_r(px(RADIUS))
                .bg(colors.surface_container_low)
        } else {
            drawer
                .w(px(WIDTH))
                .role(Role::Navigation)
                .aria_label(self.label)
                .bg(colors.surface)
        }
    }
}

#[cfg(test)]
mod tests;
