// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! Material Design 3 full-screen dialog.

use gpui::{AnyElement, MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px};

use super::theme::{MaterialTheme, ShapeScale, color};

type ClickHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>;

// ═══════════════════════════════════════════════════════════════════════════════
//  Full-Screen Dialog
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **full-screen dialog**.
///
/// Full-screen dialogs fill the entire screen, containing a top app bar
/// with close and save actions, and a scrollable body. They are used for
/// complex forms or content creation tasks on mobile.
///
/// # MD3 Specification
///
/// - Container: surface, full viewport
/// - Top app bar: close icon (leading), title (center), save action (trailing)
/// - Body: scrollable content area
///
/// # Example
///
/// ```rust,ignore
/// FullScreenDialog::new(theme)
///     .title("New Event")
///     .close_button(cx.listener(|this, _, _, cx| { ... }))
///     .save_button("Save", cx.listener(|this, _, _, cx| { ... }))
///     .child(my_form)
/// ```
pub struct FullScreenDialog {
    theme: MaterialTheme,
    title: Option<String>,
    close_handler: Option<ClickHandler>,
    save_label: Option<String>,
    save_handler: Option<ClickHandler>,
    children: Vec<AnyElement>,
    id: Option<gpui::ElementId>,
}

impl FullScreenDialog {
    /// Create a new full-screen dialog builder.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            title: None,
            close_handler: None,
            save_label: None,
            save_handler: None,
            children: Vec::new(),
            id: None,
        }
    }

    /// Set the dialog title shown in the top app bar.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the close button handler (typically navigates back or dismisses).
    pub fn close_button(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.close_handler = Some(Box::new(handler));
        self
    }

    /// Set the save/confirm action button in the top app bar.
    pub fn save_button(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.save_label = Some(label.into());
        self.save_handler = Some(Box::new(handler));
        self
    }

    /// Add a child element to the dialog body.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Add multiple children to the dialog body.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        for child in children {
            self.children.push(child.into_any_element());
        }
        self
    }

    /// Set a custom element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl IntoElement for FullScreenDialog {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let surface = color(t.surface);
        let on_surface = color(t.on_surface);
        let primary_color = color(t.primary);
        let surface_container = color(t.surface_container);

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("fullscreen-dialog".into()));

        // ── Top app bar ──────────────────────────────────────────────────

        let mut top_bar = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h(px(56.0))
            .px(px(16.0))
            .bg(surface_container);

        // Close button (leading)
        if let Some(close_handler) = self.close_handler {
            top_bar = top_bar.child(
                div()
                    .id("fs-dialog-close")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(40.0))
                    .h(px(40.0))
                    .rounded(px(20.0))
                    .cursor_pointer()
                    .text_lg()
                    .text_color(on_surface)
                    .child("✕")
                    .on_mouse_down(MouseButton::Left, close_handler),
            );
        }

        // Title (center)
        top_bar = top_bar.child(
            div()
                .flex_1()
                .text_lg()
                .text_color(on_surface)
                .pl(px(16.0))
                .child(self.title.unwrap_or_default()),
        );

        // Save action (trailing)
        if let Some(save_handler) = self.save_handler {
            let label = self.save_label.unwrap_or_else(|| "Save".into());
            top_bar = top_bar.child(
                div()
                    .id("fs-dialog-save")
                    .px(px(24.0))
                    .py(px(10.0))
                    .rounded(px(ShapeScale::FULL))
                    .bg(primary_color)
                    .text_color(color(t.on_primary))
                    .text_sm()
                    .cursor_pointer()
                    .child(label)
                    .on_mouse_down(MouseButton::Left, save_handler),
            );
        }

        // ── Body ─────────────────────────────────────────────────────────

        let mut body = div()
            .id("fs-dialog-body")
            .flex()
            .flex_col()
            .flex_1()
            .overflow_y_scroll()
            .p(px(24.0));

        for child in self.children {
            body = body.child(child);
        }

        // ── Container ────────────────────────────────────────────────────

        div()
            .id(elem_id)
            .size_full()
            .flex()
            .flex_col()
            .bg(surface)
            .child(top_bar)
            .child(body)
            .into_element()
    }
}
