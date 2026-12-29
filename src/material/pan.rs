//! A finger that moves sideways, told apart from one that scrolls.
//!
//! `gpui` turns a finger on the screen into scroll events once it has moved 8 px, and locks
//! each pan to one axis, the one it moved most along at that moment. So a pan is either
//! sideways or vertical for its whole life: a sideways one is taken here, a vertical one is
//! left to the page. Nothing claims the finger before its direction is known.

#![expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]

use std::rc::Rc;

use gpui::accesskit::Action;
use gpui::{
    App, Div, Entity, KeyDownEvent, Pixels, Point, ScrollEvent, ScrollHandle, ScrollSource,
    Stateful, TouchPhase, Window, point, prelude::*, px,
};

/// What a sideways pan is doing: how far it is from where it started.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pan {
    Moved(Pixels),
    Released(Pixels),
}

/// The pan in progress on one element.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) enum Track {
    #[default]
    Idle,
    /// A finger stopped a fling and has not moved yet.
    Armed,
    Dragging(Pixels),
}

impl Track {
    /// How far the finger has moved sideways; zero when it is not dragging.
    pub(crate) fn distance(self) -> Pixels {
        match self {
            Track::Dragging(total) => total,
            Track::Idle | Track::Armed => px(0.0),
        }
    }

    fn begin(delta: Point<Pixels>) -> Self {
        if delta == Point::default() {
            Track::Armed
        } else if delta.x.abs() > delta.y.abs() {
            Track::Dragging(delta.x)
        } else {
            Track::Idle
        }
    }

    fn pan(&mut self, phase: TouchPhase, delta: Point<Pixels>) -> Option<Pan> {
        match (phase, *self) {
            (TouchPhase::Started, _) | (TouchPhase::Moved, Track::Armed) => {
                *self = Self::begin(delta);
                (*self != Track::Idle).then(|| Pan::Moved(self.distance()))
            }
            (TouchPhase::Moved, Track::Dragging(total)) => {
                *self = Track::Dragging(total + delta.x);
                Some(Pan::Moved(total + delta.x))
            }
            (TouchPhase::Moved, Track::Idle) => None,
            (TouchPhase::Ended, Track::Dragging(total)) => {
                *self = Track::Idle;
                Some(Pan::Released(total + delta.x))
            }
            (TouchPhase::Ended | TouchPhase::Cancelled, _) => {
                *self = Track::Idle;
                None
            }
        }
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

/// Follow sideways pans of a finger that starts on `element`. `track` keeps the pan
/// between two frames.
pub(crate) fn follow<E: InteractiveElement>(
    element: E,
    track: Entity<Track>,
    on_pan: impl Fn(Pan, &mut Window, &mut App) + 'static,
) -> E {
    let on_pan = Rc::new(on_pan);
    element.on_scroll(move |event: &ScrollEvent, window, cx| {
        if event.source != ScrollSource::Touch {
            return;
        }
        let delta = event.delta.pixel_delta(px(16.0));
        let pan = track.update(cx, |track, context| {
            let before = *track;
            let pan = track.pan(event.touch_phase, delta);
            if *track != before {
                context.notify();
            }
            pan
        });
        if pan.is_some() || sideways(delta) {
            cx.stop_propagation();
        }
        if let Some(pan) = pan {
            on_pan(pan, window, cx);
        }
    })
}
