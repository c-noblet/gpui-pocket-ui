// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Radio Button and Radio Group.

use gpui::{Hsla, MouseButton, MouseDownEvent, Window, div, prelude::*, px};

use super::controls::ClickHandler;
use super::theme::{MaterialTheme, TRANSPARENT, color};

// Radio
const RADIO_SIZE: f32 = 20.0;
const RADIO_CONTAINER_SIZE: f32 = 40.0;
const RADIO_INNER_SIZE: f32 = 10.0;

// ═══════════════════════════════════════════════════════════════════════════════
//  Radio
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **Radio Button**.
///
/// A circular single-selection control. When selected, displays a filled
/// inner circle within the outer ring. Radio buttons should be used in
/// groups where only one option can be active at a time.
///
/// # Layout
///
/// ```text
/// (●)  Option A       ← selected
/// ( )  Option B       ← unselected
/// ( )  Option C
/// ```
pub struct Radio {
    theme: MaterialTheme,
    selected: bool,
    label: Option<String>,
    on_select: Option<ClickHandler>,
    disabled: bool,
    id: Option<gpui::ElementId>,
}

impl Radio {
    /// Create a new unselected radio button.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            selected: false,
            label: None,
            on_select: None,
            disabled: false,
            id: None,
        }
    }

    /// Set whether this radio button is selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Set an optional text label displayed to the right.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set the selection handler, invoked when this radio is tapped.
    pub fn on_select(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }

    /// Mark as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl IntoElement for Radio {
    type Element = <gpui::Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        // Determine colors (all Hsla for type consistency)
        let (ring_color, inner_color): (Hsla, Hsla) = if self.disabled {
            (
                gpui::hsla(0.0, 0.0, 0.5, 0.38),
                if self.selected {
                    gpui::hsla(0.0, 0.0, 0.5, 0.38)
                } else {
                    TRANSPARENT
                },
            )
        } else if self.selected {
            (color(t.primary), color(t.primary))
        } else {
            (color(t.on_surface_variant), TRANSPARENT)
        };

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("radio".into()));

        // Outer ring
        let mut radio_circle = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(RADIO_SIZE))
            .rounded_full()
            .border(px(2.0))
            .border_color(ring_color);

        // Inner filled circle (only when selected)
        if self.selected {
            radio_circle = radio_circle.child(
                div()
                    .size(px(RADIO_INNER_SIZE))
                    .rounded_full()
                    .bg(inner_color),
            );
        }

        // Touch target container
        let touch_target = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(RADIO_CONTAINER_SIZE))
            .rounded_full()
            .child(radio_circle);

        // Row with optional label
        let mut row = div()
            .id(elem_id)
            .flex()
            .flex_row()
            .items_center()
            .cursor_pointer();

        row = row.child(touch_target);

        if let Some(label_text) = self.label {
            let label_color: Hsla = if self.disabled {
                gpui::hsla(0.0, 0.0, 0.5, 0.38)
            } else {
                color(t.on_surface)
            };
            row = row.child(div().text_sm().text_color(label_color).child(label_text));
        }

        if let Some(handler) = self.on_select {
            if !self.disabled {
                row = row.on_mouse_down(MouseButton::Left, handler);
            }
        }

        row.into_element()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
//  RadioGroup (convenience)
// ═══════════════════════════════════════════════════════════════════════════════

/// A convenience wrapper that renders a vertical group of [`Radio`] buttons.
///
/// This is not a distinct MD3 component but a common pattern — a column
/// of radio buttons where only one is selected at a time.
///
/// # Example
///
/// ```rust,ignore
/// let group = RadioGroup::new(theme)
///     .option("Small", selected == 0, cx.listener(|this, _, _, cx| { this.size = 0; cx.notify(); }))
///     .option("Medium", selected == 1, cx.listener(|this, _, _, cx| { this.size = 1; cx.notify(); }))
///     .option("Large", selected == 2, cx.listener(|this, _, _, cx| { this.size = 2; cx.notify(); }));
/// ```
pub struct RadioGroup {
    theme: MaterialTheme,
    options: Vec<(String, bool, ClickHandler)>,
    disabled: bool,
}

impl RadioGroup {
    /// Create a new radio group.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            options: Vec::new(),
            disabled: false,
        }
    }

    /// Add a radio option with a label, selection state, and click handler.
    pub fn option(
        mut self,
        label: impl Into<String>,
        selected: bool,
        on_select: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.options
            .push((label.into(), selected, Box::new(on_select)));
        self
    }

    /// Mark all radio buttons in the group as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for RadioGroup {
    type Element = <gpui::Div as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        let t = self.theme;
        let disabled = self.disabled;

        let mut col = div().flex().flex_col().gap(px(4.0));

        for (index, (label, selected, handler)) in self.options.into_iter().enumerate() {
            let radio = Radio::new(t)
                .selected(selected)
                .label(label)
                .disabled(disabled)
                .on_select(handler)
                .id(gpui::ElementId::Name(format!("radio-group-{index}").into()));
            col = col.child(radio);
        }

        col.into_element()
    }
}
