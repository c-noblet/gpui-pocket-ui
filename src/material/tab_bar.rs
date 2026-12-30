// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 tabs: the sections of a screen, primary or secondary.
//!
//! ```rust,ignore
//! TabBar::new("trip-tabs", "Trip")
//!     .tab(Tab::new("flights", "Flights").selected(true).on_click(flights))
//!     .tab(Tab::new("hotels", "Hotels").on_click(hotels));
//! ```
//!
//! The tabs share the width; a [`TabBar::scrollable`] bar gives each its own and scrolls.
//! Left and right arrows move the focus between tabs.
//!
//! <https://m3.material.io/components/tabs/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`PrimaryNavigationTabTokens`], [`SecondaryNavigationTabTokens`], [`Tab.kt`] and
//! [`TabRow.kt`].
//!
//! [`PrimaryNavigationTabTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/PrimaryNavigationTabTokens.kt
//! [`SecondaryNavigationTabTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SecondaryNavigationTabTokens.kt
//! [`Tab.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Tab.kt
//! [`TabRow.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/TabRow.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, Div, ElementId, FocusHandle, FontWeight, Hsla, KeyDownEvent, MouseButton,
    Pixels, SharedString, Stateful, Window, div, prelude::*, px, rems,
};

use super::badge::{self, BadgeVariant, mark};
use super::pan::hold;
use super::words::widest_word;
use crate::icon::glyph;
use crate::pressable::{OnClick, TARGET, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Height of a tab with a label alone, then with an icon too.
const HEIGHT: f32 = 48.0;
const ICON_HEIGHT: f32 = 72.0;
/// Least width of a tab in a scrollable bar.
const MIN_WIDTH: f32 = 90.0;
/// Padding beside the label.
const SIDE: f32 = 16.0;
/// Thickness of the indicator of a primary, then of a secondary tab.
const INDICATOR: [f32; 2] = [3.0, 2.0];
/// Least width of a primary indicator.
const INDICATOR_WIDTH: f32 = 24.0;
/// What `pressable` keeps around what is drawn: its gap and its focus ring.
const INSET: f32 = 4.0;
/// Label size and line, in rems so that they follow the text size.
const LABEL: (f32, f32) = (0.875, 1.25);
/// Opacity of a disabled tab's content.
const DISABLED: f32 = 0.38;

/// Which of the two kinds of tabs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TabBarVariant {
    /// The main sections of a screen.
    #[default]
    Primary,
    /// Sections inside one of them.
    Secondary,
}

/// One tab of a [`TabBar`].
pub struct Tab {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    badge: Option<SharedString>,
    selected: bool,
    disabled: bool,
    on_click: Option<OnClick>,
}

impl Tab {
    /// A tab that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    /// An SVG over the label.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// A count after the label, spoken after it.
    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(text.into());
        self
    }

    /// Whether its section is shown.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs on release, by touch, enter, space or a screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }
}

/// The sections of a screen. The app owns which one is selected.
#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    label: SharedString,
    variant: TabBarVariant,
    scrollable: bool,
    tabs: Vec<Tab>,
    fill: Option<fn(&Colors) -> Hsla>,
}

impl TabBar {
    /// `label` names the tabs to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: TabBarVariant::Primary,
            scrollable: false,
            tabs: Vec::new(),
            fill: None,
        }
    }

    /// Primary or secondary.
    pub fn variant(mut self, variant: TabBarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Give each tab its own width, and scroll sideways.
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// The role behind the tabs, `surface` without it.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Add a tab.
    pub fn tab(mut self, tab: Tab) -> Self {
        self.tabs.push(tab);
        self
    }
}

fn content(variant: TabBarVariant, tab: &Tab, colors: &Colors) -> Hsla {
    if tab.disabled {
        return colors.on_surface.opacity(DISABLED);
    }
    match (tab.selected, variant) {
        (true, TabBarVariant::Primary) => colors.primary,
        (true, TabBarVariant::Secondary) => colors.on_surface,
        (false, _) => colors.on_surface_variant,
    }
}

/// The label, its icon over it and its badge after it.
fn face(
    icon: Option<SharedString>,
    label: SharedString,
    badge: Option<SharedString>,
    color: Hsla,
    colors: &Colors,
) -> Div {
    let badge = badge.map(|text| mark(text, BadgeVariant::Alert, colors));
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .min_w_0()
        .max_w_full()
        .text_color(color)
        .children(icon.map(|path| glyph(path, color, None)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(INSET))
                .max_w_full()
                .child(
                    div()
                        .min_w_0()
                        .text_center()
                        .text_size(rems(LABEL.0))
                        .line_height(rems(LABEL.1))
                        .child(label),
                )
                .children(badge),
        )
}

/// The least a tab can be without cutting a word or its badge.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn least(tab: &Tab, window: &Window) -> Pixels {
    let word = |text: &str, size| widest_word(text, size, FontWeight::NORMAL, window);
    let badge = tab
        .badge
        .as_ref()
        .map_or(px(0.0), |text| badge::width(text, window) + px(INSET));
    (word(&tab.label, LABEL.0) + badge + px(2.0 * SIDE)).max(px(TARGET))
}

fn draw(variant: TabBarVariant, height: f32, tab: Tab, colors: &Colors) -> Stateful<Div> {
    let color = content(variant, &tab, colors);
    let spoken: SharedString = match &tab.badge {
        Some(badge) => format!("{}, {badge}", tab.label).into(),
        None => tab.label.clone(),
    };
    let line = |thickness: f32| {
        div()
            .absolute()
            .bottom(px(-INSET))
            .h(px(thickness))
            .bg(colors.primary)
    };
    let mut face = face(tab.icon, tab.label, tab.badge, color, colors);
    let mut drawn = div()
        .relative()
        .flex()
        .items_stretch()
        .justify_center()
        .w_full()
        .min_w_0()
        .min_h(px(height - 2.0 * INSET))
        .px(px(SIDE - INSET))
        .when(!tab.disabled, |drawn| {
            drawn.child(state_layer(color).rounded_none())
        });
    if tab.selected {
        match variant {
            // As wide as what it underlines.
            TabBarVariant::Primary => {
                face = face.relative().min_w(px(INDICATOR_WIDTH)).child(
                    line(INDICATOR[0])
                        .left_0()
                        .right_0()
                        .rounded_t(px(INDICATOR[0])),
                );
            }
            TabBarVariant::Secondary => {
                drawn = drawn.child(line(INDICATOR[1]).left(px(-INSET)).right(px(-INSET)));
            }
        }
    }

    pressable(
        tab.id,
        Role::Tab,
        spoken,
        tab.disabled,
        colors.primary,
        tab.on_click,
    )
    .aria_selected(tab.selected)
    .rounded_none()
    .child(drawn.child(face))
}

/// Left and right move the focus, and keep it in the bar.
fn arrows(bar: &FocusHandle, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    type Step = fn(&mut Window, &mut App);
    let (step, back): (Step, Step) = match event.keystroke.key.as_str() {
        "right" => (Window::focus_next, Window::focus_prev),
        "left" => (Window::focus_prev, Window::focus_next),
        _ => return,
    };
    step(window, cx);
    if !bar.contains_focused(window, cx) {
        back(window, cx);
    }
    cx.stop_propagation();
}

impl RenderOnce for TabBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, app| app.focus_handle())
            .read(cx)
            .clone();
        let has_icon = self.tabs.iter().any(|tab| tab.icon.is_some());
        let height = if has_icon { ICON_HEIGHT } else { HEIGHT };
        let (variant, scrollable) = (self.variant, self.scrollable);
        // Fixed tabs are all as wide as the one that needs the most.
        let room = self
            .tabs
            .iter()
            .map(|tab| least(tab, window))
            .fold(px(TARGET), Pixels::max);
        let tabs = self.tabs.into_iter().map(|tab| {
            let tab = draw(variant, height, tab, &colors);
            if scrollable {
                tab.flex_none().min_w(px(MIN_WIDTH))
            } else {
                tab.flex_grow(1.0)
                    .flex_shrink(0.0)
                    .flex_basis(room)
                    .max_w_full()
            }
        });
        let selector = self.id.clone();
        let arrowed = focus.clone();
        let row = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::TabList)
            .aria_label(self.label)
            .track_focus(&focus)
            .on_mouse_down(MouseButton::Left, |_, pressed, _| pressed.prevent_default())
            .on_key_down(move |event, keyed, app| arrows(&arrowed, event, keyed, app))
            .flex()
            .w_full()
            // Fixed tabs scroll too, once a large text no longer fits.
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .children(tabs);

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .bg(self.fill.map_or(colors.surface, |fill| fill(&colors)))
            .child(hold(div().w_full().child(row)))
            .child(div().h(px(1.0)).bg(colors.outline_variant))
    }
}

#[cfg(test)]
mod tests;
