//! A row of large items that is swiped through.
//!
//! ```rust,ignore
//! Carousel::new("places", "Places")
//!     .item(CarouselItem::new("Lyon").child(Picture::new("lyon", lyon, "").aspect(186.0 / 205.0)))
//!     .item(CarouselItem::new("Brest").child(Picture::new("brest", brest, "")));
//! ```
//!
//! Every item has the same size and the row scrolls freely: the items that shrink and snap of
//! the Material 3 layouts are not done. A finger that moves up or down scrolls the page.
//!
//! **Keyboard and screen reader.** The carousel takes the focus, where the left and right
//! arrows move it by an item, as do the scroll actions of a screen reader. Every item is in
//! the tree, with its place.
//!
//! The sizes are those of the samples of androidx.compose.material3 (Apache-2.0),
//! [`CarouselSamples.kt`]: items of 186 by 205 dp, 8 dp apart, 16 dp at the ends, with the
//! extra large shape of 28 dp.
//!
//! [`CarouselSamples.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/samples/src/main/java/androidx/compose/material3/samples/CarouselSamples.kt

#![expect(clippy::arithmetic_side_effects, reason = "lengths and indices")]

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, Div, ElementId, ScrollHandle, SharedString, Stateful, Window, div, prelude::*,
    px, transparent_black,
};

use super::pan;
use crate::theme::{Colors, Theme};

/// Size of an item.
const WIDTH: f32 = 186.0;
const HEIGHT: f32 = 205.0;
/// Room between two items.
const SPACING: f32 = 8.0;
/// Room before the first item and after the last.
const PADDING: f32 = 16.0;
/// Corner radius of an item.
const RADIUS: f32 = 28.0;

/// One item of a [`Carousel`].
pub struct CarouselItem {
    label: SharedString,
    children: Vec<AnyElement>,
}

impl CarouselItem {
    /// `label` names the item to screen readers.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            children: Vec::new(),
        }
    }

    /// Add what the item shows.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

/// Items side by side.
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    label: SharedString,
    items: Vec<CarouselItem>,
    width: f32,
    height: f32,
}

impl Carousel {
    /// `label` names it to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
            width: WIDTH,
            height: HEIGHT,
        }
    }

    /// Add the next item.
    pub fn item(mut self, item: CarouselItem) -> Self {
        self.items.push(item);
        self
    }

    /// The size of every item, in dp.
    pub fn item_size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

fn item(
    index: usize,
    count: usize,
    item: CarouselItem,
    size: (f32, f32),
    colors: &Colors,
) -> Stateful<Div> {
    div()
        .id(("carousel-item", index))
        .debug_selector(move || format!("carousel-item-{index}"))
        .role(Role::ListItem)
        .aria_label(item.label)
        .aria_position_in_set(index + 1)
        .aria_size_of_set(count)
        .flex()
        .flex_col()
        .flex_none()
        .w(px(size.0))
        .h(px(size.1))
        .overflow_hidden()
        .rounded(px(RADIUS))
        .bg(colors.surface_container_highest)
        .children(item.children)
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let handle = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let count = self.items.len();
        let size = (self.width, self.height);
        let items: Vec<_> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(index, each)| item(index, count, each, size, &colors))
            .collect();

        let ring = colors.primary;
        let selector = self.id.clone();
        let scrolled = div()
            .id((self.id.clone(), "sideways"))
            .flex()
            .w_full()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&handle)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(SPACING))
                    .px(px(PADDING))
                    .children(items),
            );
        let carousel = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::List)
            .aria_label(self.label)
            .tab_index(0)
            .border(px(2.0))
            .border_color(transparent_black())
            .focus_visible(move |style| style.border_color(ring))
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .min_w_0()
            .child(scrolled);
        pan::hold(pan::scroll_keys(
            carousel,
            &handle,
            px(self.width + SPACING),
        ))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, VisualTestContext, point};

    use super::*;
    use crate::material::conformance;
    use crate::test_support::{drag, open, press, tree};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let carousel = ["Lyon", "Brest", "Nantes"]
                .into_iter()
                .fold(Carousel::new("places", "Places"), |carousel, place| {
                    carousel.item(CarouselItem::new(place).child(place))
                });
            div()
                .id("page")
                .w(px(320.0))
                .h(px(300.0))
                .overflow_y_scroll()
                .child(carousel)
                .child(div().h(px(900.0)))
        }
    }

    fn pan(cx: &mut VisualTestContext, x: f32, y: f32) {
        let from = cx.debug_bounds("carousel-item-0").unwrap().center();
        drag(cx, from, point(px(x), px(y)));
        cx.run_until_parked();
    }

    #[gpui::test]
    fn a_swipe_goes_sideways_or_to_the_page(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);
        let start = cx.debug_bounds("carousel-item-0").unwrap();
        pan(cx, -20.0, -100.0);
        let up = cx.debug_bounds("carousel-item-0").unwrap();
        assert!(up.top() < start.top());
        assert_eq!(up.left(), start.left());

        pan(cx, -100.0, -20.0);
        let aside = cx.debug_bounds("carousel-item-0").unwrap();
        assert!(aside.left() < up.left());
        assert_eq!(aside.top(), up.top());
    }

    #[gpui::test]
    fn the_arrows_move_by_an_item_and_the_reader_knows_the_places(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);
        let start = cx.debug_bounds("carousel-item-0").unwrap();
        press(cx, "tab");
        press(cx, "right");
        cx.run_until_parked();
        let moved = cx.debug_bounds("carousel-item-0").unwrap();
        assert_eq!(start.left() - moved.left(), px(WIDTH + SPACING));
        let nodes = tree(cx);
        assert_eq!(conformance::node(&nodes, "Places")["role"], "List");
        assert_eq!(conformance::node(&nodes, "Nantes")["role"], "ListItem");
    }
}
