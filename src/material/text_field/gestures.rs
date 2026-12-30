//! Touches and the mouse: taps, long presses and handle drags.
// Geometry in floats, which cannot overflow.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use std::time::Duration;

use gpui::{
    Bounds, Context, Entity, Hitbox, LongPressEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Task, TouchDragEvent, TouchPhase, Window, point, px, size,
};

use super::TextField;
use super::overlay::{KNOB, inside};
use crate::pressable::TARGET;

/// Android's long press delay, for a mouse held still.
const HOLD: Duration = Duration::from_millis(500);
/// How far a held pointer may wander and still be held still.
const SLOP: f32 = 8.0;
/// How far above and below the text a handle's end still counts as in view.
const SHOWN_MARGIN: f32 = 8.0;

/// One handle: its touch target, and the knob drawn in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Handle {
    pub(super) bounds: Bounds<Pixels>,
    pub(super) knob: Bounds<Pixels>,
}

/// A handle being dragged.
#[derive(Clone, Copy)]
pub(super) struct Drag {
    /// The end of the selection that stays put.
    pub(super) fixed: usize,
    /// The dragged handle is the start one: it stays before `fixed`.
    start: bool,
    /// From the finger to the middle of the dragged end's line.
    pub(super) grab: Point<Pixels>,
}

impl TextField {
    /// A long press: the word under the finger, or the caret on blank space, then the bar. A
    /// secret has no words to show, so it is taken whole.
    pub(super) fn take_word(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus(window, cx);
        self.editor.unmark();
        let offset = self.offset_at(position);
        let word = if self.is_secret() {
            0..self.editor.text().len()
        } else {
            self.editor.word_at(offset)
        };
        if word.is_empty() {
            self.editor.place(offset);
        } else {
            self.editor.select(word.start, word.end);
        }
        self.word = Some(word);
        self.handles = true;
        self.moved(window, cx);
    }

    /// The finger moved after a long press: the selection grows from the first word.
    pub(super) fn grow_to(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(word) = self.word.clone() else {
            return;
        };
        let offset = self.offset_at(position);
        if offset < word.start {
            self.editor.select(word.end, offset);
        } else {
            self.editor.select(word.start, offset.max(word.end));
        }
        self.moved(window, cx);
    }

    pub(super) fn release_word(&mut self, cx: &mut Context<Self>) {
        if self.word.take().is_some() {
            self.bar = true;
            cx.notify();
        }
    }

    /// The handle of each end of the selection that is in view: the start one left of its caret,
    /// the end one right of it, both inside `visible`.
    pub(super) fn place_handles(&self, visible: Bounds<Pixels>) -> [Option<Handle>; 2] {
        let selection = self.editor.selection();
        if !self.handles || selection.is_empty() {
            return [None; 2];
        }
        let line = self.frame.shaped.line_height;
        // An end scrolled out of the field, or cut by the screen around it, has no handle.
        let shown = self
            .frame
            .bounds
            .dilate(px(SHOWN_MARGIN))
            .intersect(&self.frame.clip);
        [(selection.start, true), (selection.end, false)].map(|(offset, start)| {
            let at = self.window_position(offset);
            let middle = point(at.x, at.y + px(f32::from(line) / 2.0));
            shown.contains(&middle).then(|| {
                let side = size(px(TARGET), px(TARGET));
                let beside = |width: f32| if start { at.x - px(width) } else { at.x };
                let corner = point(beside(TARGET), at.y + line);
                let bounds = Bounds::new(inside(corner, side, visible), side);
                let knob = size(px(KNOB), px(KNOB));
                let near = point(beside(KNOB), bounds.top());
                Handle {
                    bounds,
                    knob: Bounds::new(inside(near, knob, bounds), knob),
                }
            })
        })
    }

    /// The handle under `position`: where two targets overlap, the one whose knob is nearer.
    fn handle_at(&self, position: Point<Pixels>) -> Option<usize> {
        self.handles_shown
            .iter()
            .enumerate()
            .filter_map(|(end, handle)| handle.map(|handle| (end, handle)))
            .filter(|(_, handle)| handle.bounds.contains(&position))
            .min_by(|(_, a), (_, b)| {
                let distance = |handle: &Handle| (handle.knob.center() - position).magnitude();
                distance(a).total_cmp(&distance(b))
            })
            .map(|(end, _)| end)
    }

    /// Starts dragging if `position` is on a handle.
    pub(super) fn grab_handle(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        let Some(end) = self.handle_at(position) else {
            return false;
        };
        let selection = self.editor.selection();
        let (dragged, fixed) = if end == 0 {
            (selection.start, selection.end)
        } else {
            (selection.end, selection.start)
        };
        let half_line = point(px(0.0), px(f32::from(self.frame.shaped.line_height) / 2.0));
        self.drag = Some(Drag {
            fixed,
            start: end == 0,
            grab: self.window_position(dragged) + half_line - position,
        });
        self.bar = false;
        cx.notify();
        true
    }

    pub(super) fn drag_to(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag else {
            return;
        };
        let offset = self
            .editor
            .grapheme_floor(self.offset_at(position + drag.grab));
        // As in Android's own fields, a handle stops one grapheme short of the other.
        let offset = if drag.start {
            offset.min(self.editor.before(drag.fixed))
        } else {
            offset.max(self.editor.after(drag.fixed))
        };
        self.editor.select(drag.fixed, offset);
        self.moved(window, cx);
    }

    pub(super) fn drop_handle(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            self.bar = true;
            cx.notify();
        }
    }

    // Pointer. A touch gives a press and a release at once (a tap), or a long press, or a drag.

    pub(super) fn press(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let position = event.position;
        self.focus(window, cx);
        // Pressed beside the text, no element of the field claims the focus: without this, a
        // page or an overlay that tracks one takes it back.
        window.prevent_default();
        self.editor.unmark();
        self.close_overlay();
        if event.click_count == 2 {
            self.take_word(position, window, cx);
            self.release_word(cx);
            return;
        }
        self.editor.place(self.offset_at(position));
        self.pressed = Some(position);
        self.hold = cx.spawn_in(window, async move |field, app| {
            app.background_executor().timer(HOLD).await;
            // A gone field has nothing to select.
            let _ = field.update_in(app, |held, held_window, held_cx| {
                if held.pressed.take().is_some() {
                    held.take_word(position, held_window, held_cx);
                }
            });
        });
        self.moved(window, cx);
    }

    pub(super) fn pointer_moved(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        if self.word.is_some() {
            self.grow_to(event.position, window, cx);
        } else if self
            .pressed
            .is_some_and(|start| f64::from(px(SLOP)) < (event.position - start).magnitude())
        {
            // Dragging the mouse selects from where it was pressed.
            self.hold = Task::ready(());
            self.editor.move_to(self.offset_at(event.position), true);
            self.handles = true;
            self.moved(window, cx);
        }
    }

    pub(super) fn release(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.hold = Task::ready(());
        if self.pressed.take().is_some() && !self.editor.selection().is_empty() {
            self.bar = true;
            cx.notify();
        }
        self.release_word(cx);
    }
}

/// Long presses and handle drags, which reach beyond the field's own elements.
pub(super) fn listen(target: &Entity<TextField>, hitbox: Hitbox, window: &mut Window) {
    let pressed = target.clone();
    window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
        if !phase.bubble() {
            return;
        }
        pressed.update(cx, |field, cx| match event.phase {
            TouchPhase::Started if !window.default_prevented() && hitbox.is_hovered(window) => {
                window.prevent_default();
                cx.stop_propagation();
                field.take_word(event.start_position, window, cx);
            }
            TouchPhase::Moved => field.grow_to(event.position, window, cx),
            TouchPhase::Ended | TouchPhase::Cancelled => field.release_word(cx),
            TouchPhase::Started => {}
        });
    });
    let dragged = target.clone();
    window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
        if !phase.bubble() {
            return;
        }
        dragged.update(cx, |field, cx| match event.phase {
            TouchPhase::Started => {
                if field.grab_handle(event.start_position, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            }
            TouchPhase::Moved => field.drag_to(event.position, window, cx),
            TouchPhase::Ended | TouchPhase::Cancelled => field.drop_handle(cx),
        });
    });
    let clicked = target.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase.bubble() && event.button == MouseButton::Left {
            clicked.update(cx, |field, cx| {
                if field.grab_handle(event.position, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            });
        }
    });
    let hovered = target.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase.bubble() {
            hovered.update(cx, |field, cx| field.drag_to(event.position, window, cx));
        }
    });
    let released = target.clone();
    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
        if phase.bubble() {
            released.update(cx, |field, cx| field.drop_handle(cx));
        }
    });
}
