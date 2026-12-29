//! Checkbox, radio, switch and slider.

use gpui::{Context, Div, prelude::*};
use gpui_pocket_ui::material::{
    CheckState, Checkbox, MaterialTheme, RadioGroup, RangeSlider, Slider, Switch,
};

use super::Router;
use crate::common::{column, section_label};

/// What the controls of the page hold.
#[derive(Default)]
pub(crate) struct State {
    agreed: bool,
    plan: usize,
    sync: bool,
}

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    let state = &router.selection;
    column()
        .child(section_label("Checkbox", theme))
        .child(
            Checkbox::new("cb", "I agree")
                .checked(state.agreed)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.selection.agreed = !this.selection.agreed;
                    cx.notify();
                })),
        )
        .child(Checkbox::new("cb-on", "Checked").checked(true))
        .child(Checkbox::new("cb-mixed", "Mixed").state(CheckState::Mixed))
        .child(Checkbox::new("cb-off", "Unchecked, off").disabled(true))
        .child(
            Checkbox::new("cb-on-off", "Checked, off")
                .checked(true)
                .disabled(true),
        )
        .child(Checkbox::new("cb-hidden", "Label for screen readers only").label_hidden())
        .child(section_label("Radio", theme))
        .child(
            RadioGroup::new("plan", "Plan")
                .option("First")
                .option("Second")
                .selected(Some(state.plan))
                .on_select(cx.listener(|this, index, _, cx| {
                    this.selection.plan = *index;
                    cx.notify();
                })),
        )
        .child(
            RadioGroup::new("plan-off", "Unavailable plan")
                .option("First, off")
                .option("Second, off")
                .selected(Some(0))
                .disabled(true),
        )
        .child(section_label("Switch", theme))
        .child(
            Switch::new("switch", "Sync")
                .on(state.sync)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.selection.sync = !this.selection.sync;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("switch-on", "On, off limits")
                .on(true)
                .disabled(true),
        )
        .child(Switch::new("switch-off", "Off, off limits").disabled(true))
        .child(section_label("Slider", theme))
        .child(Slider::new(theme).value(0.4).label("Volume"))
        .child(RangeSlider::new(theme).range(0.2, 0.7).label("Range"))
}
