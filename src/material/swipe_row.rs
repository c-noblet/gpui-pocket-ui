//! A row with actions behind it, reached by swiping it sideways.
//!
//! ```rust,ignore
//! SwipeRow::new("mail-1", "Actions for Lunch", ListTile::new("tile-1", "Lunch"))
//!     .start_action(SwipeAction::new("archive-1", "Archive", icon::CHECK, archive))
//!     .end_action(SwipeAction::new("delete-1", "Delete", icon::CLOSE, delete).destructive());
//! ```
//!
//! A swipe to the right shows the start action, one to the left the end action; lifting
//! the finger past 56 dp runs it, and the row goes back. What the action does to the list
//! is the app's. A finger that moves up or down scrolls the page, as anywhere else.
//!
//! **Background.** A row is painted `surface`. gpui clips to rectangles, so that paint
//! covers the rounded corners of a card that holds the row. [`SwipeRow::fill`] names the
//! colour of what the row is on: the row is then painted only while it is swiped.
//!
//! **Keyboard and screen reader.** The button at the end of the row shows the same actions
//! under it, and hides them.
//!
//! [`SwipeRow::hide_actions_button`] takes that button away and gives its room to the
//! content. On Android, the actions of a row made with [`SwipeRow::tile`] are then custom
//! actions of the tile's node, in TalkBack's actions menu, under their own labels. On iOS,
//! for a disabled tile, and for a row made with [`SwipeRow::new`], a screen reader finds
//! each action as a button named after the row and the action, such as "Actions for Lunch,
//! Delete". **A keyboard, and a finger that does
//! not swipe, have no way to the actions any more: the app has to offer them elsewhere.**
//!
//! The threshold is `SwipeToDismissBoxDefaults.positionalThreshold` of
//! [`SwipeToDismissBox.kt`] of androidx.compose.material3 (Apache-2.0).
//!
//! [`SwipeToDismissBox.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/SwipeToDismissBox.kt

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Entity, Hsla, Pixels, SharedString, Stateful,
    Window, div, prelude::*, px, rems,
};

use super::button::{Button, Variant};
use super::list_tile::{ListTile, RowContent};
use super::pan::{self, Track};
use crate::a11y::{Named, SPOKEN, spoken_action};
use crate::icon::{self, Icon, glyph};
use crate::pressable::OnClick;
use crate::theme::{Colors, Theme};

/// How far a row is swiped to run an action.
const THRESHOLD: f32 = 56.0;
/// Padding of what is shown behind the row.
const PADDING: f32 = 16.0;
/// Room between two things.
const GAP: f32 = 8.0;
/// Text size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.875, 1.25);

/// One action of a [`SwipeRow`].
pub struct SwipeAction {
    id: ElementId,
    label: SharedString,
    icon: SharedString,
    destructive: bool,
    run: OnClick,
}

impl SwipeAction {
    /// `run` is what the swipe and the button do.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl Into<SharedString>,
        run: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into(),
            destructive: false,
            run: Rc::new(run),
        }
    }

    /// Drawn in the error colours: what it does cannot be undone.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

/// A row that can be swiped to act on what it shows.
#[derive(IntoElement)]
pub struct SwipeRow {
    id: ElementId,
    actions_label: SharedString,
    content: RowContent,
    start: Option<SwipeAction>,
    end: Option<SwipeAction>,
    fill: Option<fn(&Colors) -> Hsla>,
    button: bool,
}

impl SwipeRow {
    /// `content` is what the row shows. `actions_label` names the button that shows the
    /// actions, such as "Actions for Lunch".
    pub fn new(
        id: impl Into<ElementId>,
        actions_label: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self::holding(
            id.into(),
            actions_label.into(),
            RowContent::Other(content.into_any_element()),
        )
    }

    /// A row that shows `tile`, whose node takes the row's actions when the row has no
    /// button (see the [module](self)).
    pub fn tile(
        id: impl Into<ElementId>,
        actions_label: impl Into<SharedString>,
        tile: ListTile,
    ) -> Self {
        Self::holding(
            id.into(),
            actions_label.into(),
            RowContent::Tile(Box::new(tile)),
        )
    }

    fn holding(id: ElementId, actions_label: SharedString, content: RowContent) -> Self {
        Self {
            id,
            actions_label,
            content,
            start: None,
            end: None,
            fill: None,
            button: true,
        }
    }

    /// The colour of what the row is on, such as
    /// `|colors| colors.surface_container_lowest` in a card filled with it. The row is
    /// transparent at rest and takes it while it is swiped.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// No button at the end of the row, for a row whose actions the app also offers
    /// elsewhere to keyboard and touch users. A screen reader still finds each one.
    pub fn hide_actions_button(mut self) -> Self {
        self.button = false;
        self
    }

    /// Run by a swipe to the right.
    pub fn start_action(mut self, action: SwipeAction) -> Self {
        self.start = Some(action);
        self
    }

    /// Run by a swipe to the left.
    pub fn end_action(mut self, action: SwipeAction) -> Self {
        self.end = Some(action);
        self
    }
}

/// What is uncovered when the row is moved by `offset`.
fn behind(action: &SwipeAction, offset: Pixels, colors: &Colors) -> Div {
    let (fill, content) = if action.destructive {
        (colors.error_container, colors.on_error_container)
    } else {
        (colors.secondary_container, colors.on_secondary_container)
    };
    let shown = div()
        .flex()
        .items_center()
        .gap(px(GAP))
        .text_size(rems(TEXT.0))
        .line_height(rems(TEXT.1))
        .child(glyph(action.icon.clone(), content, None))
        .child(action.label.clone());
    let selector = action.id.clone();
    let behind = div()
        .debug_selector(move || format!("{selector}-behind"))
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .px(px(PADDING))
        .bg(fill)
        .text_color(content)
        .child(shown);
    if offset > px(0.0) {
        behind.justify_start()
    } else {
        behind.justify_end()
    }
}

/// The buttons that do what the swipes do.
fn strip(actions: [Option<SwipeAction>; 2], open: &Entity<bool>) -> Div {
    let buttons = actions.into_iter().flatten().map(|action| {
        let (run, open) = (action.run, open.clone());
        Button::new(action.id, action.label)
            .leading_icon(action.icon)
            .variant(Variant::Tonal)
            .on_click(move |event, window, cx| {
                open.update(cx, |shown, context| {
                    *shown = false;
                    context.notify();
                });
                run(event, window, cx);
            })
    });
    div()
        .flex()
        .flex_wrap()
        .justify_end()
        .gap(px(GAP))
        .px(px(PADDING))
        .children(buttons)
}

/// The distance the row moves: only towards a side that has an action.
fn offset(distance: Pixels, start: bool, end: bool) -> Pixels {
    let low = if end { Pixels::MIN } else { px(0.0) };
    let high = if start { Pixels::MAX } else { px(0.0) };
    distance.max(low).min(high)
}

/// What the row shows, with the button that shows its actions when `label` names one.
fn front(
    id: ElementId,
    label: Option<SharedString>,
    content: AnyElement,
    open: &Entity<bool>,
) -> Div {
    let more = label.map(|label| {
        let toggle = open.clone();
        Button::icon((id.clone(), "more"), Icon::new(icon::MORE, label)).on_click(
            move |_, _, app| {
                toggle.update(app, |shown, context| {
                    *shown = !*shown;
                    context.notify();
                });
            },
        )
    });
    div()
        .debug_selector(move || format!("{id}-front"))
        .relative()
        .flex()
        .items_center()
        .w_full()
        .child(div().flex_1().min_w_0().child(content))
        .children(more)
}

/// The nodes a screen reader runs the actions with when the row has no button: one over
/// the other, so that a finger that explores finds both.
fn spoken(label: &SharedString, actions: [Option<&SwipeAction>; 2]) -> Vec<Stateful<Div>> {
    let actions = actions.into_iter().flatten().zip([0.0, SPOKEN]);
    actions
        .map(|(action, bottom)| {
            let run = action.run.clone();
            spoken_action(
                (action.id.clone(), "spoken"),
                format!("{label}, {}", action.label),
                move |window, cx| run(&ClickEvent::default(), window, cx),
            )
            .bottom(px(bottom))
        })
        .collect()
}

/// The same actions, for the node of the row's tile.
fn named(actions: [Option<&SwipeAction>; 2]) -> Vec<Named> {
    let actions = actions.into_iter().flatten();
    actions
        .map(|action| (action.label.clone(), action.run.clone()))
        .collect()
}

/// Paints the row: always `surface`, or what [`SwipeRow::fill`] names while it moves.
fn painted(front: Div, fill: Option<fn(&Colors) -> Hsla>, moving: bool, colors: &Colors) -> Div {
    match fill {
        None => front.bg(colors.surface),
        Some(fill) if moving => front.bg(fill(colors)),
        Some(_) => front,
    }
}

/// Runs the action of the side a swipe past the threshold went to.
fn swiped(row: Stateful<Div>, track: Entity<Track>, runs: [Option<OnClick>; 2]) -> Stateful<Div> {
    let [start, end] = runs;
    pan::follow(row, track, move |by, window, cx| {
        let run = if by >= px(THRESHOLD) {
            start.as_ref()
        } else if by <= px(-THRESHOLD) {
            end.as_ref()
        } else {
            None
        };
        if let Some(run) = run {
            run(&ClickEvent::default(), window, cx);
        }
    })
}

impl RenderOnce for SwipeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let track = window.use_keyed_state((self.id.clone(), "pan"), cx, |_, _| Track::default());
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false);
        let shown = *open.read(cx);
        let distance = offset(
            track.read(cx).distance(),
            self.start.is_some(),
            self.end.is_some(),
        );
        let under = if distance > px(0.0) {
            self.start.as_ref()
        } else if distance < px(0.0) {
            self.end.as_ref()
        } else {
            None
        };
        let under = under.map(|action| behind(action, distance, &colors));

        let label = self.button.then(|| self.actions_label.clone());
        let sides = [self.start.as_ref(), self.end.as_ref()];
        let on_tile = !self.button && self.content.takes_actions();
        let actions = if on_tile { named(sides) } else { Vec::new() };
        let apart = !self.button && !on_tile;
        let content = self.content.draw(actions);
        let front = front(self.id.clone(), label, content, &open).left(distance);
        let front = painted(front, self.fill, distance != px(0.0), &colors);
        let row = div()
            .id((self.id.clone(), "swipe"))
            .relative()
            .w_full()
            .overflow_hidden()
            .children(under)
            .child(front)
            .when(apart, |row| {
                row.children(spoken(&self.actions_label, sides))
            });
        let runs = [&self.start, &self.end].map(|side| side.as_ref().map(|a| a.run.clone()));
        let row = swiped(row, track, runs);

        let id = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || id.to_string())
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .child(row)
            .when(shown && self.button, |element| {
                element.child(strip([self.start, self.end], &open))
            })
    }
}

#[cfg(test)]
mod tests;
