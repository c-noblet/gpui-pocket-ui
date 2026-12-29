// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Expansion Tile.
use gpui::{AnyElement, MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px, rgb};

use super::theme::MaterialTheme;

type ClickHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>;

// ═══════════════════════════════════════════════════════════════════════════════
//  ExpansionTile
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **Expansion Tile** (collapsible list item).
///
/// An expansion tile is a list tile that can expand to reveal additional
/// content (children tiles, text, etc.). The expansion state is controlled
/// by the caller — this component does not own state.
///
/// # Layout
///
/// ```text
/// ┌────────────────────────────────────────────────────┐
/// │  📁  Documents                               ▼    │  ← header tile
/// │  ├── 📄  Report.pdf                               │  ← child (visible when expanded)
/// │  ├── 📄  Budget.xlsx                              │
/// │  └── 📄  Notes.txt                                │
/// └────────────────────────────────────────────────────┘
/// ```
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::expansion_tile::ExpansionTile;
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// let tile = ExpansionTile::new(theme)
///     .leading_icon("📁")
///     .title("Documents")
///     .expanded(self.docs_expanded)
///     .on_toggle(cx.listener(|this, _, _, cx| {
///         this.docs_expanded = !this.docs_expanded;
///         cx.notify();
///     }))
///     .child(ListTile::new(theme).leading_icon("📄").title("Report.pdf"))
///     .child(ListTile::new(theme).leading_icon("📄").title("Budget.xlsx"));
/// ```
pub struct ExpansionTile {
    theme: MaterialTheme,
    leading: Option<AnyElement>,
    title: Option<String>,
    subtitle: Option<String>,
    expanded: bool,
    on_toggle: Option<ClickHandler>,
    children: Vec<AnyElement>,
    id: Option<gpui::ElementId>,
    /// Whether to show a divider below the expanded content.
    show_divider: bool,
}

impl ExpansionTile {
    /// Create a new expansion tile.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            leading: None,
            title: None,
            subtitle: None,
            expanded: false,
            on_toggle: None,
            children: Vec::new(),
            id: None,
            show_divider: false,
        }
    }

    /// Set a leading icon.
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

    /// Set a custom leading element.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Set the title text.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the subtitle text.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Set the expanded state.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Set the toggle handler, invoked when the header tile is tapped.
    pub fn on_toggle(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }

    /// Add a child element (visible when expanded).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Show a divider below the expanded content.
    pub fn divider(mut self, show: bool) -> Self {
        self.show_divider = show;
        self
    }
}

impl IntoElement for ExpansionTile {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("expansion-tile".into()));

        let mut container = div()
            .id("expansion-tile-container")
            .flex()
            .flex_col()
            .w_full();

        // Header tile (always visible)
        let mut header_row = div()
            .id(elem_id)
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .px(px(16.0))
            .py(px(8.0))
            .gap(px(16.0))
            .cursor_pointer();

        // Leading
        if let Some(leading_el) = self.leading {
            header_row = header_row.child(leading_el);
        }

        // Title column
        let mut title_col = div().flex().flex_col().flex_1().gap(px(2.0));

        if let Some(title_text) = self.title {
            title_col = title_col.child(
                div()
                    .text_base()
                    .line_height(px(24.0))
                    .text_color(rgb(t.on_surface))
                    .child(title_text),
            );
        }

        if let Some(subtitle_text) = self.subtitle {
            title_col = title_col.child(
                div()
                    .text_sm()
                    .line_height(px(20.0))
                    .text_color(rgb(t.on_surface_variant))
                    .child(subtitle_text),
            );
        }

        header_row = header_row.child(title_col);

        // Expand/collapse indicator
        let indicator_icon = if self.expanded { "▲" } else { "▼" };
        header_row = header_row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.0))
                .text_size(px(12.0))
                .text_color(rgb(t.on_surface_variant))
                .child(indicator_icon),
        );

        // Toggle handler on header
        if let Some(handler) = self.on_toggle {
            header_row = header_row.on_mouse_down(MouseButton::Left, handler);
        }

        container = container.child(header_row);

        // Children (visible when expanded)
        if self.expanded && !self.children.is_empty() {
            let mut children_container = div().flex().flex_col().w_full().pl(px(16.0));

            for child_el in self.children {
                children_container = children_container.child(child_el);
            }

            container = container.child(children_container);
        }

        // Divider
        if self.show_divider {
            container = container.child(div().w_full().h(px(1.0)).bg(rgb(t.outline_variant)));
        }

        container.into_element()
    }
}
