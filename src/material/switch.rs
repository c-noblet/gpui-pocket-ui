// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Switch.

use gpui::{Hsla, MouseButton, MouseDownEvent, Window, div, prelude::*, px};

use super::controls::{ClickHandler, LABEL_GAP};
use super::theme::{MaterialTheme, TRANSPARENT, color};

// Switch
const SWITCH_TRACK_WIDTH: f32 = 52.0;
const SWITCH_TRACK_HEIGHT: f32 = 32.0;
const SWITCH_TRACK_RADIUS: f32 = 16.0;
const SWITCH_THUMB_SIZE_OFF: f32 = 16.0;
const SWITCH_THUMB_SIZE_ON: f32 = 24.0;
const SWITCH_THUMB_MARGIN: f32 = 4.0;

// ═══════════════════════════════════════════════════════════════════════════════
//  Switch
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **Switch**.
///
/// A toggle control with a thumb that slides along a track. When "on",
/// the track is filled with the primary color and the thumb is enlarged.
/// When "off", the track is outlined and the thumb is smaller.
///
/// Optionally displays icons inside the thumb (e.g. "✓" when on,
/// "✕" when off) and a text label.
///
/// # Layout
///
/// ```text
/// ┌───────────────────┐
/// │     ┌────┐        │  Dark mode
/// │     │ ✓  │  ●━━━━ │  ← on state
/// │     └────┘        │
/// └───────────────────┘
/// ```
pub struct Switch {
    theme: MaterialTheme,
    is_on: bool,
    label: Option<String>,
    on_toggle: Option<ClickHandler>,
    disabled: bool,
    /// Icon displayed in the thumb when "on".
    icon_on: Option<String>,
    /// Icon displayed in the thumb when "off".
    icon_off: Option<String>,
    id: Option<gpui::ElementId>,
}

impl Switch {
    /// Create a new switch in the "off" state.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            is_on: false,
            label: None,
            on_toggle: None,
            disabled: false,
            icon_on: None,
            icon_off: None,
            id: None,
        }
    }

    /// Set whether the switch is on.
    pub fn on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    /// Set an optional text label displayed to the right of the switch.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set the toggle handler, invoked when the switch is tapped.
    pub fn on_toggle(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }

    /// Mark as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show icons in the thumb.
    ///
    /// Typically "✓" for on and "✕" for off per the MD3 spec.
    pub fn with_icons(mut self) -> Self {
        self.icon_on = Some("✓".into());
        self.icon_off = Some("✕".into());
        self
    }

    /// Set custom icons for the on and off states.
    pub fn icons(mut self, on_icon: impl Into<String>, off_icon: impl Into<String>) -> Self {
        self.icon_on = Some(on_icon.into());
        self.icon_off = Some(off_icon.into());
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl IntoElement for Switch {
    type Element = <gpui::Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;
        let has_icon = self.icon_on.is_some() || self.icon_off.is_some();

        // Track colors (all Hsla for type consistency)
        let (track_bg, track_border): (Hsla, Hsla) = if self.disabled {
            if self.is_on {
                (gpui::hsla(0.0, 0.0, 0.5, 0.12), TRANSPARENT)
            } else {
                (
                    gpui::hsla(0.0, 0.0, 0.5, 0.12),
                    gpui::hsla(0.0, 0.0, 0.5, 0.12),
                )
            }
        } else if self.is_on {
            (color(t.primary), color(t.primary))
        } else {
            (color(t.surface_container_highest), color(t.outline))
        };

        // Thumb colors (all Hsla for type consistency)
        let (thumb_bg, thumb_icon_color): (Hsla, Hsla) = if self.disabled {
            if self.is_on {
                (color(t.surface), gpui::hsla(0.0, 0.0, 0.5, 0.38))
            } else {
                (
                    gpui::hsla(0.0, 0.0, 0.5, 0.38),
                    gpui::hsla(0.0, 0.0, 0.5, 0.38),
                )
            }
        } else if self.is_on {
            (color(t.on_primary), color(t.on_primary_container))
        } else {
            (color(t.outline), color(t.surface_container_highest))
        };

        // Thumb size: larger when on (24dp) or when has icon, smaller when off without icon (16dp)
        let thumb_size = if self.is_on || has_icon {
            SWITCH_THUMB_SIZE_ON
        } else {
            SWITCH_THUMB_SIZE_OFF
        };

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("switch".into()));

        // Build the thumb
        let mut thumb = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(thumb_size))
            .rounded_full()
            .bg(thumb_bg);

        // Thumb icon
        if has_icon {
            let icon_text = if self.is_on {
                self.icon_on.as_deref().unwrap_or("")
            } else {
                self.icon_off.as_deref().unwrap_or("")
            };
            if !icon_text.is_empty() {
                thumb = thumb.child(
                    div()
                        .text_size(px(16.0))
                        .line_height(px(16.0))
                        .text_color(thumb_icon_color)
                        .child(icon_text.to_string()),
                );
            }
        }

        // Build the track
        let track = div()
            .flex()
            .flex_row()
            .items_center()
            .w(px(SWITCH_TRACK_WIDTH))
            .h(px(SWITCH_TRACK_HEIGHT))
            .rounded(px(SWITCH_TRACK_RADIUS))
            .bg(track_bg)
            .border(px(2.0))
            .border_color(track_border)
            // Position thumb: left when off, right when on
            .when(self.is_on, |d| d.justify_end())
            .when(!self.is_on, |d| d.justify_start())
            .px(px(SWITCH_THUMB_MARGIN))
            .child(thumb);

        // Row with optional label
        let mut row = div()
            .id(elem_id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(LABEL_GAP))
            .cursor_pointer();

        row = row.child(track);

        if let Some(label_text) = self.label {
            let label_color: Hsla = if self.disabled {
                gpui::hsla(0.0, 0.0, 0.5, 0.38)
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
