//! Pages side by side, one shown at a time, with a dot for each.
//!
//! ```rust,ignore
//! Pager::new("welcome", "Welcome")
//!     .page("Plan a trip", first)
//!     .page("Share it", second)
//!     .current(self.page)
//!     .on_change(cx.listener(|this, &page, _, cx| this.show(page, cx)));
//! ```
//!
//! The app keeps which page is shown. A swipe of 56 dp to the left shows the next page, to
//! the right the one before; the page follows the finger and its neighbour comes with it. A
//! finger that moves up or down scrolls the page around the pager. The height is that of
//! the page shown.
//!
//! **Keyboard and screen reader.** Each dot is a button named after its page, and the
//! shown one is selected. The left and right arrows change the page when the pager has the
//! focus, as do the scroll actions of a screen reader.
//!
//! Material 3 has no specification for page indicators: 8 dp dots are a choice of this
//! crate, and the 56 dp of a swipe are those of `SwipeToDismissBoxDefaults`.

#![expect(clippy::arithmetic_side_effects, reason = "lengths and indices")]

use std::cell::Cell;
use std::rc::Rc;

use gpui::accesskit::{Action, Role};
use gpui::{
    AnyElement, App, Div, ElementId, Entity, KeyDownEvent, Pixels, SharedString, Stateful, Window,
    canvas, div, prelude::*, px, transparent_black,
};

use super::pan::{self, Pan, Track};
use crate::pressable::{pressable, state_layer};
use crate::theme::{Colors, Theme};

/// How far a page is swiped to change it.
const THRESHOLD: f32 = 56.0;
/// Side of a dot.
const DOT: f32 = 8.0;
/// What is drawn around a dot when it is pressed.
const HALO: f32 = 40.0;

type OnChange = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Pages that are swiped through.
#[derive(IntoElement)]
pub struct Pager {
    id: ElementId,
    label: SharedString,
    pages: Vec<(SharedString, AnyElement)>,
    current: usize,
    on_change: Option<OnChange>,
}

impl Pager {
    /// `label` names it to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            pages: Vec::new(),
            current: 0,
            on_change: None,
        }
    }

    /// Add the next page. `label` names it and its dot.
    pub fn page(mut self, label: impl Into<SharedString>, content: impl IntoElement) -> Self {
        self.pages.push((label.into(), content.into_any_element()));
        self
    }

    /// The page shown; the first by default.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    /// Runs with the page the user asks for.
    pub fn on_change(
        mut self,
        on_change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }
}

/// Where the pager is and where it can go.
#[derive(Clone)]
struct Place {
    current: usize,
    count: usize,
    on_change: Option<OnChange>,
}

impl Place {
    /// Ask for the page `by` pages after the current one, if there is one.
    fn step(&self, by: isize, window: &mut Window, cx: &mut App) {
        let to = self.current.checked_add_signed(by);
        if let (Some(to), Some(on_change)) =
            (to.filter(|to| *to < self.count), self.on_change.as_ref())
        {
            on_change(&to, window, cx);
        }
    }

    /// How far the page moves for a finger that moved by `distance`: not past an end.
    fn offset(&self, distance: Pixels) -> Pixels {
        if (distance > px(0.0) && self.current == 0)
            || (distance < px(0.0) && self.current + 1 >= self.count)
        {
            px(0.0)
        } else {
            distance
        }
    }
}

/// One page, `at` this far from the start of the view.
fn sheet(index: usize, label: SharedString, content: AnyElement, at: Pixels) -> Stateful<Div> {
    div()
        .id(("pager-page", index))
        .debug_selector(move || format!("page-{index}"))
        .role(Role::Group)
        .aria_label(label)
        .flex()
        .flex_col()
        .w_full()
        .left(at)
        .child(content)
}

/// The page shown and, while a finger moves it, its neighbours.
fn pages(
    pages: Vec<(SharedString, AnyElement)>,
    place: &Place,
    offset: Pixels,
    width: Pixels,
) -> Vec<Stateful<Div>> {
    let current = place.current;
    pages
        .into_iter()
        .enumerate()
        .filter_map(|(index, (label, content))| {
            if index == current {
                return Some(sheet(index, label, content, offset).relative());
            }
            let side = if offset > px(0.0) && index + 1 == current {
                offset - width
            } else if offset < px(0.0) && index == current + 1 {
                offset + width
            } else {
                return None;
            };
            Some(sheet(index, label, content, side).absolute().top_0())
        })
        .collect()
}

fn dot(index: usize, label: SharedString, place: &Place, colors: &Colors) -> Stateful<Div> {
    let selected = index == place.current;
    let fill = if selected {
        colors.primary
    } else {
        colors.outline
    };
    let drawn = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(HALO))
        .rounded_full()
        .child(state_layer(colors.on_surface))
        .child(div().size(px(DOT)).rounded_full().bg(fill));
    let place = place.clone();
    let by = isize::try_from(index).unwrap_or(isize::MAX)
        - isize::try_from(place.current).unwrap_or(isize::MAX);
    pressable(
        ("pager-dot", index),
        Role::Tab,
        label,
        false,
        colors.primary,
        Some(Rc::new(move |_, window, cx| place.step(by, window, cx))),
    )
    .debug_selector(move || format!("dot-{index}"))
    .aria_selected(selected)
    .child(drawn)
}

fn keys(element: Stateful<Div>, place: &Place) -> Stateful<Div> {
    let (key, back, forth) = (place.clone(), place.clone(), place.clone());
    element
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let by = match event.keystroke.key.as_str() {
                "left" => -1,
                "right" => 1,
                _ => return,
            };
            cx.stop_propagation();
            key.step(by, window, cx);
        })
        .on_a11y_action(Action::ScrollLeft, move |_, window, cx| {
            back.step(-1, window, cx);
        })
        .on_a11y_action(Action::ScrollRight, move |_, window, cx| {
            forth.step(1, window, cx);
        })
}

/// Turns the page when a swipe past the threshold is released.
fn swiped(view: Stateful<Div>, track: Entity<Track>, place: Place) -> Stateful<Div> {
    pan::follow(view, track, move |pan, window, cx| {
        let Pan::Released(distance) = pan else {
            return;
        };
        if distance <= px(-THRESHOLD) {
            place.step(1, window, cx);
        } else if distance >= px(THRESHOLD) {
            place.step(-1, window, cx);
        }
    })
}

fn dot_row(label: SharedString, dots: Vec<Stateful<Div>>) -> Stateful<Div> {
    div()
        .id("pager-dots")
        .role(Role::TabList)
        .aria_label(label)
        .flex()
        .flex_wrap()
        .justify_center()
        .children(dots)
}

/// Records how wide the view is, where its neighbours go.
fn measure(width: Rc<Cell<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, _, _| width.set(bounds.size.width),
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

impl RenderOnce for Pager {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let track = window.use_keyed_state((self.id.clone(), "pan"), cx, |_, _| Track::default());
        let width = window
            .use_keyed_state((self.id.clone(), "width"), cx, |_, _| {
                Rc::new(Cell::new(px(0.0)))
            })
            .read(cx)
            .clone();
        let count = self.pages.len();
        let place = Place {
            current: self.current.min(count.saturating_sub(1)),
            count,
            on_change: self.on_change,
        };
        let offset = place.offset(track.read(cx).distance());

        let dots: Vec<_> = self
            .pages
            .iter()
            .enumerate()
            .map(|(index, (label, _))| dot(index, label.clone(), &place, &colors))
            .collect();
        let view = div()
            .id((self.id.clone(), "view"))
            .relative()
            .w_full()
            .overflow_hidden()
            .child(measure(width.clone()))
            .children(pages(self.pages, &place, offset, width.get()));
        let view = swiped(view, track, place.clone());

        let ring = colors.primary;
        let selector = self.id.clone();
        let pager = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Group)
            .aria_label(self.label.clone())
            .tab_index(0)
            .border(px(2.0))
            .border_color(transparent_black())
            .focus_visible(move |style| style.border_color(ring))
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .child(view)
            .child(dot_row(self.label, dots));
        keys(pager, &place)
    }
}

#[cfg(test)]
mod tests;
