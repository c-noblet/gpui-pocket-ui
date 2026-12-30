//! What the host tests of the Components share.

#![expect(clippy::arithmetic_side_effects, reason = "test positions and counts")]

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Background, Bounds, Context, Entity, Hsla, KeyDownEvent, KeyUpEvent, Keystroke, Pixels, Point,
    Render, ScrollDelta, ScrollEvent, ScrollSource, TestAppContext, TouchEvent, TouchId,
    TouchPhase, VisualTestContext, Window, bounds, point, px, size,
};
use serde_json::Value;

use crate::theme::Theme;

/// How many times something happened.
#[derive(Clone, Default)]
pub(crate) struct Count(Rc<Cell<usize>>);

impl Count {
    pub(crate) fn add(&self) {
        self.0.set(self.0.get() + 1);
    }

    pub(crate) fn get(&self) -> usize {
        self.0.get()
    }
}

/// An active window showing `build`, with Pocket UI set up.
pub(crate) fn open<V: Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
) -> (Entity<V>, &mut VisualTestContext) {
    cx.update(|cx| crate::init(Theme::default(), cx));
    let (view, cx) = cx.add_window_view(build);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    (view, cx)
}

/// A mouse click in the middle of the control with this id.
pub(crate) fn tap(cx: &mut VisualTestContext, id: &'static str) {
    let center = cx.debug_bounds(id).expect("no such control").center();
    cx.simulate_click(center, gpui::Modifiers::none());
}

/// One event of a finger, as Android sends them.
pub(crate) fn touch(cx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>) {
    cx.simulate_event(TouchEvent {
        id: TouchId(1),
        phase,
        position,
        ..Default::default()
    });
}

/// A finger tap in the middle of the control with this id.
pub(crate) fn touch_tap(cx: &mut VisualTestContext, id: &'static str) {
    let center = cx.debug_bounds(id).expect("no such control").center();
    touch(cx, TouchPhase::Started, center);
    touch(cx, TouchPhase::Ended, center);
}

/// A finger that goes down at `from`, moves vertically by `by` and lifts.
pub(crate) fn swipe(cx: &mut VisualTestContext, from: Point<Pixels>, by: Pixels) {
    drag(cx, from, point(px(0.0), by));
}

/// A finger that goes down at `from`, moves by `by` and lifts.
pub(crate) fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, by: Point<Pixels>) {
    touch(cx, TouchPhase::Started, from);
    for step in 1..=4u8 {
        let share = f32::from(step) / 4.0;
        touch(
            cx,
            TouchPhase::Moved,
            from + point(by.x * share, by.y * share),
        );
    }
    touch(cx, TouchPhase::Ended, from + by);
}

/// What gpui goes on sending after a finger that left at speed: the same pan, from where
/// the finger went down, until it stops.
pub(crate) fn coast(cx: &mut VisualTestContext, from: Point<Pixels>, by: Point<Pixels>) {
    for touch_phase in [TouchPhase::Moved, TouchPhase::Moved, TouchPhase::Ended] {
        cx.simulate_event(ScrollEvent {
            position: from,
            delta: ScrollDelta::Pixels(by),
            touch_phase,
            source: ScrollSource::Touch,
            ..Default::default()
        });
        cx.run_until_parked();
    }
}

/// A key pressed and released. `simulate_keystrokes` does not release, and a
/// control clicks on release.
pub(crate) fn press(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).expect("not a key");
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
}

/// The nodes a screen reader is given: role, label, state and actions.
pub(crate) fn tree(cx: &mut VisualTestContext) -> Vec<Value> {
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("no accessibility tree");
    let tree: Value = serde_json::from_str(&json).expect("not JSON");
    let nodes = tree["nodes"].as_object().expect("no nodes");
    nodes.values().map(|node| node["aria"].clone()).collect()
}

/// Where each quad filled with `color` is, in dp.
pub(crate) fn filled(cx: &mut VisualTestContext, color: Hsla) -> Vec<Bounds<Pixels>> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let dp = |length: gpui::ScaledPixels| px(length.as_f32() / scale);
        window
            .painted_quads()
            .iter()
            .filter(|quad| quad.background == Background::from(color))
            .map(|quad| {
                let (at, of) = (quad.bounds.origin, quad.bounds.size);
                bounds(point(dp(at.x), dp(at.y)), size(dp(of.width), dp(of.height)))
            })
            .collect()
    })
}

/// Where each quad with a border of `color` is, in dp.
pub(crate) fn bordered(cx: &mut VisualTestContext, color: Hsla) -> Vec<Bounds<Pixels>> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let dp = |length: gpui::ScaledPixels| px(length.as_f32() / scale);
        window
            .painted_quads()
            .iter()
            .filter(|quad| quad.border_color == color)
            .map(|quad| {
                let (at, of) = (quad.bounds.origin, quad.bounds.size);
                bounds(point(dp(at.x), dp(at.y)), size(dp(of.width), dp(of.height)))
            })
            .collect()
    })
}

/// The corner radius, in dp, of the top left of every quad of the last frame.
pub(crate) fn radii(cx: &mut VisualTestContext) -> Vec<f32> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        quads
            .iter()
            .map(|quad| quad.corner_radii.top_left.as_f32() / scale)
            .collect()
    })
}
