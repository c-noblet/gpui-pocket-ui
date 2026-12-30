use gpui::{
    Context, IntoElement, Render, TestAppContext, TouchPhase, VisualTestContext, Window, div,
    point, px,
};

use super::*;
use crate::test_support::{coast, drag, open, press, touch, touch_tap, tree};

struct Page {
    current: usize,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pager = ["One", "Two", "Three"].into_iter().fold(
            Pager::new("pager", "Welcome").current(self.current),
            |pager, name| pager.page(name, div().h(px(120.0)).child(name)),
        );
        let pager = pager.on_change(cx.listener(|this, &page, _, cx| {
            this.current = page;
            cx.notify();
        }));
        div()
            .id("page")
            .w(px(320.0))
            .h(px(300.0))
            .overflow_y_scroll()
            .child(pager)
            .child(div().h(px(900.0)))
    }
}

fn page(cx: &mut TestAppContext) -> (gpui::Entity<Page>, &mut VisualTestContext) {
    open(cx, |_, _| Page { current: 0 })
}

fn pan(cx: &mut VisualTestContext, id: &'static str, x: f32, y: f32) {
    let from = cx.debug_bounds(id).unwrap().center();
    drag(cx, from, point(px(x), px(y)));
    cx.run_until_parked();
}

#[gpui::test]
fn a_swipe_changes_the_page_within_the_ends(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let current = |visual: &mut VisualTestContext| page.read_with(visual, |page, _| page.current);
    pan(cx, "page-0", 100.0, 0.0);
    assert_eq!(current(cx), 0, "nothing before the first");
    pan(cx, "page-0", -40.0, 0.0);
    assert_eq!(current(cx), 0, "too short");
    pan(cx, "page-0", -100.0, 0.0);
    assert_eq!(current(cx), 1);
    pan(cx, "page-1", 100.0, 0.0);
    assert_eq!(current(cx), 0);
}

#[gpui::test]
fn the_neighbour_comes_with_the_finger(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    assert!(cx.debug_bounds("page-1").is_none());
    let from = cx.debug_bounds("page-0").unwrap().center();
    touch(cx, TouchPhase::Started, from);
    touch(cx, TouchPhase::Moved, from + point(px(-100.0), px(0.0)));
    cx.run_until_parked();
    let shown = cx.debug_bounds("page-0").unwrap();
    let next = cx.debug_bounds("page-1").unwrap();
    assert_eq!(next.left(), shown.right());
}

#[gpui::test]
fn a_vertical_swipe_scrolls_what_is_around(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let before = cx.debug_bounds("pager").unwrap().top();
    pan(cx, "page-0", -30.0, -100.0);
    assert!(cx.debug_bounds("pager").unwrap().top() < before);
    assert_eq!(page.read_with(cx, |page, _| page.current), 0);
}

#[gpui::test]
fn dots_arrows_and_the_reader_go_without_a_swipe(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let current = |visual: &mut VisualTestContext| page.read_with(visual, |page, _| page.current);
    touch_tap(cx, "dot-2");
    cx.run_until_parked();
    assert_eq!(current(cx), 2);
    press(cx, "tab");
    press(cx, "left");
    cx.run_until_parked();
    assert_eq!(current(cx), 1);
    let nodes = tree(cx);
    assert!(nodes.iter().any(|node| node["role"] == "TabList"));
    assert!(
        nodes
            .iter()
            .any(|node| node["role"] == "Tab" && node["label"] == "Two")
    );
}

#[gpui::test]
fn a_swipe_that_coasts_turns_one_page(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let from = cx.debug_bounds("page-0").unwrap().center();
    pan(cx, "page-0", -100.0, 0.0);
    coast(cx, from, point(px(-100.0), px(0.0)));
    assert_eq!(page.read_with(cx, |page, _| page.current), 1);
}
