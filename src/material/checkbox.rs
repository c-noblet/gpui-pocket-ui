// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Checkbox.

use gpui::{Hsla, MouseButton, MouseDownEvent, Window, div, prelude::*, px};

use super::controls::ClickHandler;
use super::theme::{MaterialTheme, TRANSPARENT, color};

// Checkbox
const CHECKBOX_SIZE: f32 = 18.0;
const CHECKBOX_CONTAINER_SIZE: f32 = 40.0;
const CHECKBOX_RADIUS: f32 = 2.0;
const CHECKBOX_BORDER_WIDTH: f32 = 2.0;

// ═══════════════════════════════════════════════════════════════════════════════
//  CheckboxState
// ═══════════════════════════════════════════════════════════════════════════════

/// The visual state of a checkbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxState {
    /// Unchecked (empty box).
    #[default]
    Unchecked,
    /// Checked (filled box with checkmark).
    Checked,
    /// Indeterminate (filled box with a dash) — used for "select all" when
    /// only some children are selected.
    Indeterminate,
}

// ═══════════════════════════════════════════════════════════════════════════════
//  Checkbox
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **Checkbox**.
///
/// A square toggle control with three visual states: unchecked, checked,
/// and indeterminate. Supports an optional text label and error state.
///
/// When checked, the box is filled with the primary color and displays
/// a white checkmark. When indeterminate, it shows a horizontal dash.
///
/// # Layout
///
/// ```text
/// ┌──┐
/// │✓ │  Accept terms and conditions
/// └──┘
/// ```
pub struct Checkbox {
    theme: MaterialTheme,
    state: CheckboxState,
    label: Option<String>,
    on_toggle: Option<ClickHandler>,
    disabled: bool,
    error: bool,
    id: Option<gpui::ElementId>,
}

impl Checkbox {
    /// Create a new unchecked checkbox.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            state: CheckboxState::Unchecked,
            label: None,
            on_toggle: None,
            disabled: false,
            error: false,
            id: None,
        }
    }

    /// Set the checkbox to checked.
    pub fn checked(mut self, checked: bool) -> Self {
        self.state = if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
        self
    }

    /// Set the checkbox state explicitly.
    pub fn state(mut self, state: CheckboxState) -> Self {
        self.state = state;
        self
    }

    /// Set the indeterminate state.
    pub fn indeterminate(mut self) -> Self {
        self.state = CheckboxState::Indeterminate;
        self
    }

    /// Set an optional text label displayed to the right of the checkbox.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set the toggle handler, invoked when the checkbox is tapped.
    ///
    /// The handler signature matches GPUI's `on_mouse_down`, so
    /// `cx.listener(...)` can be used directly.
    pub fn on_toggle(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }

    /// Mark the checkbox as disabled (non-interactive, muted colors).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark the checkbox as in an error state (red border/fill).
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl IntoElement for Checkbox {
    type Element = <gpui::Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;
        let is_filled = self.state != CheckboxState::Unchecked;

        // Determine colors based on state (all Hsla for type consistency)
        let (box_bg, box_border, check_color): (Hsla, Hsla, Hsla) = if self.disabled {
            if is_filled {
                (
                    gpui::hsla(0.0, 0.0, 0.5, 0.38),
                    TRANSPARENT,
                    color(t.surface),
                )
            } else {
                (TRANSPARENT, gpui::hsla(0.0, 0.0, 0.5, 0.38), TRANSPARENT)
            }
        } else if self.error {
            if is_filled {
                (color(t.error), color(t.error), color(t.on_error))
            } else {
                (TRANSPARENT, color(t.error), TRANSPARENT)
            }
        } else if is_filled {
            (color(t.primary), color(t.primary), color(t.on_primary))
        } else {
            (TRANSPARENT, color(t.on_surface_variant), TRANSPARENT)
        };

        let check_mark = match self.state {
            CheckboxState::Checked => "✓",
            CheckboxState::Indeterminate => "–",
            CheckboxState::Unchecked => "",
        };

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("checkbox".into()));

        // The checkbox box itself
        let checkbox_box = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(CHECKBOX_SIZE))
            .rounded(px(CHECKBOX_RADIUS))
            .bg(box_bg)
            .border(px(CHECKBOX_BORDER_WIDTH))
            .border_color(box_border)
            .text_size(px(14.0))
            .line_height(px(CHECKBOX_SIZE))
            .text_color(check_color)
            .child(check_mark);

        // Touch target container (centered around the box)
        let touch_target = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(CHECKBOX_CONTAINER_SIZE))
            .rounded_full()
            .child(checkbox_box);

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
            } else if self.error {
                color(t.error)
            } else {
                color(t.on_surface)
            };
            row = row.child(div().text_sm().text_color(label_color).child(label_text));
        }

        if let Some(handler) = self.on_toggle {
            if !self.disabled {
                row = row.on_mouse_down(MouseButton::Left, handler);
            }
        }

        row.into_element()
    }
}
