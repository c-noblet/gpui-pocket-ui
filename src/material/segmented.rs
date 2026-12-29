// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Segmented Button.
use gpui::{Hsla, MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px, rgb};

use super::list_tile::{ClickHandler, ListTileDensity};
use super::theme::{MaterialTheme, TRANSPARENT, color};

// ═══════════════════════════════════════════════════════════════════════════════
//  SegmentedButton
// ═══════════════════════════════════════════════════════════════════════════════

/// The selection mode for a segmented button group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SegmentedButtonMode {
    /// Single-select mode — exactly one segment is selected at a time.
    #[default]
    Single,
    /// Multi-select mode — any number of segments can be toggled.
    Multi,
}

/// Internal descriptor for a single segment.
struct SegmentEntry {
    /// Icon text (empty = no icon).
    icon: String,
    /// Label text.
    label: String,
    /// Whether this segment is currently selected.
    selected: bool,
    /// Click handler.
    on_click: ClickHandler,
    /// Whether this segment is disabled.
    disabled: bool,
}

/// A Material Design 3 **Segmented Button** group.
///
/// Segmented buttons help people select options, switch views, or sort
/// elements. They can be single-select (like radio buttons) or
/// multi-select (like checkboxes).
///
/// # Layout
///
/// ```text
/// ┌─────────┬─────────┬─────────┐
/// │ ✓ Day   │  Week   │  Month  │
/// └─────────┴─────────┴─────────┘
/// ```
///
/// Selected segments have a filled background with a check icon prefix.
/// The segments share equal width and are visually connected with shared
/// borders.
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::segmented::SegmentedButton;
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// // Single-select
/// let segments = SegmentedButton::new(theme)
///     .segment("", "Day", current == 0, cx.listener(|this, _, _, cx| { this.view = 0; cx.notify(); }))
///     .segment("", "Week", current == 1, cx.listener(|this, _, _, cx| { this.view = 1; cx.notify(); }))
///     .segment("", "Month", current == 2, cx.listener(|this, _, _, cx| { this.view = 2; cx.notify(); }));
///
/// // Multi-select with icons
/// let filters = SegmentedButton::new(theme)
///     .multi()
///     .segment("$", "Budget", has_budget, |_, _, _| {})
///     .segment("⭐", "Favorites", has_fav, |_, _, _| {})
///     .segment("📍", "Nearby", has_nearby, |_, _, _| {});
/// ```
pub struct SegmentedButton {
    theme: MaterialTheme,
    mode: SegmentedButtonMode,
    segments: Vec<SegmentEntry>,
    density: ListTileDensity,
}

impl SegmentedButton {
    /// Create a new single-select segmented button group.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            mode: SegmentedButtonMode::Single,
            segments: Vec::new(),
            density: ListTileDensity::Standard,
        }
    }

    /// Switch to multi-select mode.
    pub fn multi(mut self) -> Self {
        self.mode = SegmentedButtonMode::Multi;
        self
    }

    /// Set the density mode (affects segment height).
    pub fn density(mut self, density: ListTileDensity) -> Self {
        self.density = density;
        self
    }

    /// Add a segment with an optional icon, label, selection state, and handler.
    ///
    /// Pass an empty string for `icon` to omit the icon.
    pub fn segment(
        mut self,
        icon: impl Into<String>,
        label: impl Into<String>,
        selected: bool,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.segments.push(SegmentEntry {
            icon: icon.into(),
            label: label.into(),
            selected,
            on_click: Box::new(on_click),
            disabled: false,
        });
        self
    }

    /// Add a disabled segment.
    pub fn disabled_segment(mut self, icon: impl Into<String>, label: impl Into<String>) -> Self {
        self.segments.push(SegmentEntry {
            icon: icon.into(),
            label: label.into(),
            selected: false,
            on_click: Box::new(|_, _, _| {}),
            disabled: true,
        });
        self
    }
}

impl IntoElement for SegmentedButton {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(
        clippy::arithmetic_side_effects,
        clippy::too_many_lines,
        reason = "baseline"
    )]
    fn into_element(self) -> Self::Element {
        let t = self.theme;
        let count = self.segments.len();
        let seg_height = match self.density {
            ListTileDensity::Standard => 40.0,
            ListTileDensity::Compact => 32.0,
        };

        let mut row = div()
            .id("segmented-button")
            .flex()
            .flex_row()
            .items_center()
            .h(px(seg_height))
            .rounded(px(20.0))
            .border_1()
            .border_color(rgb(t.outline))
            .overflow_hidden();

        for (i, entry) in self.segments.into_iter().enumerate() {
            let is_first = i == 0;
            let _is_last = i == count - 1;

            let bg: Hsla = if entry.selected {
                color(t.secondary_container)
            } else {
                TRANSPARENT
            };

            let fg: Hsla = if entry.disabled {
                gpui::hsla(0.0, 0.0, 0.5, 0.38)
            } else if entry.selected {
                color(t.on_secondary_container)
            } else {
                color(t.on_surface)
            };

            let mut seg = div()
                .id(gpui::ElementId::Name(format!("seg-{i}").into()))
                .flex()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .h_full()
                .bg(bg)
                .text_sm()
                .text_color(fg)
                .cursor_pointer();

            // Minimum width per segment
            seg = seg.min_w(px(48.0)).px(px(12.0));

            // Inner border between segments (not on first)
            if !is_first {
                seg = seg.border_l_1().border_color(rgb(t.outline));
            }

            // Disabled state
            if entry.disabled {
                seg = seg.opacity(0.38);
            }

            // Check icon for selected segments
            if entry.selected {
                seg = seg.child(div().text_size(px(14.0)).child("✓"));
            }

            // Optional icon (only if not empty and not already showing check)
            if !entry.icon.is_empty() && !entry.selected {
                seg = seg.child(div().text_size(px(14.0)).child(entry.icon));
            }

            // Label
            seg = seg.child(entry.label);

            // Click handler
            if !entry.disabled {
                seg = seg.on_mouse_down(MouseButton::Left, entry.on_click);
            }

            row = row.child(seg);
        }

        row.into_element()
    }
}
