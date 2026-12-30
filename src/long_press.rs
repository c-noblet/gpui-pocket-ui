//! A hold of a finger, or of a mouse held still, on a control.

use std::time::Duration;

use gpui::{
    App, Bounds, ClickEvent, DispatchPhase, Div, ElementId, Entity, Hitbox, HitboxBehavior,
    LongPressEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    Stateful, Task, TouchClickEvent, TouchPhase, Window, canvas, div, prelude::*, px,
};

use crate::pressable::OnClick;

/// How long a mouse is held still, as in the text field.
const HOLD: Duration = Duration::from_millis(500);
/// How far it may move and still be still.
const SLOP: f32 = 8.0;

/// What one control remembers of a mouse that is down.
struct Held {
    start: Option<Point<Pixels>>,
    ran: bool,
    timer: Task<()>,
}

/// The event a hold gives its handler.
fn event(position: Point<Pixels>) -> ClickEvent {
    ClickEvent::Touch(TouchClickEvent {
        position,
        tap_count: 1,
        long_press: true,
    })
}

/// Make a hold on `target` run `on_long_press` instead of `on_click`.
///
/// Returns the click handler to give the control: it ignores the release of a mouse
/// whose hold has run. A finger's claimed long press gives no click at all.
pub(crate) fn click_after(
    id: &ElementId,
    on_click: Option<OnClick>,
    on_long_press: OnClick,
    window: &mut Window,
    cx: &mut App,
) -> (OnClick, impl IntoElement + use<>) {
    let held = window.use_keyed_state((id.clone(), "long-press"), cx, |_, _| Held {
        start: None,
        ran: false,
        timer: Task::ready(()),
    });
    let seen = held.clone();
    let click: OnClick = std::rc::Rc::new(move |click, on, app| {
        let swallowed = matches!(click, ClickEvent::Mouse(_)) && seen.read(app).ran;
        if let Some(inner) = on_click.as_ref().filter(|_| !swallowed) {
            inner(click, on, app);
        }
    });
    (click, listeners(held, on_long_press))
}

/// An element over the control that listens for the hold.
fn listeners(held: Entity<Held>, run: OnClick) -> Stateful<Div> {
    let listening = canvas(
        |bounds: Bounds<Pixels>, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            finger(hitbox.clone(), run.clone(), window);
            mouse(hitbox, held, run, window);
        },
    )
    .size_full();
    div().id("long-press").absolute().inset_0().child(listening)
}

fn finger(hitbox: Hitbox, run: OnClick, window: &mut Window) {
    window.on_mouse_event(move |press: &LongPressEvent, phase, window, cx| {
        let started = press.phase == TouchPhase::Started && phase == DispatchPhase::Bubble;
        if !started || window.default_prevented() || !hitbox.is_hovered(window) {
            return;
        }
        // Claimed: the finger that lifts clicks nothing.
        window.prevent_default();
        cx.stop_propagation();
        run(&event(press.start_position), window, cx);
    });
}

#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn mouse(hitbox: Hitbox, held: Entity<Held>, run: OnClick, window: &mut Window) {
    let down = held.clone();
    window.on_mouse_event(move |press: &MouseDownEvent, phase, window, cx| {
        let left = press.button == MouseButton::Left;
        if phase == DispatchPhase::Bubble && left && hitbox.is_hovered(window) {
            wait(&down, press.position, run.clone(), window, cx);
        }
    });
    let moved = held.clone();
    window.on_mouse_event(move |drag: &MouseMoveEvent, _, _, cx| {
        let far = moved
            .read(cx)
            .start
            .is_some_and(|start| f64::from(px(SLOP)) < (drag.position - start).magnitude());
        if far {
            moved.update(cx, |state, _| state.start = None);
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
        held.update(cx, |state, _| state.start = None);
    });
}

/// Start the hold of a mouse that went down at `position`.
fn wait(held: &Entity<Held>, position: Point<Pixels>, run: OnClick, window: &Window, cx: &mut App) {
    held.update(cx, |state, cx| {
        state.start = Some(position);
        state.ran = false;
        state.timer = cx.spawn_in(window, async move |timed, app| {
            app.background_executor().timer(HOLD).await;
            // The control may be gone with its page.
            timed
                .update_in(app, |still, on, app| {
                    if still.start.take().is_some() {
                        still.ran = true;
                        run(&event(position), on, app);
                    }
                })
                .ok();
        });
    });
}
