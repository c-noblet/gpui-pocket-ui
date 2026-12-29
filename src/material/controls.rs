// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! What the form controls share, and their showcase.

use gpui::{MouseDownEvent, Window, div, prelude::*, rgb};

use super::checkbox::Checkbox;
use super::radio::{Radio, RadioGroup};
use super::slider::{RangeSlider, Slider};
use super::switch::Switch;
use super::theme::MaterialTheme;

// ── Click handler alias ──────────────────────────────────────────────────────

pub(super) type ClickHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>;

// Label gap
pub(super) const LABEL_GAP: f32 = 12.0;

// ═══════════════════════════════════════════════════════════════════════════════
//  Demo / showcase
// ═══════════════════════════════════════════════════════════════════════════════

/// Renders a comprehensive showcase of all form controls.
///
/// Shows checkboxes, radio buttons, switches, sliders, and range sliders
/// in various states (normal, disabled, error, etc.).
///
/// # Example
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::controls;
///
/// let demo = controls::controls_demo(true); // dark mode
/// ```
#[expect(clippy::too_many_lines, reason = "baseline")]
pub fn controls_demo(dark: bool) -> impl IntoElement {
    let theme = MaterialTheme::from_appearance(dark);

    div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        // Checkboxes
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("CHECKBOXES"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            Checkbox::new(theme)
                                .checked(true)
                                .label("Checked")
                                .id("cb-checked"),
                        )
                        .child(
                            Checkbox::new(theme)
                                .checked(false)
                                .label("Unchecked")
                                .id("cb-unchecked"),
                        )
                        .child(
                            Checkbox::new(theme)
                                .indeterminate()
                                .label("Indeterminate")
                                .id("cb-indeterminate"),
                        )
                        .child(
                            Checkbox::new(theme)
                                .checked(true)
                                .label("Disabled checked")
                                .disabled(true)
                                .id("cb-disabled-on"),
                        )
                        .child(
                            Checkbox::new(theme)
                                .checked(false)
                                .label("Disabled unchecked")
                                .disabled(true)
                                .id("cb-disabled-off"),
                        )
                        .child(
                            Checkbox::new(theme)
                                .checked(false)
                                .label("Error state")
                                .error(true)
                                .id("cb-error"),
                        ),
                ),
        )
        // Radio buttons
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("RADIO BUTTONS"),
                )
                .child(
                    RadioGroup::new(theme)
                        .option("Option A (selected)", true, |_, _, _| {})
                        .option("Option B", false, |_, _, _| {})
                        .option("Option C", false, |_, _, _| {}),
                )
                .child(
                    div().flex().flex_col().gap_1().child(
                        Radio::new(theme)
                            .selected(true)
                            .label("Disabled selected")
                            .disabled(true)
                            .id("radio-disabled"),
                    ),
                ),
        )
        // Switches
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("SWITCHES"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(Switch::new(theme).on(true).label("On").id("sw-on"))
                        .child(Switch::new(theme).on(false).label("Off").id("sw-off"))
                        .child(
                            Switch::new(theme)
                                .on(true)
                                .with_icons()
                                .label("On with icon")
                                .id("sw-on-icon"),
                        )
                        .child(
                            Switch::new(theme)
                                .on(false)
                                .with_icons()
                                .label("Off with icon")
                                .id("sw-off-icon"),
                        )
                        .child(
                            Switch::new(theme)
                                .on(true)
                                .label("Disabled on")
                                .disabled(true)
                                .id("sw-disabled-on"),
                        )
                        .child(
                            Switch::new(theme)
                                .on(false)
                                .label("Disabled off")
                                .disabled(true)
                                .id("sw-disabled-off"),
                        ),
                ),
        )
        // Sliders
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("SLIDERS"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            Slider::new(theme)
                                .value(0.4)
                                .label("Volume")
                                .id("slider-basic"),
                        )
                        .child(
                            Slider::new(theme)
                                .value(0.7)
                                .label("Brightness")
                                .show_value_label(true)
                                .id("slider-label"),
                        )
                        .child(
                            Slider::new(theme)
                                .value(0.6)
                                .label("Quality (discrete)")
                                .steps(5)
                                .range_labels("Low", "High")
                                .id("slider-discrete"),
                        )
                        .child(
                            Slider::new(theme)
                                .value(0.5)
                                .label("Disabled")
                                .disabled(true)
                                .id("slider-disabled"),
                        ),
                ),
        )
        // Range sliders
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme.on_surface_variant))
                        .child("RANGE SLIDERS"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            RangeSlider::new(theme)
                                .range(0.2, 0.8)
                                .label("Price range")
                                .id("range-basic"),
                        )
                        .child(
                            RangeSlider::new(theme)
                                .range(0.0, 0.6)
                                .label("Temperature (discrete)")
                                .steps(6)
                                .id("range-discrete"),
                        )
                        .child(
                            RangeSlider::new(theme)
                                .range(0.3, 0.7)
                                .label("Disabled range")
                                .disabled(true)
                                .id("range-disabled"),
                        ),
                ),
        )
}
