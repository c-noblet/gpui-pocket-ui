//! Checkbox, radio, switch and slider.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::{Checkbox, MaterialTheme, RadioGroup, RangeSlider, Slider, Switch};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme) -> Div {
    column()
        .child(section_label("Checkbox", theme))
        .child(
            Checkbox::new(theme)
                .checked(true)
                .label("Checked")
                .id("cb-on"),
        )
        .child(Checkbox::new(theme).label("Unchecked").id("cb-off"))
        .child(
            Checkbox::new(theme)
                .indeterminate()
                .label("Mixed")
                .id("cb-mixed"),
        )
        .child(section_label("Radio", theme))
        .child(
            RadioGroup::new(theme)
                .option("First", true, |_, _, _| {})
                .option("Second", false, |_, _, _| {}),
        )
        .child(section_label("Switch", theme))
        .child(Switch::new(theme).on(true).label("On").id("switch-on"))
        .child(Switch::new(theme).label("Off").id("switch-off"))
        .child(section_label("Slider", theme))
        .child(Slider::new(theme).value(0.4).label("Volume"))
        .child(RangeSlider::new(theme).range(0.2, 0.7).label("Range"))
}
