//! What the Components that scroll or swipe sideways share, on top of [`crate::sideways`].
//!
//! A sideways pan is taken here and a vertical one is left to the page: `gpui` locks each
//! pan to one axis once the finger has moved 8 px, so nothing claims the finger before its
//! direction is known.

#![expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]

use std::rc::Rc;

use gpui::accesskit::Action;
use gpui::{
    App, Div, Entity, KeyDownEvent, Pixels, Point, ScrollEvent, ScrollHandle, Stateful, TouchPhase,
    Window, point, prelude::*, px,
};

use crate::sideways::Sideways;

/// The swipe in progress on one element.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Track {
    swipe: Sideways,
    distance: Pixels,
}

impl Track {
    /// How far the finger has moved sideways; zero when it is not dragging.
    pub(crate) fn distance(self) -> Pixels {
        self.distance
    }
}

/// Whether a scroll goes sideways.
fn sideways(delta: Point<Pixels>) -> bool {
    delta.x.abs() > delta.y.abs()
}

/// Keep a sideways pan from also scrolling a page around `element`, which `gpui` would
/// otherwise move up and down by it. What scrolls sideways goes inside `element`.
pub(crate) fn hold<E: InteractiveElement>(element: E) -> E {
    element.on_scroll(|event, _, cx| {
        if sideways(event.delta.pixel_delta(px(16.0))) {
            cx.stop_propagation();
        }
    })
}

/// Scroll `handle` sideways by `by`: less than zero goes towards the start.
fn scroll(handle: &ScrollHandle, by: Pixels, window: &mut Window) {
    let offset = handle.offset();
    let x = (offset.x - by).max(-handle.max_offset().x).min(px(0.0));
    handle.set_offset(point(x, offset.y));
    window.refresh();
}

/// The left and right arrows, and the scroll actions of a screen reader, move what `handle`
/// scrolls by `step`. `element` is to take the focus.
pub(crate) fn scroll_keys(
    element: Stateful<Div>,
    handle: &ScrollHandle,
    step: Pixels,
) -> Stateful<Div> {
    let (key, left, right) = (handle.clone(), handle.clone(), handle.clone());
    element
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let by = match event.keystroke.key.as_str() {
                "left" => -step,
                "right" => step,
                _ => return,
            };
            cx.stop_propagation();
            scroll(&key, by, window);
        })
        .on_a11y_action(Action::ScrollLeft, move |_, window, _| {
            scroll(&left, -step, window);
        })
        .on_a11y_action(Action::ScrollRight, move |_, window, _| {
            scroll(&right, step, window);
        })
}

/// Follow the sideways swipes that start on `element`, and give `on_release` how far the
/// finger went when it lifts. `track` keeps the swipe between two frames.
pub(crate) fn follow<E: InteractiveElement>(
    element: E,
    track: Entity<Track>,
    on_release: impl Fn(Pixels, &mut Window, &mut App) + 'static,
) -> E {
    let on_release = Rc::new(on_release);
    element.on_scroll(move |event: &ScrollEvent, window, cx| {
        let step = track.update(cx, |track, context| {
            let step = track.swipe.step(event, |_| true)?;
            track.distance = if step.last { px(0.0) } else { step.by };
            context.notify();
            Some(step)
        });
        // What coasts after the finger left is kept from the page too.
        if step.is_some() || sideways(event.delta.pixel_delta(px(16.0))) {
            cx.stop_propagation();
        }
        let cancelled = event.touch_phase == TouchPhase::Cancelled;
        if let Some(step) = step.filter(|step| step.last && !cancelled) {
            on_release(step.by, window, cx);
        }
    })
}
