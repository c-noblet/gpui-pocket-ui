//! A finger that set off sideways.
//!
//! gpui locks a swipe to the axis it starts along and sends a sideways one as scroll
//! events along x alone, from where the finger went down: what takes them leaves the
//! vertical swipes to the page.
//!
//! After a quick finger leaves, gpui goes on sending the same swipe while it coasts, from
//! the same place. What is there may have changed by then: an action removed the row, and
//! the next one moved up. So only an element that saw the finger land follows it: gpui
//! sends [`TouchPhase::Started`] once per finger, and never while coasting.

use gpui::{Pixels, Point, ScrollEvent, ScrollSource, TouchPhase, px};

/// What one Component follows of the sideways swipes.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Sideways {
    /// Where the swipe being followed started, and how far it went.
    held: Option<(Point<Pixels>, Pixels)>,
    /// Where a finger landed on something that coasts: gpui starts such a pan at once,
    /// empty, and its first movement says which way it goes.
    landed: Option<Point<Pixels>>,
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
        let started = event.touch_phase == TouchPhase::Started;
        let last = matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled);
        // The end of a swipe from elsewhere went to another element.
        self.held
            .take_if(|(from, _)| started || *from != event.position);
        let landed = self.landed.take() == Some(event.position);
        let first = self.held.is_none();
        let (from, before) = match self.held {
            Some(held) => held,
            None if last || !(started || landed) => return None,
            None if delta == Point::default() => {
                self.landed = Some(event.position);
                return None;
            }
            None => {
                let sideways = delta.x != px(0.0) && delta.y == px(0.0);
                if !sideways || !take(event.position) {
                    return None;
                }
                (event.position, px(0.0))
            }
        };
        let by = before + delta.x;
        self.held = (!last).then_some((from, by));
        Some(Step {
            from,
            by,
            first,
            last,
        })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{ScrollDelta, point};

    use super::*;

    fn send(swipe: &mut Sideways, phase: TouchPhase, at: f32, x: f32) -> Option<Pixels> {
        let event = ScrollEvent {
            position: point(px(at), px(10.0)),
            delta: ScrollDelta::Pixels(point(px(x), px(0.0))),
            touch_phase: phase,
            source: ScrollSource::Touch,
            ..Default::default()
        };
        swipe.step(&event, |_| true).map(|step| step.by)
    }

    #[test]
    fn a_swipe_is_followed_until_the_finger_leaves() {
        let mut swipe = Sideways::default();
        assert_eq!(
            send(&mut swipe, TouchPhase::Started, 5.0, 10.0),
            Some(px(10.0))
        );
        assert_eq!(
            send(&mut swipe, TouchPhase::Moved, 5.0, 10.0),
            Some(px(20.0))
        );
        assert_eq!(
            send(&mut swipe, TouchPhase::Ended, 5.0, 0.0),
            Some(px(20.0))
        );
        assert_eq!(
            send(&mut swipe, TouchPhase::Moved, 5.0, 90.0),
            None,
            "coasts"
        );
        assert_eq!(send(&mut swipe, TouchPhase::Ended, 5.0, 90.0), None);
    }

    #[test]
    fn an_element_that_did_not_see_the_finger_land_follows_nothing() {
        let mut swipe = Sideways::default();
        assert_eq!(send(&mut swipe, TouchPhase::Moved, 5.0, 90.0), None);
        assert_eq!(send(&mut swipe, TouchPhase::Moved, 5.0, 90.0), None);
        assert_eq!(send(&mut swipe, TouchPhase::Ended, 5.0, 90.0), None);
    }

    #[test]
    fn a_swipe_whose_end_was_missed_is_not_resumed_by_another() {
        let mut swipe = Sideways::default();
        send(&mut swipe, TouchPhase::Started, 5.0, 50.0);
        assert_eq!(send(&mut swipe, TouchPhase::Moved, 7.0, 50.0), None);
        assert_eq!(send(&mut swipe, TouchPhase::Ended, 5.0, 0.0), None);
    }

    #[test]
    fn a_finger_that_stops_what_coasts_begins_with_its_first_movement() {
        let mut swipe = Sideways::default();
        assert_eq!(send(&mut swipe, TouchPhase::Started, 5.0, 0.0), None);
        assert_eq!(send(&mut swipe, TouchPhase::Moved, 5.0, 0.0), None);
        assert_eq!(
            send(&mut swipe, TouchPhase::Moved, 5.0, 10.0),
            Some(px(10.0))
        );

        // It left without moving: what coasts later is not its own.
        send(&mut swipe, TouchPhase::Started, 5.0, 0.0);
        send(&mut swipe, TouchPhase::Ended, 5.0, 0.0);
        assert_eq!(send(&mut swipe, TouchPhase::Moved, 5.0, 90.0), None);
    }
}
