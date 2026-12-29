//! A finger that set off sideways.
//!
//! gpui locks a swipe to the axis it starts along and sends a sideways one as scroll
//! events along x alone, from where the finger went down: what takes them leaves the
//! vertical swipes to the page.

use gpui::{Pixels, Point, ScrollEvent, ScrollSource, TouchPhase, px};

/// What one Component follows of the sideways swipes.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Sideways {
    /// Where the swipe being followed started, and how far it went.
    held: Option<(Point<Pixels>, Pixels)>,
    /// Where the last one started: gpui goes on sending it while it coasts.
    ended: Option<Point<Pixels>>,
}

/// One step of a followed swipe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Step {
    /// Where the finger went down.
    pub(crate) from: Point<Pixels>,
    /// How far it is from there along x.
    pub(crate) by: Pixels,
    /// The first step of this swipe.
    pub(crate) first: bool,
    /// The finger left.
    pub(crate) last: bool,
}

impl Sideways {
    /// The step `event` makes, if it belongs to a swipe that `take` accepted from
    /// where it started. The caller stops the event then.
    #[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
    pub(crate) fn step(
        &mut self,
        event: &ScrollEvent,
        take: impl FnOnce(Point<Pixels>) -> bool,
    ) -> Option<Step> {
        if event.source != ScrollSource::Touch {
            return None;
        }
        let delta = event.delta.pixel_delta(px(0.0));
        let last = matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled);
        // A finger that stops a coasting page sends an empty `Started` as it lands.
        if event.touch_phase == TouchPhase::Started {
            (self.held, self.ended) = (None, None);
        }
        let first = self.held.is_none();
        let (from, before) = match self.held {
            Some(held) => held,
            None => {
                let sideways = delta.x != px(0.0) && delta.y == px(0.0);
                if last || !sideways || self.ended == Some(event.position) {
                    return None;
                }
                if !take(event.position) {
                    return None;
                }
                (event.position, px(0.0))
            }
        };
        let by = before + delta.x;
        self.held = (!last).then_some((from, by));
        if last {
            self.ended = Some(from);
        }
        Some(Step {
            from,
            by,
            first,
            last,
        })
    }
}
