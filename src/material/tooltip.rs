// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Tooltip.
use gpui::{MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px, rgb};

use super::list_tile::ClickHandler;
use super::theme::{MaterialTheme, ShapeScale};

// ═══════════════════════════════════════════════════════════════════════════════
//  Tooltip
// ═══════════════════════════════════════════════════════════════════════════════

/// The visual variant of a tooltip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipVariant {
    /// Plain tooltip — a single line of text on an inverse surface.
    #[default]
    Plain,
    /// Rich tooltip — supports a title, body text, and an optional action button.
    Rich,
}

/// A Material Design 3 **Tooltip**.
///
/// Tooltips display informative text when users hover over, focus on, or
/// tap an element. MD3 defines two tooltip variants:
///
/// - **Plain** — a short single-line label on `inverse_surface`
/// - **Rich** — a multi-line tooltip with optional title and action
///
/// Since GPUI does not have built-in hover-triggered overlays, this
/// component renders the tooltip as an inline element. In a real app,
/// you would show/hide it based on interaction state.
///
/// # Layout (Plain)
///
/// ```text
/// ╭──────────────────────╮
/// │  Save to favorites   │
/// ╰──────────────────────╯
/// ```
///
/// # Layout (Rich)
///
/// ```text
/// ╭──────────────────────────────────╮
/// │  Rich tooltip title              │
/// │  Supporting text that explains   │
/// │  the element in more detail.     │
/// │                       [Action]   │
/// ╰──────────────────────────────────╯
/// ```
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::tooltip::Tooltip;
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// let plain = Tooltip::plain("Save to favorites", theme);
/// let rich = Tooltip::rich(theme)
///     .title("Auto-delete")
///     .body("Items in the trash will be permanently deleted after 30 days.")
///     .action("Learn more", |_, _, _| {});
/// ```
pub struct Tooltip {
    theme: MaterialTheme,
    variant: TooltipVariant,
    text: Option<String>,
    title: Option<String>,
    body_text: Option<String>,
    action_label: Option<String>,
    action_handler: Option<ClickHandler>,
}

impl Tooltip {
    /// Create a **plain** tooltip with a single line of text.
    pub fn plain(text: impl Into<String>, theme: MaterialTheme) -> Self {
        Self {
            theme,
            variant: TooltipVariant::Plain,
            text: Some(text.into()),
            title: None,
            body_text: None,
            action_label: None,
            action_handler: None,
        }
    }

    /// Create a **rich** tooltip (use builder methods to add content).
    pub fn rich(theme: MaterialTheme) -> Self {
        Self {
            theme,
            variant: TooltipVariant::Rich,
            text: None,
            title: None,
            body_text: None,
            action_label: None,
            action_handler: None,
        }
    }

    /// Set the title (rich tooltip only).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the body text (rich tooltip only).
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body_text = Some(body.into());
        self
    }

    /// Set an action button (rich tooltip only).
    pub fn action(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.action_label = Some(label.into());
        self.action_handler = Some(Box::new(handler));
        self
    }
}

impl IntoElement for Tooltip {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        match self.variant {
            TooltipVariant::Plain => {
                let text = self.text.unwrap_or_default();

                div()
                    .id("tooltip-plain")
                    .flex()
                    .items_center()
                    .px(px(8.0))
                    .py(px(4.0))
                    .min_h(px(24.0))
                    .rounded(px(ShapeScale::EXTRA_SMALL))
                    .bg(rgb(t.inverse_surface))
                    .text_color(rgb(t.inverse_on_surface))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .child(text)
                    .into_element()
            }

            TooltipVariant::Rich => {
                let mut container = div()
                    .id("tooltip-rich")
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .min_w(px(200.0))
                    .max_w(px(320.0))
                    .rounded(px(ShapeScale::MEDIUM))
                    .bg(rgb(t.surface_container))
                    .border_1()
                    .border_color(rgb(t.outline_variant));

                // Title
                if let Some(title_text) = self.title {
                    container = container.child(
                        div()
                            .text_base()
                            .line_height(px(24.0))
                            .text_color(rgb(t.on_surface))
                            .child(title_text),
                    );
                }

                // Body
                if let Some(body_content) = self.body_text {
                    container = container.child(
                        div()
                            .text_sm()
                            .line_height(px(20.0))
                            .text_color(rgb(t.on_surface_variant))
                            .child(body_content),
                    );
                }

                // Action button
                if let Some(label) = self.action_label {
                    let mut action_row = div().flex().flex_row().justify_end().pt(px(8.0));

                    let mut btn = div()
                        .id("tooltip-action")
                        .px(px(12.0))
                        .py(px(6.0))
                        .rounded(px(ShapeScale::FULL))
                        .text_sm()
                        .text_color(rgb(t.primary))
                        .cursor_pointer()
                        .child(label);

                    if let Some(handler) = self.action_handler {
                        btn = btn.on_mouse_down(MouseButton::Left, handler);
                    }

                    action_row = action_row.child(btn);
                    container = container.child(action_row);
                }

                container.into_element()
            }
        }
    }
}
