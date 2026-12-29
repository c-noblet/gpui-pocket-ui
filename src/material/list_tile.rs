// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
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
