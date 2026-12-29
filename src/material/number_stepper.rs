// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! A whole number with a button to take from it and one to add to it.
//!
//! ```rust,ignore
//! NumberStepper::new("guests", "Guests", ["One less", "One more"])
//!     .bounds(1, 12)
//!     .value(self.guests)
//!     .on_change(cx.listener(|this, to, _, cx| this.set_guests(*to, cx)));
//! ```
//!
//! Material 3 has no specification for it: the buttons are its icon buttons and the number
//! is body large.
//!
//! To a screen reader the number is adjustable. The arrow keys, Home and End change it too.

use std::rc::Rc;

use gpui::accesskit::{Action, Role};
use gpui::{
    App, Div, ElementId, KeyDownEvent, SharedString, Stateful, Window, div, prelude::*, px, rems,
    transparent_black,
};

use super::button::{Button, Variant};
use crate::a11y::{Flag, flag};
use crate::icon::{ADD, Icon, REMOVE};
use crate::pressable::TARGET;
use crate::theme::{Colors, Theme};

/// Room between the label and the buttons, and around the number.
const GAP: f32 = 8.0;
/// Width of the focus ring.
const RING: f32 = 2.0;
/// Size and line of the label and the number, in rems.
const TEXT: (f32, f32) = (1.0, 1.5);
/// Opacity of disabled content.
const DISABLED: f32 = 0.38;

/// Runs with the new number.
type OnChange = Rc<dyn Fn(&i64, &mut Window, &mut App)>;

/// The range and the step of the number.
#[derive(Debug, Clone, Copy)]
struct Scale {
    min: i64,
    max: i64,
    step: i64,
}

impl Scale {
    fn clamp(self, value: i64) -> i64 {
        value.min(self.max).max(self.min)
    }

    /// The number `key` leads to from `value`.
    fn after(self, key: &str, value: i64) -> Option<i64> {
        let to = match key {
            "left" | "down" => value.saturating_sub(self.step),
            "right" | "up" => value.saturating_add(self.step),
            "home" => self.min,
            "end" => self.max,
            _ => return None,
        };
        Some(self.clamp(to))
    }
}

/// A number chosen step by step.
#[derive(IntoElement)]
pub struct NumberStepper {
    id: SharedString,
    label: SharedString,
    buttons: [SharedString; 2],
    value: i64,
    scale: Scale,
    disabled: bool,
    on_change: Option<OnChange>,
}

impl NumberStepper {
    /// `label` names the number and `buttons` the one that takes a step from it and the one
    /// that adds it. The number goes from 0 to 100 by 1 until told otherwise.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        buttons: [impl Into<SharedString>; 2],
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            buttons: buttons.map(Into::into),
            value: 0,
            scale: Scale {
                min: 0,
                max: 100,
                step: 1,
            },
            disabled: false,
            on_change: None,
        }
    }

    /// The number shown, kept within the bounds.
    pub fn value(mut self, value: i64) -> Self {
        self.value = value;
        self
    }

    /// The smallest and the largest number.
    pub fn bounds(mut self, min: i64, max: i64) -> Self {
        self.scale.min = min;
        self.scale.max = max.max(min);
        self
    }

    /// What one press adds or takes.
    pub fn step(mut self, step: i64) -> Self {
        self.scale.step = step.max(1);
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs with the new number. The app changes what is shown.
    pub fn on_change(mut self, on_change: impl Fn(&i64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    /// The button that goes to `to`, greyed at the end of the range.
    fn button(&self, end: &str, icon: &'static str, label: usize, key: &str) -> Button {
        let value = self.scale.clamp(self.value);
        let to = self.scale.after(key, value).unwrap_or(value);
        let id = ElementId::Name(format!("{}-{end}", self.id).into());
        let button = Button::icon(id, Icon::new(icon, self.buttons[label].clone()))
            .variant(Variant::Outlined)
            .disabled(self.disabled || to == value);
        match self.on_change.clone() {
            Some(change) => button.on_click(move |_, window, cx| change(&to, window, cx)),
            None => button,
        }
    }

    /// The number: the adjustable node, focused and moved by the arrows.
    fn number(&self, colors: &Colors) -> Stateful<Div> {
        let value = self.scale.clamp(self.value);
        let selector = self.id.clone();
        let ring = colors.primary;
        let ink = if self.disabled {
            colors.on_surface.opacity(DISABLED)
        } else {
            colors.on_surface
        };
        let number = div()
            .id("number")
            .debug_selector(move || selector.to_string())
            .role(Role::SpinButton)
            .aria_label(self.label.clone())
            .aria_value(value.to_string())
            .aria_numeric_value(as_f64(value))
            .aria_min_numeric_value(as_f64(self.scale.min))
            .aria_max_numeric_value(as_f64(self.scale.max))
            .aria_numeric_value_step(as_f64(self.scale.step))
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(TARGET))
            .min_h(px(TARGET))
            .px(px(GAP))
            .rounded_full()
            .border(px(RING))
            .border_color(transparent_black())
            .text_size(rems(TEXT.0))
            .line_height(rems(TEXT.1))
            .text_color(ink)
            .child(value.to_string());
        if self.disabled {
            return flag(number, Flag::Disabled);
        }
        let number = number
            .tab_index(0)
            .focus_visible(move |style| style.border_color(ring));
        match self.on_change.clone() {
            Some(change) => adjustable(number, self.scale, value, change),
            None => number,
        }
    }
}

#[expect(clippy::as_conversions, reason = "a screen reader is told a float")]
fn as_f64(value: i64) -> f64 {
    value as f64
}

/// Wires the keys and the screen reader's actions.
fn adjustable(number: Stateful<Div>, scale: Scale, value: i64, change: OnChange) -> Stateful<Div> {
    let go = Rc::new(move |key: &str, window: &mut Window, cx: &mut App| {
        match scale.after(key, value) {
            Some(to) if to != value => {
                change(&to, window, cx);
                true
            }
            found => found.is_some(),
        }
    });
    let keys = go.clone();
    let number = number.on_key_down(move |event: &KeyDownEvent, window, cx| {
        if keys(event.keystroke.key.as_str(), window, cx) {
            cx.stop_propagation();
        }
    });
    [
        (Action::ScrollLeft, "left"),
        (Action::Decrement, "left"),
        (Action::ScrollRight, "right"),
        (Action::Increment, "right"),
    ]
    .into_iter()
    .fold(number, |number, (action, key)| {
        let go = go.clone();
        number.on_a11y_action(action, move |_, window, cx| {
            go(key, window, cx);
        })
    })
}

impl RenderOnce for NumberStepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let less = self.button("less", REMOVE, 0, "left");
        let more = self.button("more", ADD, 1, "right");
        let number = self.number(&colors);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(GAP))
            .w_full()
            .child(
                div()
                    .min_w_0()
                    .text_size(rems(TEXT.0))
                    .line_height(rems(TEXT.1))
                    .text_color(colors.on_surface)
                    .child(self.label),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(less)
                    .child(number)
                    .child(more),
            )
    }
}

#[cfg(test)]
mod tests;
