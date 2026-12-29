//! Checkbox, radio, switch and slider.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::icon;
use gpui_pocket_ui::material::{CheckState, Checkbox, RadioGroup, RangeSlider, Slider, Switch};

use super::Router;
use crate::common::{column, section_label};

/// What the controls of the page hold.
#[derive(Default)]
pub(crate) struct State {
    agreed: bool,
    plan: usize,
    sync: bool,
    volume: Option<f32>,
    brightness: Option<f32>,
    range: Option<(f32, f32)>,
}

fn volume(state: &State, cx: &mut Context<Router>) -> Div {
    let value = state.volume.unwrap_or(40.0);
    div().child(format!("Volume: {value:.0}")).child(
        Slider::new("volume", "Volume")
            .bounds(0.0, 100.0)
            .value(value)
            .on_change(cx.listener(|this, to, _, cx| {
                this.selection.volume = Some(*to);
                cx.notify();
            })),
    )
}

fn price(state: &State, cx: &mut Context<Router>) -> Div {
    let (low, high) = state.range.unwrap_or((20.0, 70.0));
    div()
        .child(format!("Price in steps of 10: {low:.0} to {high:.0}"))
        .child(
            RangeSlider::new("price", "Lowest price", "Highest price")
                .bounds(0.0, 100.0)
                .step(10.0)
                .values(low, high)
                .on_change(cx.listener(|this, range, _, cx| {
                    this.selection.range = Some(*range);
                    cx.notify();
                })),
        )
}

fn marked(state: &State, cx: &mut Context<Router>) -> Slider {
    Slider::new("marked", "Brightness")
        .bounds(0.0, 100.0)
        .step(10.0)
        .ticks()
        .value_label(|value| format!("{value:.0} %").into())
        .value(state.brightness.unwrap_or(30.0))
        .on_change(cx.listener(|this, to, _, cx| {
            this.selection.brightness = Some(*to);
            cx.notify();
        }))
}

fn sliders(state: &State, cx: &mut Context<Router>) -> Div {
    column()
        .p_0()
        .child(volume(state, cx))
        .child(price(state, cx))
        .child("With ticks and a value label")
        .child(marked(state, cx))
        .child("Disabled")
        .child(
            Slider::new("slider-off", "Disabled slider")
                .value(0.5)
                .disabled(true),
        )
}

fn checkboxes(state: &State, cx: &mut Context<Router>) -> Div {
    column()
        .p_0()
        .child(section_label("Checkbox"))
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
        .child(Checkbox::new("cb-error", "I accept the terms").error("required"))
        .child(
            Checkbox::new("cb-error-on", "Checked, too late")
                .checked(true)
                .error("the offer has ended"),
        )
}

fn switches(state: &State, cx: &mut Context<Router>) -> Div {
    column()
        .p_0()
        .child(section_label("Switch"))
        .child(
            Switch::new("switch", "Sync")
                .on(state.sync)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.selection.sync = !this.selection.sync;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("switch-icons", "With icons")
                .on(state.sync)
                .on_icon(icon::CHECK)
                .off_icon(icon::CLOSE)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.selection.sync = !this.selection.sync;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("switch-icons-off", "With icons, off limits")
                .on(true)
                .on_icon(icon::CHECK)
                .disabled(true),
        )
        .child(
            Switch::new("switch-on", "On, off limits")
                .on(true)
                .disabled(true),
        )
        .child(Switch::new("switch-off", "Off, off limits").disabled(true))
}

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.selection;
    column()
        .child(checkboxes(state, cx))
        .child(section_label("Radio"))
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
        .child(switches(state, cx))
        .child(section_label("Slider"))
        .child(sliders(&router.selection, cx))
}
