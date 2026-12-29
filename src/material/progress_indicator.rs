// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! Material 3 progress indicators: a bar and a circle, with a known value or without.
//!
//! ```rust,ignore
//! LinearProgressIndicator::new("upload", "Upload").progress(0.6);
//! CircularProgressIndicator::new("sync", "Synchronising");
//! ```
//!
//! A screen reader is given the label and the value in percent. It is not told when the
//! value changes: the app says what it wants heard with `gpui_pocket::announce`. The
//! indicators do not call it, since they hold no state and write no words of their own.
//!
//! <https://m3.material.io/components/progress-indicators/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`LinearProgressIndicatorTokens`], [`CircularProgressIndicatorTokens`] and
//! [`ProgressIndicator.kt`].
//!
//! [`LinearProgressIndicatorTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/LinearProgressIndicatorTokens.kt
//! [`CircularProgressIndicatorTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/CircularProgressIndicatorTokens.kt
//! [`ProgressIndicator.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/ProgressIndicator.kt

#![expect(
    clippy::arithmetic_side_effects,
    reason = "lengths, angles and times in floats"
)]

use std::time::Duration;

use gpui::accesskit::Role;
use gpui::{
    Animation, AnimationExt, App, Bounds, Div, ElementId, Hsla, LineCap, PathBuilder, PathStyle,
    Pixels, SharedString, Stateful, StrokeOptions, Window, canvas, div, fill, point, prelude::*,
    px, size,
};

use crate::theme::Theme;

/// Height of the bar, and width of the circle's stroke.
const THICKNESS: f32 = 4.0;
/// Room between the indicator and its track.
const GAP: f32 = 4.0;
/// The dot that marks the end of a bar with a value.
const STOP: f32 = 4.0;
/// Diameter of the circle.
const DIAMETER: f32 = 40.0;
/// One cycle of the bar without a value, in milliseconds.
const LINEAR_CYCLE: f32 = 1750.0;
/// Delay and duration, in milliseconds, of the head and the tail of its two lines.
const LINES: [[(f32, f32); 2]; 2] = [
    [(0.0, 1000.0), (250.0, 1000.0)],
    [(650.0, 850.0), (900.0, 850.0)],
];
/// One cycle of the circle without a value, in milliseconds.
const CIRCULAR_CYCLE: f32 = 6000.0;
/// The shortest and longest arc of that circle, in turns.
const ARC: (f32, f32) = (0.1, 0.87);
/// Degrees it turns steadily in one cycle.
const ROTATION: f32 = 1080.0;
/// The four extra quarter turns of a cycle: how often, and how long each takes.
const STEP: (f32, f32) = (1500.0, 300.0);
/// `EasingEmphasizedAccelerate`, `EasingEmphasizedDecelerate` and `EasingStandard`.
const ACCELERATE: [f32; 4] = [0.3, 0.0, 0.8, 0.15];
const DECELERATE: [f32; 4] = [0.05, 0.7, 0.1, 1.0];
const STANDARD: [f32; 4] = [0.2, 0.0, 0.0, 1.0];
/// Degrees between two points of a drawn arc.
const ARC_STEP: f32 = 4.0;

/// A horizontal bar that fills from the start. It takes the width of its parent.
#[derive(IntoElement)]
pub struct LinearProgressIndicator {
    id: ElementId,
    label: SharedString,
    progress: Option<f32>,
}

/// A circle that fills clockwise from the top.
#[derive(IntoElement)]
pub struct CircularProgressIndicator {
    id: ElementId,
    label: SharedString,
    progress: Option<f32>,
}

macro_rules! indicator {
    ($name:ident) => {
        impl $name {
            /// `label` says what is in progress. It starts without a value.
            pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
                Self {
                    id: id.into(),
                    label: label.into(),
                    progress: None,
                }
            }

            /// How much is done, from 0 to 1.
            pub fn progress(mut self, progress: f32) -> Self {
                self.progress = Some(progress.clamp(0.0, 1.0));
                self
            }
        }
    };
}

indicator!(LinearProgressIndicator);
indicator!(CircularProgressIndicator);

impl RenderOnce for LinearProgressIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let progress = self.progress;
        let (active, track) = (colors.primary, colors.secondary_container);
        let draw = move |time: f32| {
            canvas(
                |_, _, _| {},
                move |bounds, (), painted, _| {
                    paint_bar(bounds, progress, time, active, track, painted);
                },
            )
            .size_full()
        };

        let node = node(self.id, self.label, progress)
            .w_full()
            .min_w(px(DIAMETER))
            .h(px(THICKNESS))
            .flex_none();
        if progress.is_some() || cx.reduce_motion() {
            return node.child(draw(0.5));
        }
        let cycle = Animation::new(Duration::from_secs_f32(LINEAR_CYCLE / 1000.0)).repeat();
        node.child(
            div()
                .size_full()
                .with_animation("motion", cycle, move |element, time| {
                    element.child(draw(time))
                }),
        )
    }
}

impl RenderOnce for CircularProgressIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let progress = self.progress;
        let (active, track) = (colors.primary, colors.secondary_container);
        let draw = move |time: f32| {
            canvas(
                |_, _, _| {},
                move |bounds, (), painted, _| {
                    let (arc, rest) = arcs(progress, time);
                    if let Some(rest) = rest {
                        paint_arc(bounds, rest, track, painted);
                    }
                    paint_arc(bounds, arc, active, painted);
                },
            )
            .size_full()
        };

        let node = node(self.id, self.label, progress)
            .size(px(DIAMETER))
            .flex_none();
        if progress.is_some() || cx.reduce_motion() {
            return node.child(draw(0.5));
        }
        let cycle = Animation::new(Duration::from_secs_f32(CIRCULAR_CYCLE / 1000.0)).repeat();
        node.child(
            div()
                .size_full()
                .with_animation("motion", cycle, move |element: Div, time| {
                    element.child(draw(time))
                }),
        )
    }
}

fn node(id: ElementId, label: SharedString, progress: Option<f32>) -> Stateful<Div> {
    let selector = id.clone();
    div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .role(Role::ProgressIndicator)
        .aria_label(label)
        .when_some(progress, |node, progress| {
            node.aria_numeric_value(f64::from((progress * 100.0).round()))
                .aria_min_numeric_value(0.0)
                .aria_max_numeric_value(100.0)
        })
}

/// A stretch of the bar, from and to, in fractions of its width.
type Span = (f32, f32);

/// What is drawn of a bar at `time` (a fraction of a cycle): the indicator, then the
/// track. `gap` is a fraction of the width.
fn spans(progress: Option<f32>, time: f32, gap: f32) -> (Vec<Span>, Vec<Span>) {
    let (mut active, mut track) = (Vec::new(), Vec::new());
    if let Some(done) = progress {
        active.push((0.0, done));
        track.push((done + done.min(gap), 1.0));
    } else {
        let ms = time * LINEAR_CYCLE;
        let ends = LINES.map(|line| {
            line.map(|(delay, duration)| {
                bezier(ACCELERATE, ((ms - delay) / duration).clamp(0.0, 1.0))
            })
        });
        let [[head, tail], [next_head, next_tail]] = ends;
        let after = |end: f32| if end > 0.0 { end + gap } else { 0.0 };
        let before = |end: f32| if end < 1.0 { end - gap } else { 1.0 };
        track.push((after(head), 1.0));
        active.push((tail, head));
        if tail > gap {
            track.push((after(next_head), before(tail)));
        }
        active.push((next_tail, next_head));
        if next_tail > gap {
            track.push((0.0, before(next_tail)));
        }
    }
    active.retain(|(from, to)| to > from);
    track.retain(|(from, to)| to > from);
    (active, track)
}

/// The indicator and the track of a circle, as a start and a sweep in degrees clockwise
/// from the top.
fn arcs(progress: Option<f32>, time: f32) -> (Span, Option<Span>) {
    // Round ends reach half a stroke further on each side.
    let gap = (GAP + THICKNESS) / (std::f32::consts::PI * DIAMETER) * 360.0;
    let (start, sweep) = match progress {
        Some(done) => (0.0, done * 360.0),
        None => {
            let ms = time * CIRCULAR_CYCLE;
            let half = CIRCULAR_CYCLE / 2.0;
            let turns = if ms < half {
                ARC.0 + (ARC.1 - ARC.0) * (ms / half)
            } else {
                ARC.1 - (ARC.1 - ARC.0) * bezier(STANDARD, (ms - half) / half)
            };
            let steps = (ms / STEP.0).floor();
            let step = bezier(DECELERATE, ((ms - steps * STEP.0) / STEP.1).clamp(0.0, 1.0));
            (ROTATION * time + 90.0 * (steps + step), turns * 360.0)
        }
    };
    let room = sweep.min(gap);
    let rest = 360.0 - sweep - 2.0 * room;
    let track = (rest > 0.0).then_some((start + sweep + room, rest));
    ((start, sweep), track)
}

/// The value at `x` of the cubic bezier easing with these two control points.
fn bezier([x1, y1, x2, y2]: [f32; 4], x: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    if x <= 0.0 || x >= 1.0 {
        return x.clamp(0.0, 1.0);
    }
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..20 {
        let middle = f32::midpoint(low, high);
        if at(x1, x2, middle) < x {
            low = middle;
        } else {
            high = middle;
        }
    }
    at(y1, y2, low)
}

fn paint_bar(
    bounds: Bounds<Pixels>,
    progress: Option<f32>,
    time: f32,
    active: Hsla,
    track: Hsla,
    window: &mut Window,
) {
    let width = bounds.size.width;
    if width <= px(0.0) {
        return;
    }
    let (marks, rest) = spans(progress, time, GAP / f32::from(width));
    let mut bar = |from: f32, to: f32, color: Hsla| {
        let stretch = Bounds::new(
            point(bounds.left() + width * from, bounds.top()),
            size(width * (to - from), bounds.size.height),
        );
        window.paint_quad(fill(stretch, color).corner_radii(px(THICKNESS / 2.0)));
    };
    for (from, to) in rest {
        bar(from, to, track);
    }
    for (from, to) in marks {
        bar(from, to, active);
    }
    if progress.is_some() {
        bar(1.0 - STOP / f32::from(width), 1.0, active);
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a few dozen points"
)]
fn paint_arc(bounds: Bounds<Pixels>, (start, sweep): Span, color: Hsla, window: &mut Window) {
    if sweep <= 0.0 {
        return;
    }
    let radius = (bounds.size.width - px(THICKNESS)) / 2.0;
    let center = bounds.center();
    let at = |degrees: f32| {
        let angle = degrees.to_radians();
        point(
            center.x + radius * angle.sin(),
            center.y - radius * angle.cos(),
        )
    };
    let mut path =
        PathBuilder::stroke(px(THICKNESS)).with_style(PathStyle::Stroke(StrokeOptions {
            line_width: THICKNESS,
            line_cap: LineCap::Round,
            ..StrokeOptions::default()
        }));
    let points = (sweep / ARC_STEP).ceil() as u16;
    path.move_to(at(start));
    for i in 1..=points {
        path.line_to(at(start + sweep * f32::from(i) / f32::from(points)));
    }
    // A path too small to tessellate draws nothing.
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests;
