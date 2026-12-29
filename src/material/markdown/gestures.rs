//! Long presses, double clicks and handle drags.
// Geometry in floats, which cannot overflow.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use gpui::{
    Bounds, Context, Entity, Hitbox, HitboxBehavior, LongPressEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, TouchDragEvent, TouchPhase, Window, point, px,
    size,
};

use super::Markdown;
use super::select::{Pos, Selection};
use crate::material::text_field::model::word_at;
use crate::material::text_field::overlay::{KNOB, inside};
use crate::pressable::TARGET;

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
    fixed: Pos,
    /// From the finger to the middle of the dragged end's line.
    grab: Point<Pixels>,
}

impl Markdown {
    /// The place in the text nearest to a window position, among the runs on screen.
    fn pos_at(&self, position: Point<Pixels>) -> Option<Pos> {
        let distance = |bounds: Bounds<Pixels>| {
            let dx = f32::from(
                (bounds.left() - position.x)
                    .max(position.x - bounds.right())
                    .max(px(0.0)),
            );
            let dy = f32::from(
                (bounds.top() - position.y)
                    .max(position.y - bounds.bottom())
                    .max(px(0.0)),
            );
            // The line under the finger wins over a nearer one above or below.
            dy * 1000.0 + dx
        };
        let (&(block, leaf), drawn) = self.drawn.iter().min_by(|(_, a), (_, b)| {
            distance(a.layout.bounds()).total_cmp(&distance(b.layout.bounds()))
        })?;
        let bounds = drawn.layout.bounds();
        let at = point(
            position.x.max(bounds.left()).min(bounds.right()),
            position.y.max(bounds.top()).min(bounds.bottom() - px(1.0)),
        );
        let offset = drawn
            .layout
            .index_for_position(at)
            .unwrap_or_else(|nearest| nearest);
        Some(Pos {
            block,
            leaf,
            offset,
        })
    }

    fn leaf_text(&self, pos: Pos) -> Option<&str> {
        let mut leaves = Vec::new();
        self.document
            .blocks
            .get(pos.block)?
            .node
            .leaves(&mut leaves);
        leaves
            .into_iter()
            .find(|leaf| leaf.id == pos.leaf)
            .map(|leaf| leaf.text.as_str())
    }

    /// Selects the word under `position`, if there is one.
    pub(super) fn take_word(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pos) = self.pos_at(position) else {
            return false;
        };
        let Some(text) = self.leaf_text(pos) else {
            return false;
        };
        let mut offset = pos.offset.min(text.len());
        while !text.is_char_boundary(offset) {
            offset = offset.saturating_sub(1);
        }
        let word = word_at(text, offset);
        if word.is_empty() {
            return false;
        }
        let (anchor, head) = (
            Pos {
                offset: word.start,
                ..pos
            },
            Pos {
                offset: word.end,
                ..pos
            },
        );
        window.focus(&self.focus, cx);
        self.selection = Some(Selection { anchor, head });
        self.word = Some((anchor, head));
        self.bar = false;
        cx.notify();
        true
    }

    /// The finger moved after a long press: the selection grows from the first word.
    fn grow_to(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let (Some((start, end)), Some(pos)) = (self.word, self.pos_at(position)) else {
            return;
        };
        self.selection = Some(if pos < start {
            Selection {
                anchor: end,
                head: pos,
            }
        } else {
            Selection {
                anchor: start,
                head: pos.max(end),
            }
        });
        cx.notify();
    }

    fn release_word(&mut self, cx: &mut Context<Self>) {
        if self.word.take().is_some() {
            self.bar = true;
            cx.notify();
        }
    }

    /// Where an end of the selection is on screen: the top of its caret and the line height.
    pub(super) fn caret(&self, pos: Pos) -> Option<(Point<Pixels>, Pixels)> {
        let drawn = self.drawn.get(&(pos.block, pos.leaf))?;
        let at = drawn.layout.position_for_index(pos.offset)?;
        let line = drawn.layout.line_height();
        let middle = point(at.x, at.y + line / 2.0);
        drawn
            .clip
            .dilate(px(1.0))
            .contains(&middle)
            .then_some((at, line))
    }

    /// The start handle left of its caret, the end one right of it, both inside `visible`.
    pub(super) fn place_handles(&self, visible: Bounds<Pixels>) -> [Option<Handle>; 2] {
        let Some(selection) = self.selection.filter(|s| !s.is_empty()) else {
            return [None; 2];
        };
        [(selection.start(), true), (selection.end(), false)].map(|(pos, start)| {
            let (at, line) = self.caret(pos)?;
            let side = size(px(TARGET), px(TARGET));
            let beside = |width: f32| if start { at.x - px(width) } else { at.x };
            let corner = point(beside(TARGET), at.y + line);
            let bounds = Bounds::new(inside(corner, side, visible), side);
            let knob = size(px(KNOB), px(KNOB));
            let near = point(beside(KNOB), bounds.top());
            Some(Handle {
                bounds,
                knob: Bounds::new(inside(near, knob, bounds), knob),
            })
        })
    }

    /// Starts a drag when `position` is on a handle: where two overlap, the nearer knob.
    fn grab_handle(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        let nearest = self
            .handles_shown
            .iter()
            .enumerate()
            .filter_map(|(end, handle)| handle.map(|h| (end, h)))
            .filter(|(_, handle)| handle.bounds.contains(&position))
            .min_by(|(_, a), (_, b)| {
                let to = |h: &Handle| (h.knob.center() - position).magnitude();
                to(a).total_cmp(&to(b))
            });
        let (Some((end, _)), Some(selection)) = (nearest, self.selection) else {
            return false;
        };
        let (fixed, dragged) = if end == 0 {
            (selection.end(), selection.start())
        } else {
            (selection.start(), selection.end())
        };
        let Some((at, line)) = self.caret(dragged) else {
            return false;
        };
        self.drag = Some(Drag {
            fixed,
            grab: point(at.x, at.y + line / 2.0) - position,
        });
        self.bar = false;
        cx.notify();
        true
    }

    fn drag_to(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = self.drag else {
            return;
        };
        let Some(pos) = self.pos_at(position + drag.grab) else {
            return;
        };
        if pos != drag.fixed {
            self.selection = Some(Selection {
                anchor: drag.fixed,
                head: pos,
            });
            cx.notify();
        }
    }

    fn drop_handle(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            self.bar = true;
            cx.notify();
        }
    }
}

pub(super) fn hitbox(bounds: Bounds<Pixels>, window: &mut Window) -> Hitbox {
    window.insert_hitbox(bounds, HitboxBehavior::Normal)
}

/// Touch drags of a handle.
fn listen_drags(target: &Entity<Markdown>, window: &mut Window) {
    let dragged = target.clone();
    window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
        if !phase.bubble() {
            return;
        }
        dragged.update(cx, |markdown, cx| match event.phase {
            TouchPhase::Started => {
                if markdown.grab_handle(event.start_position, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            }
            TouchPhase::Moved => markdown.drag_to(event.position, cx),
            TouchPhase::Ended | TouchPhase::Cancelled => markdown.drop_handle(cx),
        });
    });
}

/// Long presses and handle drags, which reach beyond the text's own elements.
pub(super) fn listen(target: &Entity<Markdown>, hitbox: Hitbox, window: &mut Window) {
    let pressed = target.clone();
    let area = hitbox.clone();
    window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
        if !phase.bubble() {
            return;
        }
        pressed.update(cx, |markdown, cx| match event.phase {
            TouchPhase::Started
                if !window.default_prevented()
                    && area.is_hovered(window)
                    && markdown.take_word(event.start_position, window, cx) =>
            {
                window.prevent_default();
                cx.stop_propagation();
            }
            TouchPhase::Moved => markdown.grow_to(event.position, cx),
            TouchPhase::Ended | TouchPhase::Cancelled => markdown.release_word(cx),
            TouchPhase::Started => {}
        });
    });
    listen_drags(target, window);
    let clicked = target.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if !phase.bubble() || event.button != MouseButton::Left {
            return;
        }
        clicked.update(cx, |markdown, cx| {
            if markdown.grab_handle(event.position, cx) {
                window.prevent_default();
                cx.stop_propagation();
            } else if event.click_count == 2 && hitbox.is_hovered(window) {
                if markdown.take_word(event.position, window, cx) {
                    markdown.release_word(cx);
                }
            } else if markdown.selection.is_some() {
                // A tap elsewhere, here or on the page, drops the selection.
                markdown.unselect();
                cx.notify();
            }
        });
    });
    let hovered = target.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase.bubble() {
            hovered.update(cx, |markdown, cx| markdown.drag_to(event.position, cx));
        }
    });
    let released = target.clone();
    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
        if phase.bubble() {
            released.update(cx, |markdown, cx| markdown.drop_handle(cx));
        }
    });
}
