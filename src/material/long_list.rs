//! A long list whose items are built as they come into view, with pull to refresh.
//!
//! The app keeps one [`LongListState`] per list: it holds the scroll position, which
//! stays when the page is drawn again or items are added.
//!
//! ```rust,ignore
//! let mails = LongListState::new(self.mails.len());
//! LongList::new("mails", "Mails", &mails, move |index, _, _| row(index))
//!     .on_end_reached(cx.listener_for_end(..))
//!     .on_refresh("Refresh", refreshing, |_, cx| reload(cx));
//! // When items arrive: mails.set_count(more);
//! ```
//!
//! Give it a bounded height, and do not put it in a page that scrolls: both would move.
//!
//! **Pull to refresh.** A finger that moves down while the list is already at its top pulls;
//! any other pan scrolls the list. The same is done without a gesture by the button above
//! the list, which is shown unless the app has an action of its own
//! ([`LongList::without_refresh_button`]).
//!
//! **Keyboard and screen reader.** The list takes the focus: page up and page down scroll
//! it, and so do the scroll actions of a screen reader.
//!
//! The numbers of the pull come from [`PullToRefresh.kt`] of androidx.compose.material3
//! (Apache-2.0). Its indicator is drawn here with the 40 dp circle of this crate.
//!
//! [`PullToRefresh.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/pulltorefresh/PullToRefresh.kt

#![expect(clippy::arithmetic_side_effects, reason = "lengths and item counts")]

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use gpui::accesskit::{Action, Role};
use gpui::{
    AnyElement, App, Div, ElementId, Entity, KeyDownEvent, ListAlignment, ListOffset, ListState,
    Pixels, Point, ScrollEvent, SharedString, Stateful, TouchPhase, Window, div, list, prelude::*,
    px,
};

use super::button::{Button, Variant};
use super::progress_indicator::CircularProgressIndicator;
use crate::theme::{Colors, Theme};

/// `PositionalThreshold`: how far the indicator is pulled to refresh.
const THRESHOLD: f32 = 80.0;
/// `DragMultiplier`: the indicator moves this much for the finger's movement.
const DRAG: f32 = 0.5;
/// Side of the circle that holds the spinner.
const INDICATOR: f32 = 48.0;
/// Drawn above and below what is in view.
const OVERDRAW: f32 = 200.0;
/// The part of the height a page key or a screen reader scrolls.
const PAGE: f32 = 0.8;
/// How many items before the end the end counts as reached.
const END_THRESHOLD: usize = 3;

/// Where a [`LongList`] is scrolled to, and how many items it has.
#[derive(Clone)]
pub struct LongListState {
    list: ListState,
    /// The count at which the end was last reported.
    reported: Rc<Cell<usize>>,
}

impl LongListState {
    /// A list of `count` items, at its top.
    pub fn new(count: usize) -> Self {
        Self {
            list: ListState::new(count, ListAlignment::Top, px(OVERDRAW)),
            reported: Rc::new(Cell::new(usize::MAX)),
        }
    }

    /// How many items it has.
    pub fn count(&self) -> usize {
        self.list.item_count()
    }

    /// Add or remove items at the end. The position is kept.
    pub fn set_count(&self, count: usize) {
        let now = self.count();
        if count > now {
            self.list.splice(now..now, count - now);
        } else if count < now {
            self.list.splice(count..now, 0);
        }
    }

    /// The items in `old` were replaced by `count` others.
    pub fn splice(&self, old: Range<usize>, count: usize) {
        self.list.splice(old, count);
    }

    /// Report the end again for the same count: after a load that failed.
    pub fn retry_end(&self) {
        self.reported.set(usize::MAX);
    }

    /// Bring the item at `index` to the top.
    pub fn scroll_to(&self, index: usize) {
        self.list.scroll_to(ListOffset {
            item_ix: index,
            offset_in_item: px(0.0),
        });
    }

    /// The index of the first item in view.
    pub fn first_visible(&self) -> usize {
        self.list.logical_scroll_top().item_ix
    }

    fn at_top(&self) -> bool {
        let top = self.list.logical_scroll_top();
        top.item_ix == 0 && top.offset_in_item <= px(0.0)
    }
}

type Callback = Rc<dyn Fn(&mut Window, &mut App)>;
type RenderItem = Box<dyn FnMut(usize, &mut Window, &mut App) -> AnyElement>;

struct Refresh {
    label: SharedString,
    refreshing: bool,
    button: bool,
    run: Callback,
}

/// A vertical list that builds only the items near the view.
#[derive(IntoElement)]
pub struct LongList {
    id: ElementId,
    label: SharedString,
    state: LongListState,
    render: RenderItem,
    end: Option<Callback>,
    end_threshold: usize,
    refresh: Option<Refresh>,
}

impl LongList {
    /// `label` names it to screen readers. `render` builds the item at an index.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &LongListState,
        mut render: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            render: Box::new(move |index, window, cx| render(index, window, cx).into_any_element()),
            end: None,
            end_threshold: END_THRESHOLD,
            refresh: None,
        }
    }

    /// Runs once per item count when one of the last items is built: load more.
    pub fn on_end_reached(mut self, run: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.end = Some(Rc::new(run));
        self
    }

    /// How many items before the end [`Self::on_end_reached`] runs; 3 by default.
    pub fn end_threshold(mut self, items: usize) -> Self {
        self.end_threshold = items;
        self
    }

    /// Pull to refresh. `label` is on the button that does the same. While `refreshing`
    /// the spinner is shown and `run` does not run again.
    pub fn on_refresh(
        mut self,
        label: impl Into<SharedString>,
        refreshing: bool,
        run: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.refresh = Some(Refresh {
            label: label.into(),
            refreshing,
            button: true,
            run: Rc::new(run),
        });
        self
    }

    /// No button above the list: the app offers a refresh of its own.
    pub fn without_refresh_button(mut self) -> Self {
        if let Some(refresh) = self.refresh.as_mut() {
            refresh.button = false;
        }
        self
    }
}

/// The pull of a finger on the list.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Pull {
    #[default]
    Idle,
    /// A finger stopped a fling at the top and has not moved yet.
    Armed,
    Pulling(Pixels),
}

impl Pull {
    fn distance(self) -> Pixels {
        match self {
            Pull::Pulling(pulled) => pulled,
            Pull::Idle | Pull::Armed => px(0.0),
        }
    }

    /// A first movement: it pulls when it goes down from the top.
    fn begin(delta: Point<Pixels>, at_top: bool) -> Self {
        if !at_top {
            Pull::Idle
        } else if delta == Point::default() {
            Pull::Armed
        } else if delta.y > px(0.0) && delta.y.abs() >= delta.x.abs() {
            Pull::Pulling(delta.y)
        } else {
            Pull::Idle
        }
    }

    /// What a pan does to the pull. Returns true when it is released past the threshold.
    fn pan(&mut self, event: &ScrollEvent, at_top: bool) -> bool {
        let delta = event.delta.pixel_delta(px(16.0));
        match (event.touch_phase, *self) {
            (TouchPhase::Started, _) => *self = Pull::begin(delta, at_top),
            (TouchPhase::Moved, Pull::Armed) => *self = Pull::begin(delta, at_top),
            (TouchPhase::Moved, Pull::Pulling(pulled)) => {
                *self = Pull::Pulling((pulled + delta.y).max(px(0.0)));
            }
            (TouchPhase::Moved, Pull::Idle) => {}
            (TouchPhase::Ended, Pull::Pulling(pulled)) => {
                *self = Pull::Idle;
                return f32::from(pulled + delta.y) * DRAG >= THRESHOLD;
            }
            // Also the end of a fling, whose last step is long after a late frame.
            (TouchPhase::Ended | TouchPhase::Cancelled, _) => *self = Pull::Idle,
        }
        false
    }
}

fn indicator(pulled: f32, refreshing: bool, label: SharedString, colors: &Colors) -> Div {
    let spinner = CircularProgressIndicator::new("long-list-spinner", label);
    let spinner = if refreshing {
        spinner
    } else {
        spinner.progress(pulled / THRESHOLD)
    };
    let shown = if refreshing {
        THRESHOLD
    } else {
        pulled.min(THRESHOLD)
    };
    div()
        .debug_selector(|| "long-list-indicator".into())
        .absolute()
        .left_0()
        .right_0()
        .top(px(shown - INDICATOR))
        .flex()
        .justify_center()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(INDICATOR))
                .rounded_full()
                .bg(colors.surface_container_high)
                .shadow_md()
                .child(spinner),
        )
}

/// Scroll by a part of the view, up for -1 and down for 1.
fn page(state: &LongListState, towards: f32, window: &mut Window) {
    let height = state.list.viewport_bounds().size.height;
    state.list.scroll_by(height * (PAGE * towards));
    window.refresh();
}

fn keys(element: Stateful<Div>, state: &LongListState) -> Stateful<Div> {
    let (key, down, up) = (state.clone(), state.clone(), state.clone());
    element
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let towards = match event.keystroke.key.as_str() {
                "pagedown" => 1.0,
                "pageup" => -1.0,
                _ => return,
            };
            cx.stop_propagation();
            page(&key, towards, window);
        })
        .on_a11y_action(Action::ScrollDown, move |_, window, _| {
            page(&down, 1.0, window);
        })
        .on_a11y_action(Action::ScrollUp, move |_, window, _| {
            page(&up, -1.0, window)
        })
}

/// The items, each a list item that knows its place; reports the end.
fn items(
    state: &LongListState,
    mut render: RenderItem,
    end: Option<Callback>,
    threshold: usize,
) -> gpui::List {
    let count = state.count();
    let reported = state.reported.clone();
    list(state.list.clone(), move |index, window, cx| {
        let near = index + threshold >= count.saturating_sub(1);
        if let Some(end) = end.clone().filter(|_| near && reported.get() != count) {
            reported.set(count);
            // The list is being drawn: what the app changes comes after.
            window.defer(cx, move |window, cx| end(window, cx));
        }
        div()
            .id(("long-list-item", index))
            .role(Role::ListItem)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(count)
            .w_full()
            .child(render(index, window, cx))
            .into_any_element()
    })
    .size_full()
}

/// The pan that pulls, watched around the list: the list has scrolled by then.
fn pullable(
    element: Stateful<Div>,
    state: &LongListState,
    pull: Entity<Pull>,
    run: Callback,
) -> Stateful<Div> {
    let at_top = state.at_top();
    element.on_scroll(move |event, window, cx| {
        let released = pull.update(cx, |pull, context| {
            let before = *pull;
            let released = pull.pan(event, at_top);
            if *pull != before {
                context.notify();
            }
            released
        });
        if released {
            run(window, cx);
        }
    })
}

impl RenderOnce for LongList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let selector = self.id.clone();
        let pull = window.use_keyed_state((self.id.clone(), "pull"), cx, |_, _| Pull::default());
        let distance = f32::from(pull.read(cx).distance()) * DRAG;
        let refreshing = self.refresh.as_ref().is_some_and(|r| r.refreshing);
        let ring = colors.primary;

        let view = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::List)
            .aria_label(self.label.clone())
            .tab_index(0)
            .border(px(2.0))
            .border_color(gpui::transparent_black())
            .focus_visible(move |style| style.border_color(ring))
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden();
        let view = keys(view, &self.state).child(items(
            &self.state,
            self.render,
            self.end,
            self.end_threshold,
        ));
        let view = match self.refresh.as_ref() {
            Some(refresh) if !refresh.refreshing => {
                pullable(view, &self.state, pull, refresh.run.clone())
            }
            Some(_) | None => view,
        };
        let view = view.when(refreshing || distance > 0.0, |view| {
            let label = self
                .refresh
                .as_ref()
                .map_or(self.label, |refresh| refresh.label.clone());
            view.child(indicator(distance, refreshing, label, &colors))
        });

        let button = self
            .refresh
            .filter(|refresh| refresh.button)
            .map(|refresh| {
                let run = refresh.run;
                div().flex().flex_none().justify_end().child(
                    Button::new("long-list-refresh", refresh.label)
                        .variant(Variant::Text)
                        .disabled(refresh.refreshing)
                        .on_click(move |_, pressed_in, app| run(pressed_in, app)),
                )
            });

        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .children(button)
            .child(view)
    }
}

#[cfg(test)]
mod tests;
