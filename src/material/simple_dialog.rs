// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! Material Design 3 simple dialog: a list of choices.

use gpui::{Hsla, MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px};

use super::theme::{MaterialTheme, ShapeScale, color};

/// Dialog container corner radius (MD3: extra-large = 28dp).
const DIALOG_RADIUS: f32 = ShapeScale::EXTRA_LARGE;

/// Padding inside the dialog container.
const DIALOG_PADDING: f32 = 24.0;

/// Gap between the title and the content.
const TITLE_CONTENT_GAP: f32 = 16.0;

/// Minimum dialog width.
const MIN_DIALOG_WIDTH: f32 = 280.0;

/// Maximum dialog width.
const MAX_DIALOG_WIDTH: f32 = 560.0;

/// Scrim (overlay backdrop) opacity.
const SCRIM_OPACITY: f32 = 0.32;

type ClickHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>;

// ═══════════════════════════════════════════════════════════════════════════════
//  Simple Dialog
// ═══════════════════════════════════════════════════════════════════════════════

/// A single item in a [`SimpleDialog`].
struct SimpleDialogItem {
    label: String,
    icon: Option<String>,
    on_click: ClickHandler,
    selected: bool,
}

/// A Material Design 3 **simple dialog**.
///
/// Simple dialogs present a list of items (choices) and an optional title.
/// Selecting an item immediately performs the action and closes the dialog
/// (no explicit confirm/cancel buttons).
///
/// # MD3 Specification
///
/// - Container: surface-container-high, extra-large shape
/// - Title: headline-small, on-surface
/// - Items: body-large, on-surface-variant, full-width tap targets
/// - Scrim behind the dialog
///
/// # Example
///
/// ```rust,ignore
/// SimpleDialog::new(theme)
///     .title("Set backup account")
///     .item_with_icon("✉️", "user@example.com", false, cx.listener(...))
///     .item_with_icon("✉️", "user2@example.com", true, cx.listener(...))
///     .item_with_icon("➕", "Add account", false, cx.listener(...))
/// ```
pub struct SimpleDialog {
    theme: MaterialTheme,
    title: Option<String>,
    items: Vec<SimpleDialogItem>,
    on_scrim_tap: Option<ClickHandler>,
    show_scrim: bool,
    id: Option<gpui::ElementId>,
}

impl SimpleDialog {
    /// Create a new simple dialog builder.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            title: None,
            items: Vec::new(),
            on_scrim_tap: None,
            show_scrim: true,
            id: None,
        }
    }

    /// Set the dialog title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Add a text-only choice item.
    pub fn item(
        mut self,
        label: impl Into<String>,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.items.push(SimpleDialogItem {
            label: label.into(),
            icon: None,
            on_click: Box::new(on_click),
            selected: false,
        });
        self
    }

    /// Add a choice item with a leading icon and optional selected state.
    pub fn item_with_icon(
        mut self,
        icon: impl Into<String>,
        label: impl Into<String>,
        selected: bool,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.items.push(SimpleDialogItem {
            label: label.into(),
            icon: Some(icon.into()),
            on_click: Box::new(on_click),
            selected,
        });
        self
    }

    /// Set a handler for tapping the scrim to dismiss.
    pub fn on_scrim_tap(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_scrim_tap = Some(Box::new(handler));
        self
    }

    /// Whether to show the scrim backdrop. Default: `true`.
    pub fn show_scrim(mut self, show: bool) -> Self {
        self.show_scrim = show;
        self
    }

    /// Set a custom element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl IntoElement for SimpleDialog {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let scrim_color: Hsla = {
            let base = color(t.scrim);
            gpui::hsla(base.h, base.s, base.l, SCRIM_OPACITY)
        };

        let container_bg = color(t.surface_container_high);
        let title_color = color(t.on_surface);
        let item_color = color(t.on_surface_variant);
        let selected_color = color(t.primary);
        let selected_bg = color(t.secondary_container);

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("simple-dialog".into()));

        // ── Scrim ────────────────────────────────────────────────────────

        let mut scrim = div()
            .id(elem_id)
            .size_full()
            .absolute()
            .top_0()
            .left_0()
            .flex()
            .items_center()
            .justify_center();

        if self.show_scrim {
            scrim = scrim.bg(scrim_color);

            if let Some(handler) = self.on_scrim_tap {
                scrim = scrim.on_mouse_down(MouseButton::Left, handler);
            }
        }

        // ── Dialog container ─────────────────────────────────────────────

        let mut dialog = div()
            .flex()
            .flex_col()
            .min_w(px(MIN_DIALOG_WIDTH))
            .max_w(px(MAX_DIALOG_WIDTH))
            .py(px(DIALOG_PADDING))
            .rounded(px(DIALOG_RADIUS))
            .bg(container_bg)
            .mx_6();

        // Title
        if let Some(title_text) = self.title {
            dialog = dialog.child(
                div()
                    .w_full()
                    .px(px(DIALOG_PADDING))
                    .pb(px(TITLE_CONTENT_GAP))
                    .text_xl()
                    .line_height(px(32.0))
                    .text_color(title_color)
                    .child(title_text),
            );
        }

        // Items
        for (i, item) in self.items.into_iter().enumerate() {
            let text_col = if item.selected {
                selected_color
            } else {
                item_color
            };

            let mut row = div()
                .id(gpui::ElementId::Name(
                    format!("simple-dialog-item-{i}").into(),
                ))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(16.0))
                .w_full()
                .px(px(DIALOG_PADDING))
                .py(px(12.0))
                .cursor_pointer();

            if item.selected {
                row = row.bg(selected_bg);
            }

            // Leading icon
            if let Some(icon_text) = item.icon {
                row = row.child(div().text_lg().text_color(text_col).child(icon_text));
            }

            // Label
            row = row.child(
                div()
                    .flex_1()
                    .text_base()
                    .line_height(px(24.0))
                    .text_color(text_col)
                    .child(item.label),
            );

            // Selected indicator
            if item.selected {
                row = row.child(div().text_sm().text_color(selected_color).child("✓"));
            }

            row = row.on_mouse_down(MouseButton::Left, item.on_click);

            dialog = dialog.child(row);
        }

        // Stop propagation inside dialog
        dialog = dialog.on_mouse_down(MouseButton::Left, |_, _, _| {});

        scrim = scrim.child(dialog);
        scrim.into_element()
    }
}
