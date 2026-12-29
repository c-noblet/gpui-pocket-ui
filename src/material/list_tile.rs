// Modified by the shared fork (c-noblet/gpui-mobile).

#![allow(unused_imports, reason = "baseline")]
//! Material Design 3 List Tile.

use gpui::{
    AnyElement, Hsla, MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px, rgb,
};

use super::badge::Badge;
use super::bottom_app_bar::BottomAppBar;
use super::chip::{Chip, ChipType};
use super::divider::Divider;
use super::expansion_tile::ExpansionTile;
use super::segmented::SegmentedButton;
use super::theme::{MaterialTheme, ShapeScale, TRANSPARENT, color};
use super::tooltip::Tooltip;

// ── Click handler alias ──────────────────────────────────────────────────────

pub(super) type ClickHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>;

// ═══════════════════════════════════════════════════════════════════════════════
//  ListTile
// ═══════════════════════════════════════════════════════════════════════════════

/// The density of a list tile — controls vertical padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListTileDensity {
    /// Standard density — 56dp minimum height for one-line, 72dp for two/three.
    #[default]
    Standard,
    /// Compact density — reduced vertical padding.
    Compact,
}

/// A Material Design 3 **ListTile**.
///
/// A single fixed-height row that can contain a leading element (icon or
/// avatar), title text, optional subtitle, and trailing element (icon,
/// switch, text, etc.).
///
/// # Layout
///
/// ```text
/// ┌────────────────────────────────────────────────────────────────┐
/// │  [Leading]  Title                               [Trailing]    │
/// │             Subtitle                                          │
/// └────────────────────────────────────────────────────────────────┘
/// ```
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::list_tile::ListTile;
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// // Simple one-line tile
/// let tile = ListTile::new(theme)
///     .leading_icon("📧")
///     .title("Email")
///     .trailing_text("24")
///     .on_click(cx.listener(|this, _, _, cx| { /* ... */ }));
///
/// // Two-line tile with avatar
/// let tile = ListTile::new(theme)
///     .leading_avatar("JD", 0x6750A4)
///     .title("Jane Doe")
///     .subtitle("Online now")
///     .trailing_icon("💬");
///
/// // Three-line tile
/// let tile = ListTile::new(theme)
///     .leading_icon("📄")
///     .title("Document.pdf")
///     .subtitle("Last modified 2 hours ago")
///     .supporting_text("Shared with 3 people")
///     .trailing_icon("⋮");
/// ```
pub struct ListTile {
    theme: MaterialTheme,
    // Leading
    leading: Option<AnyElement>,
    // Content
    title: Option<String>,
    subtitle: Option<String>,
    supporting: Option<String>,
    // Trailing
    trailing: Option<AnyElement>,
    // Behaviour
    on_click: Option<ClickHandler>,
    selected: bool,
    disabled: bool,
    density: ListTileDensity,
    id: Option<gpui::ElementId>,
    /// Whether to show a divider below this tile.
    show_divider: bool,
}

impl ListTile {
    /// Create a new list tile.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            leading: None,
            title: None,
            subtitle: None,
            supporting: None,
            trailing: None,
            on_click: None,
            selected: false,
            disabled: false,
            density: ListTileDensity::Standard,
            id: None,
            show_divider: false,
        }
    }

    // ── Leading element ──────────────────────────────────────────────

    /// Set a leading icon (emoji or short text string).
    pub fn leading_icon(mut self, icon: impl Into<String>) -> Self {
        let icon_str = icon.into();
        let t = self.theme;
        self.leading = Some(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.0))
                .text_xl()
                .text_color(rgb(t.on_surface_variant))
                .child(icon_str)
                .into_any_element(),
        );
        self
    }

    /// Set a leading text avatar (initials on a coloured circle).
    pub fn leading_avatar(mut self, text: impl Into<String>, bg: u32) -> Self {
        let text_str = text.into();
        let t = self.theme;
        self.leading = Some(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(40.0))
                .rounded_full()
                .bg(rgb(bg))
                .text_color(rgb(t.on_primary))
                .text_sm()
                .child(text_str)
                .into_any_element(),
        );
        self
    }

    /// Set a leading image/thumbnail placeholder (coloured rectangle).
    pub fn leading_image(mut self, emoji: impl Into<String>, bg: u32) -> Self {
        let emoji_str = emoji.into();
        self.leading = Some(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.0))
                .rounded(px(ShapeScale::SMALL))
                .bg(rgb(bg))
                .text_2xl()
                .child(emoji_str)
                .into_any_element(),
        );
        self
    }

    /// Set a custom leading element.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    // ── Content ──────────────────────────────────────────────────────

    /// Set the title text (primary line).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the subtitle text (secondary line).
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Set the supporting text (third line — only shown if subtitle is also set).
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    // ── Trailing element ─────────────────────────────────────────────

    /// Set a trailing icon (emoji or short text string).
    pub fn trailing_icon(mut self, icon: impl Into<String>) -> Self {
        let icon_str = icon.into();
        let t = self.theme;
        self.trailing = Some(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.0))
                .text_xl()
                .text_color(rgb(t.on_surface_variant))
                .child(icon_str)
                .into_any_element(),
        );
        self
    }

    /// Set trailing text (e.g. a count, time, or metadata).
    pub fn trailing_text(mut self, text: impl Into<String>) -> Self {
        let text_str = text.into();
        let t = self.theme;
        self.trailing = Some(
            div()
                .text_sm()
                .text_color(rgb(t.on_surface_variant))
                .child(text_str)
                .into_any_element(),
        );
        self
    }

    /// Set a custom trailing element (e.g. a Switch or Checkbox).
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    // ── Behaviour ────────────────────────────────────────────────────

    /// Set the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Mark this tile as selected (active background tint).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Mark this tile as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the density mode.
    pub fn density(mut self, density: ListTileDensity) -> Self {
        self.density = density;
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Show a divider line below this tile.
    pub fn divider(mut self, show: bool) -> Self {
        self.show_divider = show;
        self
    }
}

impl IntoElement for ListTile {
    type Element = <gpui::Div as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let has_supporting = self.supporting.is_some();

        // Vertical padding based on density and number of lines
        let py_val = match self.density {
            ListTileDensity::Standard => {
                if has_supporting {
                    12.0
                } else {
                    8.0
                }
            }
            ListTileDensity::Compact => 4.0,
        };

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("list-tile".into()));

        let mut container = div().flex().flex_col().w_full();

        // Main row
        let mut row = div()
            .id(elem_id)
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .px(px(16.0))
            .py(px(py_val))
            .gap(px(16.0));

        // Selected background
        if self.selected {
            row = row.bg(rgb(t.secondary_container));
        }

        // Cursor
        if self.on_click.is_some() && !self.disabled {
            row = row.cursor_pointer();
        }

        // Disabled opacity
        if self.disabled {
            row = row.opacity(0.38);
        }

        // Leading
        if let Some(leading_el) = self.leading {
            row = row.child(leading_el);
        }

        // Content column (title + subtitle + supporting)
        let mut content_col = div().flex().flex_col().flex_1().gap(px(2.0));

        if let Some(title_text) = self.title {
            content_col = content_col.child(
                div()
                    .text_base()
                    .line_height(px(24.0))
                    .text_color(rgb(t.on_surface))
                    .child(title_text),
            );
        }

        if let Some(subtitle_text) = self.subtitle {
            content_col = content_col.child(
                div()
                    .text_sm()
                    .line_height(px(20.0))
                    .text_color(rgb(t.on_surface_variant))
                    .child(subtitle_text),
            );
        }

        if let Some(supporting_text) = self.supporting {
            content_col = content_col.child(
                div()
                    .text_sm()
                    .line_height(px(20.0))
                    .text_color(rgb(t.on_surface_variant))
                    .child(supporting_text),
            );
        }

        row = row.child(content_col);

        // Trailing
        if let Some(trailing_el) = self.trailing {
            row = row.child(trailing_el);
        }

        // Click handler
        if let Some(handler) = self.on_click {
            if !self.disabled {
                row = row.on_mouse_down(MouseButton::Left, handler);
            }
        }

        container = container.child(row);

        // Divider
        if self.show_divider {
            container = container.child(
                div()
                    .w_full()
                    .h(px(1.0))
                    .ml(px(16.0))
                    .bg(rgb(t.outline_variant)),
            );
        }

        container.into_element()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
//  Demo / showcase
// ═══════════════════════════════════════════════════════════════════════════════

/// Renders a comprehensive showcase of ListTile, Divider, Badge, Tooltip,
/// SegmentedButton, Chip, BottomAppBar, and ExpansionTile components.
///
/// # Example
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::list_tile;
///
/// let demo = list_tile::list_tile_demo(true); // dark mode
/// ```
#[expect(clippy::too_many_lines, reason = "baseline")]
pub fn list_tile_demo(dark: bool) -> impl IntoElement {
    let theme = MaterialTheme::from_appearance(dark);

    div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        // ── ListTile variants ────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("LIST TILES"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(theme.outline_variant))
                        // One-line tile
                        .child(
                            ListTile::new(theme)
                                .leading_icon("📧")
                                .title("One-line item")
                                .trailing_text("24")
                                .divider(true)
                                .id("tile-one"),
                        )
                        // Two-line tile with avatar
                        .child(
                            ListTile::new(theme)
                                .leading_avatar("JD", theme.primary)
                                .title("Jane Doe")
                                .subtitle("Online now")
                                .trailing_icon("💬")
                                .divider(true)
                                .id("tile-two"),
                        )
                        // Three-line tile
                        .child(
                            ListTile::new(theme)
                                .leading_icon("📄")
                                .title("Document.pdf")
                                .subtitle("Last modified 2 hours ago")
                                .supporting_text("Shared with 3 people")
                                .trailing_icon("⋮")
                                .divider(true)
                                .id("tile-three"),
                        )
                        // Selected tile
                        .child(
                            ListTile::new(theme)
                                .leading_icon("⭐")
                                .title("Selected item")
                                .subtitle("This item is selected")
                                .selected(true)
                                .divider(true)
                                .id("tile-selected"),
                        )
                        // Disabled tile
                        .child(
                            ListTile::new(theme)
                                .leading_icon("🔒")
                                .title("Disabled item")
                                .subtitle("This item is not interactive")
                                .disabled(true)
                                .id("tile-disabled"),
                        ),
                ),
        )
        // ── Dividers ─────────────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("DIVIDERS"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(rgb(theme.outline_variant))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(theme.on_surface))
                                .child("Content above full-width divider"),
                        )
                        .child(Divider::new(theme))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(theme.on_surface))
                                .child("Content between dividers"),
                        )
                        .child(Divider::inset_standard(theme))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(theme.on_surface))
                                .child("Content below inset divider"),
                        )
                        .child(Divider::middle(theme))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(theme.on_surface))
                                .child("Content below middle divider"),
                        ),
                ),
        )
        // ── Badges ───────────────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("BADGES"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_1()
                                .child(Badge::dot(theme))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.on_surface_variant))
                                        .child("Dot"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_1()
                                .child(Badge::label("3", theme))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.on_surface_variant))
                                        .child("Single"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_1()
                                .child(Badge::label("24", theme))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.on_surface_variant))
                                        .child("Double"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_1()
                                .child(Badge::label("99+", theme))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.on_surface_variant))
                                        .child("Overflow"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_1()
                                .child(Badge::label("New", theme))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.on_surface_variant))
                                        .child("Text"),
                                ),
                        )
                        // Badge on an icon
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_1()
                                .child(
                                    div().relative().text_xl().child("🔔").child(
                                        div()
                                            .absolute()
                                            .top(px(-2.0))
                                            .right(px(-6.0))
                                            .child(Badge::label("5", theme)),
                                    ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme.on_surface_variant))
                                        .child("On icon"),
                                ),
                        ),
                ),
        )
        // ── Tooltips ─────────────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("TOOLTIPS"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(Tooltip::plain("Save to favorites", theme))
                        .child(
                            Tooltip::rich(theme)
                                .title("Auto-delete")
                                .body(
                                    "Items in the trash will be permanently deleted after 30 days.",
                                )
                                .action("Learn more", |_, _, _| {}),
                        ),
                ),
        )
        // ── Segmented Buttons ────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("SEGMENTED BUTTONS"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        // Single-select
                        .child(
                            SegmentedButton::new(theme)
                                .segment("", "Day", true, |_, _, _| {})
                                .segment("", "Week", false, |_, _, _| {})
                                .segment("", "Month", false, |_, _, _| {}),
                        )
                        // Multi-select with icons
                        .child(
                            SegmentedButton::new(theme)
                                .multi()
                                .segment("$", "Budget", true, |_, _, _| {})
                                .segment("⭐", "Favorites", false, |_, _, _| {})
                                .segment("📍", "Nearby", true, |_, _, _| {}),
                        )
                        // With disabled segment
                        .child(
                            SegmentedButton::new(theme)
                                .segment("", "Enabled", false, |_, _, _| {})
                                .segment("", "Selected", true, |_, _, _| {})
                                .disabled_segment("", "Disabled"),
                        ),
                ),
        )
        // ── Chip variants ────────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("CHIP VARIANTS"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        // Assist chips
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    Chip::new("Add to calendar", theme)
                                        .chip_type(ChipType::Assist)
                                        .icon("📅")
                                        .id("chip-assist-1"),
                                )
                                .child(
                                    Chip::new("Get directions", theme)
                                        .chip_type(ChipType::Assist)
                                        .icon("🗺️")
                                        .id("chip-assist-2"),
                                )
                                .child(
                                    Chip::new("Elevated assist", theme)
                                        .chip_type(ChipType::Assist)
                                        .icon("🔗")
                                        .elevated(true)
                                        .id("chip-assist-elev"),
                                ),
                        )
                        // Filter chips
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    Chip::new("Nearby", theme)
                                        .chip_type(ChipType::Filter)
                                        .selected(true)
                                        .id("chip-filter-1"),
                                )
                                .child(
                                    Chip::new("Open Now", theme)
                                        .chip_type(ChipType::Filter)
                                        .selected(false)
                                        .id("chip-filter-2"),
                                )
                                .child(
                                    Chip::new("4+ Stars", theme)
                                        .chip_type(ChipType::Filter)
                                        .selected(true)
                                        .id("chip-filter-3"),
                                ),
                        )
                        // Input chips
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    Chip::new("John Doe", theme)
                                        .chip_type(ChipType::Input)
                                        .icon("👤")
                                        .on_remove(|_, _, _| {})
                                        .id("chip-input-1"),
                                )
                                .child(
                                    Chip::new("jane@example.com", theme)
                                        .chip_type(ChipType::Input)
                                        .icon("📧")
                                        .on_remove(|_, _, _| {})
                                        .id("chip-input-2"),
                                ),
                        )
                        // Suggestion chips
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    Chip::new("I'll be there", theme)
                                        .chip_type(ChipType::Suggestion)
                                        .id("chip-sug-1"),
                                )
                                .child(
                                    Chip::new("Sounds good", theme)
                                        .chip_type(ChipType::Suggestion)
                                        .id("chip-sug-2"),
                                )
                                .child(
                                    Chip::new("Thanks!", theme)
                                        .chip_type(ChipType::Suggestion)
                                        .id("chip-sug-3"),
                                ),
                        )
                        // Disabled chip
                        .child(
                            div().flex().flex_row().flex_wrap().gap_2().child(
                                Chip::new("Disabled", theme)
                                    .chip_type(ChipType::Filter)
                                    .disabled(true)
                                    .id("chip-disabled"),
                            ),
                        ),
                ),
        )
        // ── Bottom App Bar ───────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("BOTTOM APP BAR"),
                )
                .child(
                    div()
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(theme.outline_variant))
                        .child(
                            BottomAppBar::new(theme)
                                .icon("🔍", false, |_, _, _| {})
                                .icon("📧", false, |_, _, _| {})
                                .icon("📸", false, |_, _, _| {})
                                .icon("🗑️", false, |_, _, _| {})
                                .fab("✏️", |_, _, _| {}),
                        ),
                ),
        )
        // ── Expansion Tile ───────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("EXPANSION TILES"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(theme.outline_variant))
                        // Collapsed tile
                        .child(
                            ExpansionTile::new(theme)
                                .leading_icon("📁")
                                .title("Collapsed folder")
                                .subtitle("3 items")
                                .expanded(false)
                                .divider(true)
                                .id("exp-collapsed")
                                .child(
                                    ListTile::new(theme)
                                        .leading_icon("📄")
                                        .title("Hidden item")
                                        .id("exp-child-hidden"),
                                ),
                        )
                        // Expanded tile
                        .child(
                            ExpansionTile::new(theme)
                                .leading_icon("📁")
                                .title("Expanded folder")
                                .subtitle("3 items")
                                .expanded(true)
                                .divider(true)
                                .id("exp-expanded")
                                .child(
                                    ListTile::new(theme)
                                        .leading_icon("📄")
                                        .title("Report.pdf")
                                        .divider(true)
                                        .id("exp-child-1"),
                                )
                                .child(
                                    ListTile::new(theme)
                                        .leading_icon("📄")
                                        .title("Budget.xlsx")
                                        .divider(true)
                                        .id("exp-child-2"),
                                )
                                .child(
                                    ListTile::new(theme)
                                        .leading_icon("📄")
                                        .title("Notes.txt")
                                        .id("exp-child-3"),
                                ),
                        )
                        // Another collapsed tile
                        .child(
                            ExpansionTile::new(theme)
                                .leading_icon("📁")
                                .title("Empty folder")
                                .expanded(false)
                                .id("exp-empty"),
                        ),
                ),
        )
}
