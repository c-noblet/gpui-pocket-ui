// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 slider, with one handle or two.
//!
//! ```rust,ignore
//! Slider::new("volume", "Volume")
//!     .bounds(0.0, 100.0)
//!     .value(self.volume)
//!     .on_change(cx.listener(|this, value, _, cx| this.set_volume(*value, cx)));
//! RangeSlider::new("price", "Lowest price", "Highest price").values(self.low, self.high);
//! ```
//!
//! A tap on the track moves the handle there. A handle is dragged by its own
//! 48 dp in any direction. Elsewhere on the track, a finger that sets off sideways
//! takes the nearest handle with it, and one that sets off up or down scrolls the
//! page: gpui locks a swipe to the axis it starts along. Arrows, home and end move a
//! focused handle, and a screen reader moves it with its scroll gestures.
//!
//! `ticks` marks each step, and `value_label` shows the value in the app's words over
//! a handle that is dragged or has the keyboard focus.
//!
//! <https://m3.material.io/components/sliders/specs>
//! Numbers from `SliderTokens` of androidx.compose.material3 (Apache-2.0):
//! <https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SliderTokens.kt>

use std::rc::Rc;

use gpui::accesskit::{Action, Orientation, Role};
use gpui::{
    App, Bounds, DispatchPhase, Div, ElementId, Entity, FocusHandle, FontWeight, Hitbox,
    HitboxBehavior, Hsla, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, ScrollEvent, SharedString, Stateful, TouchDragEvent, TouchPhase, Window, canvas,
    div, fill, point, prelude::*, px, rems, size, transparent_black,
};

use crate::a11y::{Flag, flag};
use crate::pressable::TARGET;
use crate::sideways::Sideways;
use crate::theme::{Colors, Theme};

const TRACK: f32 = 16.0;
const HANDLE_WIDTH: f32 = 4.0;
const HANDLE_HEIGHT: f32 = 44.0;
/// Room between a handle and the track on each side.
const HANDLE_SPACE: f32 = 6.0;
/// The room a handle takes in the track.
const SLOT: f32 = HANDLE_WIDTH + 2.0 * HANDLE_SPACE;
const RING: f32 = 2.0;
/// How many key presses cross a slider that has no step.
const PRESSES: f32 = 20.0;
const DISABLED_ACTIVE: f32 = 0.38;
const DISABLED_INACTIVE: f32 = 0.12;
/// Side of a tick: `StopIndicatorSize`.
const TICK: f32 = 4.0;
/// More steps than this are not marked: the ticks would touch.
const MOST_TICKS: f32 = 100.0;
/// Text size and line of the value label, `LabelLarge`, in rems.
const LABEL: (f32, f32) = (0.875, 1.25);

/// The handles of one slider: one value, or the two ends of a range.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Values {
    One(f32),
    Two(f32, f32),
}

impl Values {
    fn get(self, handle: usize) -> f32 {
        match self {
            Self::One(value) => value,
            Self::Two(low, high) => [low, high][handle.min(1)],
        }
    }

    fn count(self) -> usize {
        match self {
            Self::One(_) => 1,
            Self::Two(..) => 2,
        }
    }

    /// Move one handle; the two ends of a range do not cross.
    fn with(self, handle: usize, value: f32) -> Self {
        match self {
            Self::One(_) => Self::One(value),
            Self::Two(low, high) if handle == 0 => Self::Two(value.min(high), low.max(high)),
            Self::Two(low, high) => Self::Two(low.min(high), value.max(low)),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Scale {
    min: f32,
    max: f32,
    step: Option<f32>,
}

impl Scale {
    fn clamp(self, value: f32) -> f32 {
        value.clamp(self.min, self.max.max(self.min))
    }

    fn snap(self, value: f32) -> f32 {
        let value = match self.step {
            Some(step) if step > 0.0 => self.min + ((value - self.min) / step).round() * step,
            _ => value,
        };
        self.clamp(value)
    }

    /// What one key press adds.
    fn nudge(self) -> f32 {
        self.step.unwrap_or((self.max - self.min) / PRESSES)
    }

    fn fraction(self, value: f32) -> f32 {
        if self.max > self.min {
            (self.clamp(value) - self.min) / (self.max - self.min)
        } else {
            0.0
        }
    }

    /// The width a handle's middle can travel.
    fn travel(bounds: Bounds<Pixels>, count: usize) -> f32 {
        let slots = if count > 1 { 2.0 * SLOT } else { SLOT };
        (f32::from(bounds.size.width) - slots).max(1.0)
    }

    /// Where the middle of a handle is, from the left of the window.
    fn middle(self, bounds: Bounds<Pixels>, values: Values, handle: usize) -> f32 {
        let before = if handle == 0 { 0.0 } else { SLOT };
        f32::from(bounds.left())
            + before
            + SLOT / 2.0
            + self.fraction(values.get(handle)) * Self::travel(bounds, values.count())
    }
}

/// A handle being dragged: where the finger was, and what the handle showed.
#[derive(Debug, Clone, Copy)]
struct Drag {
    handle: usize,
    from_x: f32,
    from_value: f32,
}

type OnValues = Rc<dyn Fn(Values, &mut Window, &mut App)>;
type Format = Rc<dyn Fn(f32) -> SharedString>;

/// What the two sliders are, once their values are known.
struct Parts {
    id: SharedString,
    labels: [SharedString; 2],
    values: Values,
    scale: Scale,
    disabled: bool,
    on_change: Option<OnValues>,
    ticks: bool,
    value_label: Option<Format>,
}

impl Parts {
    fn new(id: SharedString, labels: [SharedString; 2], values: Values) -> Self {
        Self {
            id,
            labels,
            values,
            scale: Scale {
                min: 0.0,
                max: 1.0,
                step: None,
            },
            disabled: false,
            on_change: None,
            ticks: false,
            value_label: None,
        }
    }

    /// The id of a handle: the slider's own, or with its end for a range.
    fn handle_id(&self, handle: usize) -> SharedString {
        match self.values {
            Values::One(_) => self.id.clone(),
            Values::Two(..) => format!("{}-{}", self.id, ["start", "end"][handle.min(1)]).into(),
        }
    }
}

/// What a pointer needs to move a handle.
#[derive(Clone)]
struct Gesture {
    drag: Entity<State>,
    values: Values,
    scale: Scale,
    on_change: OnValues,
}

impl Gesture {
    fn set(&self, handle: usize, value: f32, window: &mut Window, cx: &mut App) {
        let values = self.values.with(handle, self.scale.snap(value));
        (self.on_change)(values, window, cx);
    }

    /// The handle whose 48 dp holds `position`, else the nearest one.
    fn nearest(&self, bounds: Bounds<Pixels>, position: Point<Pixels>) -> (usize, bool) {
        let x = f32::from(position.x);
        let distance = |handle| (self.scale.middle(bounds, self.values, handle) - x).abs();
        let mut best = 0;
        if self.values.count() > 1 {
            let (low, high) = (distance(0), distance(1));
            // Two handles in one place: the side decides.
            let right = x > self.scale.middle(bounds, self.values, 0);
            if high < low || (high - low).abs() <= SLOT && right {
                best = 1;
            }
        }
        (best, distance(best) <= TARGET / 2.0)
    }

    fn start(&self, handle: usize, x: Pixels, from_value: f32, cx: &mut App) {
        let drag = Drag {
            handle,
            from_x: f32::from(x),
            from_value,
        };
        self.drag.update(cx, |state, cx| {
            state.drag = Some(drag);
            cx.notify();
        });
    }

    fn move_to(&self, x: Pixels, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Some(drag) = self.drag.read(cx).drag else {
            return;
        };
        let by = (f32::from(x) - drag.from_x) / Scale::travel(bounds, self.values.count());
        let value = drag.from_value + by * (self.scale.max - self.scale.min);
        self.set(drag.handle, value, window, cx);
    }

    fn end(&self, cx: &mut App) {
        self.drag.update(cx, |state, cx| {
            if state.drag.take().is_some() {
                // The value label goes.
                cx.notify();
            }
        });
    }

    /// A mouse, or the tap of a finger: down anywhere jumps there.
    fn press(&self, hitbox: &Hitbox, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let bounds = hitbox.bounds;
        let (handle, on_handle) = self.nearest(bounds, position);
        let mut value = self.values.get(handle);
        if !on_handle {
            let middle = self.scale.middle(bounds, self.values, handle);
            let by = (f32::from(position.x) - middle) / Scale::travel(bounds, self.values.count());
            value = self
                .scale
                .snap(value + by * (self.scale.max - self.scale.min));
            self.set(handle, value, window, cx);
        }
        self.start(handle, position.x, value, cx);
    }

    fn listen(self, hitbox: Hitbox, window: &mut Window) {
        self.clone().on_finger(hitbox.clone(), window);
        self.clone().on_swipe(hitbox.clone(), window);
        self.on_mouse(hitbox, window);
    }

    /// A finger that set off sideways away from the handles.
    #[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
    fn on_swipe(self, area: Hitbox, window: &mut Window) {
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let step = self.drag.update(cx, |state, _| {
                state
                    .swipe
                    .step(event, |_| area.should_handle_scroll(window))
            });
            let Some(step) = step else {
                return;
            };
            cx.stop_propagation();
            if step.first {
                let (handle, _) = self.nearest(area.bounds, step.from);
                let middle = self.scale.middle(area.bounds, self.values, handle);
                self.start(handle, px(middle), self.values.get(handle), cx);
            }
            self.move_to(step.from.x + step.by, area.bounds, window, cx);
            if step.last {
                self.end(cx);
            }
        });
    }

    fn on_finger(self, area: Hitbox, window: &mut Window) {
        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            match event.phase {
                // Only a finger on a handle keeps the page from scrolling.
                TouchPhase::Started if area.is_hovered(window) => {
                    let (handle, on_handle) = self.nearest(area.bounds, event.start_position);
                    if on_handle {
                        window.prevent_default();
                        let from = self.values.get(handle);
                        self.start(handle, event.start_position.x, from, cx);
                    }
                }
                TouchPhase::Started => {}
                TouchPhase::Moved => self.move_to(event.position.x, area.bounds, window, cx),
                TouchPhase::Ended | TouchPhase::Cancelled => self.end(cx),
            }
        });
    }

    fn on_mouse(self, area: Hitbox, window: &mut Window) {
        let (down, moved, over) = (self.clone(), self.clone(), area.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble
                && event.button == MouseButton::Left
                && over.is_hovered(window)
            {
                window.prevent_default();
                down.press(&over, event.position, window, cx);
            }
        });
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble && event.pressed_button == Some(MouseButton::Left) {
                moved.move_to(event.position.x, area.bounds, window, cx);
            }
        });
        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble {
                self.end(cx);
            }
        });
    }
}

/// The focusable handle, with its node for a screen reader.
fn handle(parts: &Parts, index: usize, focus: &FocusHandle, colors: &Colors) -> Stateful<Div> {
    let id = parts.handle_id(index);
    let selector = id.clone();
    let (scale, current) = (parts.scale, parts.values.get(index));
    let ring = colors.primary;
    let base = div()
        .id(ElementId::Name(id))
        .debug_selector(move || selector.to_string())
        .role(Role::Slider)
        .aria_label(parts.labels[index.min(1)].clone())
        .aria_numeric_value(f64::from(scale.clamp(current)))
        .aria_min_numeric_value(f64::from(scale.min))
        .aria_max_numeric_value(f64::from(scale.max))
        .aria_numeric_value_step(f64::from(scale.nudge()))
        .aria_orientation(Orientation::Horizontal)
        .absolute()
        .top_0()
        .left(px((SLOT - TARGET) / 2.0))
        .w(px(TARGET))
        .h(px(TARGET))
        .rounded_full()
        .border(px(RING))
        .border_color(transparent_black());
    if parts.disabled {
        return flag(base, Flag::Disabled);
    }
    let base = base.track_focus(focus);
    let Some(on_change) = parts.on_change.clone() else {
        return base;
    };
    let values = parts.values;
    let set = Rc::new(move |value: f32, window: &mut Window, cx: &mut App| {
        let next = values.with(index, scale.snap(value));
        if next != values {
            on_change(next, window, cx);
        }
    });
    let (down, up, keys) = (set.clone(), set.clone(), set);
    base.focus_visible(move |style| style.border_color(ring))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let to = match event.keystroke.key.as_str() {
                "left" | "down" => current - scale.nudge(),
                "right" | "up" => current + scale.nudge(),
                "home" => scale.min,
                "end" => scale.max,
                _ => return,
            };
            cx.stop_propagation();
            keys(to, window, cx);
        })
        .on_a11y_action(Action::ScrollLeft, move |_, window, cx| {
            down(current - scale.nudge(), window, cx);
        })
        .on_a11y_action(Action::ScrollRight, move |_, window, cx| {
            up(current + scale.nudge(), window, cx);
        })
}

/// The colours of the active track, the inactive one and the handles.
fn paint(disabled: bool, c: &Colors) -> (Hsla, Hsla, Hsla) {
    if disabled {
        let strong = c.on_surface.opacity(DISABLED_ACTIVE);
        (strong, c.on_surface.opacity(DISABLED_INACTIVE), strong)
    } else {
        (c.primary, c.secondary_container, c.primary)
    }
}

/// The layer under the track that takes pointers.
fn pointer_area(gesture: Option<Gesture>) -> impl IntoElement {
    canvas(
        |bounds, area, _| area.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, painted, _| {
            if let Some(gesture) = gesture {
                gesture.listen(hitbox, painted);
            }
        },
    )
    .absolute()
    .size_full()
}

fn segment(share: f32, color: Hsla) -> Div {
    div()
        .flex_grow(share)
        .flex_shrink(1.0)
        .flex_basis(px(0.0))
        .h(px(TRACK))
        .rounded_full()
        .bg(color)
}

/// What the handles have between frames.
struct State {
    drag: Option<Drag>,
    swipe: Sideways,
    focus: [FocusHandle; 2],
}

/// The value of one handle in the app's words, over it.
fn value_label(text: SharedString, colors: &Colors) -> Div {
    let drawn = div()
        .debug_selector(|| "slider-value".into())
        .flex_none()
        .whitespace_nowrap()
        .px(px(12.0))
        .py(px(4.0))
        .rounded_full()
        .bg(colors.inverse_surface)
        .text_color(colors.inverse_on_surface)
        .text_size(rems(LABEL.0))
        .line_height(rems(LABEL.1))
        .font_weight(FontWeight::MEDIUM)
        .child(text);
    div()
        .absolute()
        .bottom(px(TARGET))
        .left(px(-TARGET * 2.0))
        .right(px(-TARGET * 2.0))
        .flex()
        .justify_center()
        .child(drawn)
}

/// Where the tick of `fraction` is, from the left of a track `width` wide: along the
/// same line as the handles, which take room in the track.
fn tick_at(fraction: f32, width: f32, scale: Scale, values: Values) -> f32 {
    let slots = if values.count() > 1 { 2.0 * SLOT } else { SLOT };
    let along = SLOT / 2.0 + fraction * (width - slots).max(0.0);
    let Values::Two(low, high) = values else {
        return along;
    };
    let (low, high) = (scale.fraction(low), scale.fraction(high));
    let between = if high > low {
        ((fraction - low) / (high - low)).clamp(0.0, 1.0)
    } else if fraction > low {
        1.0
    } else {
        0.0
    };
    along + SLOT * between
}

/// A dot at each step, in the colour of the other part of the track.
#[expect(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "lengths in floats and at most a hundred ticks"
)]
fn ticks(parts: &Parts, colors: &Colors) -> Option<impl IntoElement> {
    let (scale, values) = (parts.scale, parts.values);
    let step = scale.step.filter(|step| parts.ticks && *step > 0.0)?;
    let steps = ((scale.max - scale.min) / step).round();
    if !(1.0..=MOST_TICKS).contains(&steps) {
        return None;
    }
    let (active, inactive, _) = paint(parts.disabled, colors);
    let draw = move |bounds: Bounds<Pixels>, window: &mut Window| {
        let width = f32::from(bounds.size.width);
        let (low, high) = match values {
            Values::One(value) => (0.0, scale.fraction(value)),
            Values::Two(low, high) => (scale.fraction(low), scale.fraction(high)),
        };
        for tick in 0..=steps as u16 {
            let fraction = f32::from(tick) / steps;
            let x = tick_at(fraction, width, scale, values);
            let hidden = (0..values.count()).any(|handle| {
                let value = scale.fraction(values.get(handle));
                (x - tick_at(value, width, scale, values)).abs() < SLOT / 2.0
            });
            if hidden {
                continue;
            }
            let on_active = fraction >= low && fraction <= high;
            let color = if on_active { inactive } else { active };
            let corner = point(
                bounds.left() + px(x - TICK / 2.0),
                bounds.center().y - px(TICK / 2.0),
            );
            let dot = Bounds::new(corner, size(px(TICK), px(TICK)));
            window.paint_quad(fill(dot, color).corner_radii(px(TICK / 2.0)));
        }
    };
    Some(
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| draw(bounds, window),
        )
        .absolute()
        .size_full(),
    )
}

/// The room of one handle in the track, with its bar.
fn slot(parts: &Parts, index: usize, focus: &FocusHandle, shown: bool, colors: &Colors) -> Div {
    let (_, _, bar) = paint(parts.disabled, colors);
    div()
        .relative()
        .flex_none()
        .w(px(SLOT))
        .h(px(TARGET))
        .child(
            div()
                .absolute()
                .left(px(HANDLE_SPACE))
                .top(px((TARGET - HANDLE_HEIGHT) / 2.0))
                .w(px(HANDLE_WIDTH))
                .h(px(HANDLE_HEIGHT))
                .rounded_full()
                .bg(bar),
        )
        .child(handle(parts, index, focus, colors))
        .children(
            parts
                .value_label
                .as_ref()
                .filter(|_| shown && !parts.disabled)
                .map(|format| value_label(format(parts.values.get(index)), colors)),
        )
}

fn track(
    parts: &Parts,
    gesture: Option<Gesture>,
    focus: &[FocusHandle; 2],
    shown: [bool; 2],
    colors: &Colors,
) -> Div {
    let (active, inactive, _) = paint(parts.disabled, colors);
    let [first_focus, second_focus] = focus;
    let [first_shown, second_shown] = shown;
    let track = div()
        .relative()
        .flex()
        .items_center()
        .w_full()
        .min_w(px(TARGET * 2.0))
        .h(px(TARGET))
        .child(pointer_area(gesture));
    let first = parts.scale.fraction(parts.values.get(0));
    let low = slot(parts, 0, first_focus, first_shown, colors);
    let track = match parts.values {
        Values::One(_) => track
            .child(segment(first, active))
            .child(low)
            .child(segment(1.0 - first, inactive)),
        Values::Two(..) => {
            let second = parts.scale.fraction(parts.values.get(1));
            track
                .child(segment(first, inactive))
                .child(low)
                .child(segment(second - first, active))
                .child(slot(parts, 1, second_focus, second_shown, colors))
                .child(segment(1.0 - second, inactive))
        }
    };
    track.children(ticks(parts, colors))
}

fn render(parts: Parts, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let colors = Theme::colors(window, cx);
    let state = window.use_keyed_state(ElementId::Name(parts.id.clone()), cx, |_, cx| State {
        drag: None,
        swipe: Sideways::default(),
        focus: [(); 2].map(|()| cx.focus_handle().tab_index(0).tab_stop(true)),
    });
    let focus = state.read(cx).focus.clone();
    let dragged = state.read(cx).drag.map(|drag| drag.handle);
    let keyboard = window.last_input_was_keyboard();
    let shown = [0, 1].map(|i| {
        dragged == Some(i) || keyboard && focus.get(i).is_some_and(|f| f.is_focused(window))
    });
    let gesture = parts
        .on_change
        .clone()
        .filter(|_| !parts.disabled)
        .map(|on_change| Gesture {
            drag: state,
            values: parts.values,
            scale: parts.scale,
            on_change,
        });
    track(&parts, gesture, &focus, shown, &colors)
}

/// The builders the two sliders share.
macro_rules! slider_methods {
    () => {
        /// The lowest and highest values; 0 and 1 by default.
        pub fn bounds(mut self, min: f32, max: f32) -> Self {
            self.parts.scale.min = min;
            self.parts.scale.max = max;
            self
        }

        /// Only values this far apart, counted from the lowest.
        pub fn step(mut self, step: f32) -> Self {
            self.parts.scale.step = Some(step);
            self
        }

        /// Mark each step with a dot, up to a hundred steps.
        pub fn ticks(mut self) -> Self {
            self.parts.ticks = true;
            self
        }

        /// Show what `format` says of a value over the handle that is dragged or has
        /// the keyboard focus. The Component writes no text of its own.
        pub fn value_label(mut self, format: impl Fn(f32) -> SharedString + 'static) -> Self {
            self.parts.value_label = Some(Rc::new(format));
            self
        }

        /// Shown greyed, and neither moved nor focused.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.parts.disabled = disabled;
            self
        }
    };
}

/// A value picked along a line.
#[derive(IntoElement)]
pub struct Slider {
    parts: Parts,
}

impl Slider {
    /// `label` names it for screen readers; show it next to the slider too.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            parts: Parts::new(id.into(), [label.clone(), label], Values::One(0.0)),
        }
    }

    /// Where the handle is.
    pub fn value(mut self, value: f32) -> Self {
        self.parts.values = Values::One(value);
        self
    }

    /// Runs with the new value while the handle moves. The app stores it.
    pub fn on_change(mut self, on_change: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.parts.on_change = Some(Rc::new(move |values: Values, window, cx| {
            on_change(&values.get(0), window, cx);
        }));
        self
    }

    slider_methods!();
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render(self.parts, window, cx)
    }
}

/// A range picked along a line, with a handle at each end.
#[derive(IntoElement)]
pub struct RangeSlider {
    parts: Parts,
}

impl RangeSlider {
    /// The labels name the two handles for screen readers. Their ids are
    /// `{id}-start` and `{id}-end`.
    pub fn new(
        id: impl Into<SharedString>,
        start_label: impl Into<SharedString>,
        end_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            parts: Parts::new(
                id.into(),
                [start_label.into(), end_label.into()],
                Values::Two(0.0, 1.0),
            ),
        }
    }

    /// Where the two handles are.
    pub fn values(mut self, start: f32, end: f32) -> Self {
        self.parts.values = Values::Two(start.min(end), start.max(end));
        self
    }

    /// Runs with both ends while a handle moves. The app stores them.
    pub fn on_change(
        mut self,
        on_change: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.parts.on_change = Some(Rc::new(move |values: Values, window, cx| {
            on_change(&(values.get(0), values.get(1)), window, cx);
        }));
        self
    }

    slider_methods!();
}

impl RenderOnce for RangeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render(self.parts, window, cx)
    }
}

#[cfg(test)]
mod tests;
