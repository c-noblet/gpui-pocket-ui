//! A list whose items can be put in another order.
//!
//! ```rust,ignore
//! ReorderList::new("shopping", "Shopping", "Move up", "Move down")
//!     .item(ReorderItem::new("milk", "Reorder Milk", ListTile::new("tile-milk", "Milk")))
//!     .on_move(cx.listener(|this, &(from, to), _, cx| this.move_item(from, to, cx)));
//! ```
//!
//! The app keeps the order: `on_move` is given where an item was and where it goes, and the
//! item is to be taken out of the first place and put back at the second.
//!
//! A finger that starts on the handle at the end of a row drags that row; one that starts
//! anywhere else scrolls the page. The list does not scroll the page while a row is dragged.
//!
//! **Background.** A row is painted `surface`. gpui clips to rectangles, so that paint
//! covers the rounded corners of a card that holds the list. [`ReorderList::fill`] names
//! the colour of what the list is on: the rows are then painted only during a drag. The
//! held row is `surface container high` either way.
//!
//! **Keyboard and screen reader.** Pressing the handle shows "Move up" and "Move down"
//! buttons under the row, and hides them. The up and down arrows on a focused handle move
//! the row too.
//!
//! [`ReorderList::hide_move_buttons`] is for an app whose rows hold their own up and down
//! buttons. Pressing the handle then does nothing, so screen readers are not told of it;
//! dragging it and the arrow keys on it still work. On Android, an item made with
//! [`ReorderItem::tile`] also offers TalkBack "Move up" and "Move down" as custom actions of
//! the tile; for any other item, a screen reader has only the app's own buttons.
//!
//! The dragged row is lifted as `ItemDraggedContainerElevation` (level 4) of [`ListTokens`]
//! of androidx.compose.material3 (Apache-2.0) says.
//!
//! [`ListTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ListTokens.kt

#![expect(clippy::arithmetic_side_effects, reason = "lengths and indices")]

use std::cell::RefCell;
use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Div, ElementId, Entity, HitboxBehavior, Hsla,
    KeyDownEvent, Pixels, SharedString, Stateful, TouchDragEvent, TouchPhase, Window, canvas,
    deferred, div, prelude::*, px,
};

use super::button::{Button, Variant};
use super::list_tile::{ListTile, RowContent};
use crate::a11y::{Flag, Named, flag};
use crate::icon::{self, Icon};
use crate::pressable::OnClick;
use crate::theme::{Colors, Theme};

/// Room between two buttons and beside them.
const GAP: f32 = 8.0;
/// Padding beside the move buttons.
const PADDING: f32 = 16.0;
/// A finger that moved less than this tapped the handle.
const SLOP: f32 = 8.0;

/// One item of a [`ReorderList`].
pub struct ReorderItem {
    id: SharedString,
    handle_label: SharedString,
    content: RowContent,
}

impl ReorderItem {
    /// `id` stays with the item wherever it goes. `handle_label` names its handle, such as
    /// "Reorder Milk".
    pub fn new(
        id: impl Into<SharedString>,
        handle_label: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            handle_label: handle_label.into(),
            content: RowContent::Other(content.into_any_element()),
        }
    }

    /// An item that shows `tile`, whose node takes the moves when the list has no move
    /// buttons (see the [module](self)).
    pub fn tile(
        id: impl Into<SharedString>,
        handle_label: impl Into<SharedString>,
        tile: ListTile,
    ) -> Self {
        Self {
            id: id.into(),
            handle_label: handle_label.into(),
            content: RowContent::Tile(Box::new(tile)),
        }
    }
}

type OnMove = Rc<dyn Fn(&(usize, usize), &mut Window, &mut App)>;

/// A list the user can reorder.
#[derive(IntoElement)]
pub struct ReorderList {
    id: ElementId,
    label: SharedString,
    up: SharedString,
    down: SharedString,
    items: Vec<ReorderItem>,
    on_move: Option<OnMove>,
    fill: Option<fn(&Colors) -> Hsla>,
    buttons: bool,
}

impl ReorderList {
    /// `label` names the list to screen readers; `up` and `down` are on the move buttons.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        up: impl Into<SharedString>,
        down: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            up: up.into(),
            down: down.into(),
            items: Vec::new(),
            on_move: None,
            fill: None,
            buttons: true,
        }
    }

    /// Add the next item.
    pub fn item(mut self, item: ReorderItem) -> Self {
        self.items.push(item);
        self
    }

    /// The colour of what the list is on, such as
    /// `|colors| colors.surface_container_lowest` in a card filled with it. The rows are
    /// transparent at rest and take it during a drag.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// No move buttons under a row, and a handle that screen readers do not find: the
    /// rows are to hold up and down buttons of the app's own.
    pub fn hide_move_buttons(mut self) -> Self {
        self.buttons = false;
        self
    }

    /// Runs with the old and new index of the item that was moved.
    pub fn on_move(
        mut self,
        on_move: impl Fn(&(usize, usize), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_move = Some(Rc::new(on_move));
        self
    }
}

/// The row that a finger holds.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drag {
    from: usize,
    by: Pixels,
}

/// What the rows of one list share.
#[derive(Clone)]
struct Shared {
    count: usize,
    drag: Entity<Option<Drag>>,
    /// The item whose move buttons are shown.
    open: Entity<Option<SharedString>>,
    /// Where each row is laid out, by index.
    places: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    on_move: Option<OnMove>,
    fill: Option<fn(&Colors) -> Hsla>,
    /// Whether pressing a handle shows the move buttons.
    buttons: bool,
}

impl Shared {
    fn move_by(&self, from: usize, to: Option<usize>, window: &mut Window, cx: &mut App) {
        let to = to.filter(|to| *to < self.count && *to != from);
        if let (Some(to), Some(on_move)) = (to, self.on_move.as_ref()) {
            on_move(&(from, to), window, cx);
        }
    }

    fn toggle(&self, item: &SharedString, cx: &mut App) {
        if !self.buttons {
            return;
        }
        self.open.update(cx, |open, context| {
            *open = (open.as_ref() != Some(item)).then(|| item.clone());
            context.notify();
        });
    }
}

/// The index the row `from`, moved by `by`, would go to.
fn target(places: &[Bounds<Pixels>], from: usize, by: Pixels) -> usize {
    let Some(held) = places.get(from) else {
        return from;
    };
    let middle = held.center().y + by;
    places
        .iter()
        .enumerate()
        .filter(|(index, place)| *index != from && place.center().y < middle)
        .count()
}

/// How far the row at `index` steps aside for the held one.
fn aside(index: usize, from: usize, to: usize, height: Pixels) -> Pixels {
    if from < index && index <= to {
        -height
    } else if to <= index && index < from {
        height
    } else {
        px(0.0)
    }
}

/// Claims a finger that goes down on the handle, so that the page does not scroll under it.
fn grip(shared: Shared, index: usize, item: SharedString) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let held = shared.drag.read(cx).is_some_and(|drag| drag.from == index);
                let by = event.position.y - event.start_position.y;
                let set = |next: Option<Drag>, app: &mut App| {
                    shared.drag.update(app, |state, context| {
                        *state = next;
                        context.notify();
                    });
                };
                match event.phase {
                    TouchPhase::Started if hitbox.is_hovered(window) => {
                        window.prevent_default();
                        set(
                            Some(Drag {
                                from: index,
                                by: px(0.0),
                            }),
                            cx,
                        );
                    }
                    TouchPhase::Started => {}
                    TouchPhase::Moved if held => set(Some(Drag { from: index, by }), cx),
                    TouchPhase::Ended if held => {
                        set(None, cx);
                        // A claimed finger is no tap for gpui any more.
                        if by.abs() < px(SLOP) {
                            shared.toggle(&item, cx);
                        } else {
                            let to = target(&shared.places.borrow(), index, by);
                            shared.move_by(index, Some(to), window, cx);
                        }
                    }
                    TouchPhase::Cancelled if held => set(None, cx),
                    TouchPhase::Moved | TouchPhase::Ended | TouchPhase::Cancelled => {}
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

fn handle(shared: &Shared, index: usize, id: &SharedString, label: SharedString) -> Stateful<Div> {
    let (pressed, keys, item) = (shared.clone(), shared.clone(), id.clone());
    let button = Button::icon(
        SharedString::from(format!("{id}-handle")),
        Icon::new(icon::DRAG_HANDLE, label),
    )
    .on_click(move |_, _, app| pressed.toggle(&item, app));
    let grabbed = div()
        .id(SharedString::from(format!("{id}-grip")))
        .relative()
        .flex_none()
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let to = match event.keystroke.key.as_str() {
                "up" => index.checked_sub(1),
                "down" => Some(index + 1),
                _ => return,
            };
            cx.stop_propagation();
            keys.move_by(index, to, window, cx);
        })
        .child(button)
        .child(grip(shared.clone(), index, id.clone()));
    if shared.buttons {
        grabbed
    } else {
        flag(grabbed.role(Role::Group), Flag::Hidden)
    }
}

/// The two buttons that move a row without a gesture.
fn moves(shared: &Shared, index: usize, id: &SharedString, labels: &[SharedString; 2]) -> Div {
    let button = |suffix: &str, label: &SharedString, to: Option<usize>| {
        let shared = shared.clone();
        let to = to.filter(|to| *to < shared.count);
        Button::new(SharedString::from(format!("{id}-{suffix}")), label.clone())
            .variant(Variant::Tonal)
            .disabled(to.is_none())
            .on_click(move |_, window, cx| shared.move_by(index, to, window, cx))
    };
    div()
        .flex()
        .flex_wrap()
        .justify_end()
        .gap(px(GAP))
        .px(px(PADDING))
        .child(button("up", &labels[0], index.checked_sub(1)))
        .child(button("down", &labels[1], Some(index + 1)))
}

/// The moves the row at `index` can make, for the node of its tile.
fn named(shared: &Shared, index: usize, labels: &[SharedString; 2]) -> Vec<Named> {
    let ends = [index.checked_sub(1), Some(index + 1)];
    let moves = labels.iter().zip(ends);
    moves
        .filter(|(_, to)| to.is_some_and(|to| to < shared.count))
        .map(|(label, to)| {
            let shared = shared.clone();
            let run: OnClick = Rc::new(move |_, window, cx| shared.move_by(index, to, window, cx));
            (label.clone(), run)
        })
        .collect()
}

/// What the row shows, with the moves on its tile when the list has no buttons for them.
fn content(
    shared: &Shared,
    index: usize,
    content: RowContent,
    labels: &[SharedString; 2],
) -> AnyElement {
    let on_tile = !shared.buttons && content.takes_actions();
    let actions = if on_tile {
        named(shared, index, labels)
    } else {
        Vec::new()
    };
    content.draw(actions)
}

/// Records where a row is laid out.
fn place(shared: &Shared, index: usize) -> impl IntoElement {
    let places = shared.places.clone();
    canvas(
        move |bounds, _, _| {
            if let Some(place) = places.borrow_mut().get_mut(index) {
                *place = bounds;
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

fn row(
    shared: &Shared,
    index: usize,
    item: ReorderItem,
    labels: &[SharedString; 2],
    colors: &Colors,
    cx: &App,
) -> Stateful<Div> {
    let drag = *shared.drag.read(cx);
    let held = drag.filter(|drag| drag.from == index);
    let offset = drag.map_or(px(0.0), |moving| {
        let places = shared.places.borrow();
        let to = target(&places, moving.from, moving.by);
        let height = places.get(moving.from).map_or(px(0.0), |p| p.size.height);
        aside(index, moving.from, to, height)
    });
    let shown = shared.buttons && shared.open.read(cx).as_ref() == Some(&item.id);
    let selector = item.id.clone();
    let front = div()
        .debug_selector(move || format!("{selector}-front"))
        .relative()
        .top(held.map_or(offset, |moving| moving.by))
        .flex()
        .items_center()
        .w_full()
        .when(shared.fill.is_none() || drag.is_some(), |front| {
            front.bg(shared.fill.map_or(colors.surface, |fill| fill(colors)))
        })
        .when(held.is_some(), |front| {
            front.bg(colors.surface_container_high).shadow_lg()
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(content(shared, index, item.content, labels)),
        )
        .child(handle(shared, index, &item.id, item.handle_label));
    // Drawn over the rows it passes.
    let front = if held.is_some() {
        deferred(front).into_any_element()
    } else {
        front.into_any_element()
    };
    let id = item.id.clone();

    div()
        .id(item.id.clone())
        .debug_selector(move || id.to_string())
        .role(Role::ListItem)
        .aria_position_in_set(index + 1)
        .aria_size_of_set(shared.count)
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .child(
            div()
                .relative()
                .w_full()
                .child(place(shared, index))
                .child(front),
        )
        .when(shown, |element| {
            element.child(moves(shared, index, &item.id, labels))
        })
}

impl RenderOnce for ReorderList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let count = self.items.len();
        let places = window.use_keyed_state((self.id.clone(), "places"), cx, |_, _| {
            Rc::new(RefCell::new(Vec::new()))
        });
        let places = places.read(cx).clone();
        places.borrow_mut().resize(count, Bounds::default());
        let shared = Shared {
            count,
            drag: window.use_keyed_state((self.id.clone(), "drag"), cx, |_, _| None),
            open: window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| None),
            places,
            on_move: self.on_move,
            fill: self.fill,
            buttons: self.buttons,
        };
        let labels = [self.up, self.down];
        let rows: Vec<_> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| row(&shared, index, item, &labels, &colors, cx))
            .collect();

        let selector = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::List)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .children(rows)
    }
}

#[cfg(test)]
mod tests;
