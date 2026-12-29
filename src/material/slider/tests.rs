#![expect(clippy::arithmetic_side_effects, reason = "test positions and counts")]

use gpui::{
    Context, Modifiers, MouseButton, Render, ScrollHandle, TestAppContext, TouchPhase,
    VisualTestContext, point,
};

use super::*;
use crate::material::conformance::node;
use crate::test_support::{open, press, swipe, touch, tree};

struct Page {
    value: f32,
    low: f32,
    high: f32,
    disabled: bool,
    narrow: bool,
    scroll: ScrollHandle,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("page")
            .h(px(300.0))
            .w(px(if self.narrow { 240.0 } else { 400.0 }))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                Slider::new("volume", "Volume")
                    .bounds(0.0, 100.0)
                    .step(10.0)
                    .value(self.value)
                    .disabled(self.disabled)
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.value = *value;
                        cx.notify();
                    })),
            )
            .child(
                RangeSlider::new("price", "Lowest", "Highest")
                    .bounds(0.0, 100.0)
                    .values(self.low, self.high)
                    .on_change(cx.listener(|this, (low, high), _, cx| {
                        (this.low, this.high) = (*low, *high);
                        cx.notify();
                    })),
            )
            .child(div().h(px(1000.0)))
    }
}

fn page(cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    open(cx, |_, _| Page {
        value: 50.0,
        low: 20.0,
        high: 80.0,
        disabled: false,
        narrow: false,
        scroll: ScrollHandle::new(),
    })
}

fn value(page: &Entity<Page>, cx: &mut VisualTestContext) -> f32 {
    page.read_with(cx, |page, _| page.value)
}

fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, by: Pixels) {
    let to = from + point(by, px(0.0));
    touch(cx, TouchPhase::Started, from);
    touch(cx, TouchPhase::Moved, from + point(by / 2.0, px(0.0)));
    touch(cx, TouchPhase::Moved, to);
    touch(cx, TouchPhase::Ended, to);
}

#[gpui::test]
fn every_handle_is_48_dp(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    for id in ["volume", "price-start", "price-end"] {
        let size = cx.debug_bounds(id).unwrap().size;
        assert!(size.width >= px(48.0) && size.height >= px(48.0), "{id}");
    }
}

#[gpui::test]
fn a_finger_drags_the_handle_and_a_mouse_too(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let handle = cx.debug_bounds("volume").unwrap().center();

    drag(cx, handle, px(115.0));
    assert_eq!(value(&page, cx), 80.0);

    let moved = cx.debug_bounds("volume").unwrap().center();
    cx.simulate_mouse_down(moved, MouseButton::Left, Modifiers::none());
    let to = moved - point(px(400.0), px(0.0));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert_eq!(value(&page, cx), 0.0);
    // Released: moving no longer changes it.
    cx.simulate_mouse_move(moved, MouseButton::Left, Modifiers::none());
    assert_eq!(value(&page, cx), 0.0);
}

#[gpui::test]
fn a_tap_on_the_track_jumps_and_a_swipe_scrolls(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let handle = cx.debug_bounds("volume").unwrap().center();
    let right = point(px(395.0), handle.y);
    touch(cx, TouchPhase::Started, right);
    touch(cx, TouchPhase::Ended, right);
    assert_eq!(value(&page, cx), 100.0);

    swipe(cx, point(px(100.0), handle.y), px(-100.0));
    assert_eq!(value(&page, cx), 100.0);
    let scrolled = page.read_with(cx, |page, _| page.scroll.offset().y);
    assert!(scrolled < px(0.0), "{scrolled:?}");
}

#[gpui::test]
fn a_vertical_swipe_from_the_handle_scrolls(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let handle = cx.debug_bounds("volume").unwrap().center();

    swipe(cx, handle, px(-100.0));

    assert_eq!(value(&page, cx), 50.0);
    let scrolled = page.read_with(cx, |page, _| page.scroll.offset().y);
    assert!(scrolled < px(0.0), "{scrolled:?}");
}

#[gpui::test]
fn the_ends_of_a_range_do_not_cross(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let start = cx.debug_bounds("price-start").unwrap().center();

    drag(cx, start, px(390.0));

    page.read_with(cx, |page, _| {
        assert_eq!((page.low, page.high), (80.0, 80.0))
    });
}

#[gpui::test]
fn keys_move_the_focused_handle(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    press(cx, "tab");
    for (key, expected) in [
        ("right", 60.0),
        ("up", 70.0),
        ("left", 60.0),
        ("down", 50.0),
        ("home", 0.0),
        ("end", 100.0),
    ] {
        press(cx, key);
        assert_eq!(value(&page, cx), expected, "{key}");
    }
    press(cx, "tab");
    press(cx, "right");
    page.read_with(cx, |page, _| assert_eq!(page.low, 25.0));
}

#[gpui::test]
fn screen_readers_get_the_value_and_can_scroll_it(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    let nodes = tree(cx);
    let volume = node(&nodes, "Volume");
    assert_eq!(volume["role"], "Slider");
    let text = volume.to_string();
    assert!(text.contains("50") && text.contains("100"), "{text}");
    let actions = volume["on_action"].to_string();
    assert!(
        actions.contains("ScrollLeft") && actions.contains("ScrollRight"),
        "{actions}"
    );
    assert_eq!(node(&nodes, "Highest")["role"], "Slider");
}

#[gpui::test]
fn a_disabled_one_does_not_move(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    cx.update(|_, app| {
        page.update(app, |page, context| {
            page.disabled = true;
            context.notify();
        });
    });
    cx.run_until_parked();
    let handle = cx.debug_bounds("volume").unwrap().center();

    drag(cx, handle, px(95.0));
    press(cx, "tab");
    press(cx, "right");

    assert_eq!(value(&page, cx), 50.0);
    let nodes = tree(cx);
    assert!(
        !node(&nodes, "Volume")["on_action"]
            .to_string()
            .contains("Scroll")
    );
}

#[gpui::test]
fn stays_inside_240_dp(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    cx.update(|window, app| {
        window.set_rem_size(px(32.0));
        page.update(app, |page, context| {
            page.narrow = true;
            context.notify();
        });
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("price-end").unwrap().right() <= px(240.0));
}

#[gpui::test]
fn a_sideways_swipe_anywhere_on_the_track_takes_the_handle(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let y = cx.debug_bounds("volume").unwrap().center().y;
    let far = point(px(40.0), y);

    crate::test_support::drag(cx, far, point(px(150.0), px(8.0)));

    assert_eq!(value(&page, cx), 50.0);
    // Again, while the first swipe would still coast.
    let nearer = point(px(44.0), y);
    crate::test_support::drag(cx, nearer, point(px(311.0), px(-8.0)));
    assert_eq!(value(&page, cx), 90.0);
    let scrolled = page.read_with(cx, |page, _| page.scroll.offset().y);
    assert_eq!(scrolled, px(0.0));
}

struct Marked(f32);

impl Render for Marked {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.0)).pt(px(80.0)).child(
            Slider::new("volume", "Volume")
                .bounds(0.0, 100.0)
                .step(10.0)
                .ticks()
                .value_label(|value| format!("{value:.0} %").into())
                .value(self.0)
                .on_change(cx.listener(|this, value, _, cx| {
                    this.0 = *value;
                    cx.notify();
                })),
        )
    }
}

#[gpui::test]
fn the_value_is_labelled_while_it_is_dragged_or_moved_by_keys(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Marked(50.0));
    assert!(cx.debug_bounds("slider-value").is_none());
    let handle = cx.debug_bounds("volume").unwrap().center();

    // A finger that rests on the handle may still scroll the page.
    let along = handle + point(px(40.0), px(0.0));
    touch(cx, TouchPhase::Started, handle);
    touch(cx, TouchPhase::Moved, along);
    cx.run_until_parked();
    assert!(cx.debug_bounds("slider-value").is_some());
    touch(cx, TouchPhase::Ended, along);
    cx.run_until_parked();
    assert!(cx.debug_bounds("slider-value").is_none());

    press(cx, "tab");
    press(cx, "right");
    cx.run_until_parked();
    let label = cx.debug_bounds("slider-value").unwrap();
    assert!(label.bottom() <= handle.y - px(20.0), "{label:?}");
}

#[test]
fn a_tick_sits_under_the_handle_of_its_value() {
    let scale = Scale {
        min: 0.0,
        max: 1.0,
        step: Some(0.25),
    };
    let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(316.0), px(48.0)));
    for values in [Values::One(0.25), Values::Two(0.25, 0.75)] {
        for handle in 0..values.count() {
            let tick = tick_at(scale.fraction(values.get(handle)), 316.0, scale, values);
            let middle = scale.middle(bounds, values, handle);
            assert!((tick - middle).abs() < 0.01, "{tick} {middle}");
        }
    }
}
