// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! Material Design 3 Search View: suggestions and results under a search field.
//!
//! A Draft: it draws the query and cannot be typed in. The search bar is
//! [`super::text_field::TextField::search_bar`].

use gpui::{AnyElement, MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px};

use super::theme::{MaterialTheme, color};

// ── Constants ────────────────────────────────────────────────────────────────

/// Search bar height in dp (MD3 spec: 56dp).
const SEARCH_BAR_HEIGHT: f32 = 56.0;

/// Horizontal padding inside the search bar.
const SEARCH_BAR_PADDING_H: f32 = 16.0;

/// Icon container size.
const ICON_SIZE: f32 = 40.0;

/// Gap between icon and text content.
const ICON_TEXT_GAP: f32 = 8.0;

/// Suggestion item vertical padding.
const SUGGESTION_PADDING_V: f32 = 12.0;

/// Suggestion item horizontal padding.
const SUGGESTION_PADDING_H: f32 = 16.0;

/// Suggestion icon-label gap.
const SUGGESTION_GAP: f32 = 16.0;

/// Divider height.
const DIVIDER_HEIGHT: f32 = 1.0;

// ── Click handler alias ──────────────────────────────────────────────────────

type ClickHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>;

// ═══════════════════════════════════════════════════════════════════════════════
//  Search View
// ═══════════════════════════════════════════════════════════════════════════════

/// A single suggestion entry in a [`SearchView`].
struct SearchSuggestion {
    icon: String,
    text: String,
    on_click: ClickHandler,
}

/// A Material Design 3 **Search View**.
///
/// Search views expand from a search bar to fill the screen, showing the
/// input field at the top with a list of suggestions or results below.
///
/// # MD3 Specification
///
/// - Container: surface-container-high, full width
/// - Input area: same height as search bar (56dp), with leading icon and
///   clear/trailing icons
/// - Divider: outline-variant, 1dp below the input row
/// - Suggestions: list tiles with leading icon, body-large text
///
/// # Example
///
/// ```rust,ignore
/// SearchView::new(theme)
///     .query("material")
///     .leading_icon("←")
///     .on_leading_tap(cx.listener(|this, _, _, cx| { /* collapse */ }))
///     .suggestion("🕐", "material design", cx.listener(|this, _, _, cx| { ... }))
///     .suggestion("🔍", "material you", cx.listener(|this, _, _, cx| { ... }))
///     .suggestion("🔍", "material 3 components", cx.listener(|this, _, _, cx| { ... }))
///     .child(some_result_content) // optional body below suggestions
/// ```
pub struct SearchView {
    theme: MaterialTheme,
    /// Current query text displayed in the input area.
    query: Option<String>,
    /// Placeholder text when query is empty.
    placeholder: Option<String>,
    /// Leading icon (typically "←" for back navigation).
    leading_icon: Option<String>,
    /// Trailing icon (typically "✕" for clearing the query).
    trailing_icon: Option<String>,
    /// Handler for tapping the leading icon.
    on_leading_tap: Option<ClickHandler>,
    /// Handler for tapping the trailing icon.
    on_trailing_tap: Option<ClickHandler>,
    /// Suggestion items.
    suggestions: Vec<SearchSuggestion>,
    /// Additional body content (rendered below the suggestions).
    body_children: Vec<AnyElement>,
    /// Custom element ID.
    id: Option<gpui::ElementId>,
}

impl SearchView {
    /// Create a new search view builder.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            query: None,
            placeholder: None,
            leading_icon: None,
            trailing_icon: None,
            on_leading_tap: None,
            on_trailing_tap: None,
            suggestions: Vec::new(),
            body_children: Vec::new(),
            id: None,
        }
    }

    /// Set the current query text.
    pub fn query(mut self, text: impl Into<String>) -> Self {
        let t = text.into();
        if t.is_empty() {
            self.query = None;
        } else {
            self.query = Some(t);
        }
        self
    }

    /// Set the placeholder text when query is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Set the leading icon (e.g. "←" for back).
    pub fn leading_icon(mut self, icon: impl Into<String>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    /// Set the trailing icon (e.g. "✕" for clear).
    pub fn trailing_icon(mut self, icon: impl Into<String>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// Set a handler for tapping the leading icon.
    pub fn on_leading_tap(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_leading_tap = Some(Box::new(handler));
        self
    }

    /// Set a handler for tapping the trailing icon.
    pub fn on_trailing_tap(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_trailing_tap = Some(Box::new(handler));
        self
    }

    /// Add a suggestion item with a leading icon, text, and click handler.
    pub fn suggestion(
        mut self,
        icon: impl Into<String>,
        text: impl Into<String>,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.suggestions.push(SearchSuggestion {
            icon: icon.into(),
            text: text.into(),
            on_click: Box::new(on_click),
        });
        self
    }

    /// Add a child element to the body area (rendered below suggestions).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.body_children.push(child.into_any_element());
        self
    }

    /// Set a custom element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl IntoElement for SearchView {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let container_bg = color(t.surface_container_high);
        let on_surface = color(t.on_surface);
        let on_surface_variant = color(t.on_surface_variant);
        let divider_color = color(t.outline_variant);

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("search-view".into()));

        // ── Main container ───────────────────────────────────────────────

        let mut view = div()
            .id(elem_id)
            .flex()
            .flex_col()
            .w_full()
            .bg(container_bg);

        // ── Input row ────────────────────────────────────────────────────

        let mut input_row = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h(px(SEARCH_BAR_HEIGHT))
            .px(px(SEARCH_BAR_PADDING_H))
            .gap(px(ICON_TEXT_GAP));

        // Leading icon
        if let Some(icon) = self.leading_icon {
            if let Some(handler) = self.on_leading_tap {
                let icon_el = div()
                    .id("search-view-leading")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(ICON_SIZE))
                    .h(px(ICON_SIZE))
                    .rounded(px(ICON_SIZE / 2.0))
                    .text_lg()
                    .text_color(on_surface)
                    .flex_shrink_0()
                    .cursor_pointer()
                    .child(icon)
                    .on_mouse_down(MouseButton::Left, handler);
                input_row = input_row.child(icon_el);
            } else {
                let icon_el = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(ICON_SIZE))
                    .h(px(ICON_SIZE))
                    .rounded(px(ICON_SIZE / 2.0))
                    .text_lg()
                    .text_color(on_surface)
                    .flex_shrink_0()
                    .child(icon);
                input_row = input_row.child(icon_el);
            }
        }

        // Query / placeholder text
        let text_el = if let Some(ref query_text) = self.query {
            div()
                .flex_1()
                .text_base()
                .line_height(px(24.0))
                .text_color(on_surface)
                .overflow_hidden()
                .child(query_text.clone())
        } else {
            let placeholder_text = self.placeholder.as_deref().unwrap_or("Search").to_string();
            div()
                .flex_1()
                .text_base()
                .line_height(px(24.0))
                .text_color(on_surface_variant)
                .overflow_hidden()
                .child(placeholder_text)
        };

        input_row = input_row.child(text_el);

        // Trailing icon (clear)
        if let Some(icon) = self.trailing_icon {
            if let Some(handler) = self.on_trailing_tap {
                let icon_el = div()
                    .id("search-view-trailing")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(ICON_SIZE))
                    .h(px(ICON_SIZE))
                    .rounded(px(ICON_SIZE / 2.0))
                    .text_lg()
                    .text_color(on_surface_variant)
                    .flex_shrink_0()
                    .cursor_pointer()
                    .child(icon)
                    .on_mouse_down(MouseButton::Left, handler);
                input_row = input_row.child(icon_el);
            } else {
                let icon_el = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(ICON_SIZE))
                    .h(px(ICON_SIZE))
                    .rounded(px(ICON_SIZE / 2.0))
                    .text_lg()
                    .text_color(on_surface_variant)
                    .flex_shrink_0()
                    .child(icon);
                input_row = input_row.child(icon_el);
            }
        }

        view = view.child(input_row);

        // ── Divider ──────────────────────────────────────────────────────

        view = view.child(div().w_full().h(px(DIVIDER_HEIGHT)).bg(divider_color));

        // ── Suggestions list ─────────────────────────────────────────────

        for (i, suggestion) in self.suggestions.into_iter().enumerate() {
            let row = div()
                .id(gpui::ElementId::Name(
                    format!("search-suggestion-{i}").into(),
                ))
                .flex()
                .flex_row()
                .items_center()
                .w_full()
                .px(px(SUGGESTION_PADDING_H))
                .py(px(SUGGESTION_PADDING_V))
                .gap(px(SUGGESTION_GAP))
                .cursor_pointer()
                .child(
                    div()
                        .text_lg()
                        .text_color(on_surface_variant)
                        .flex_shrink_0()
                        .child(suggestion.icon),
                )
                .child(
                    div()
                        .flex_1()
                        .text_base()
                        .line_height(px(24.0))
                        .text_color(on_surface)
                        .child(suggestion.text),
                )
                .on_mouse_down(MouseButton::Left, suggestion.on_click);

            view = view.child(row);
        }

        // ── Body children ────────────────────────────────────────────────

        for child in self.body_children {
            view = view.child(child);
        }

        view.into_element()
    }
}
