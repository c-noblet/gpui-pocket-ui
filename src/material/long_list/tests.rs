use gpui::{
    Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::*;
use crate::material::conformance;
use crate::test_support::{Count, coast, drag, open, press, tree};

struct Page {
    state: LongListState,
    end: Count,
    refreshed: Count,
    refreshing: bool,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (end, refreshed) = (self.end.clone(), self.refreshed.clone());
        div().w(px(320.0)).h(px(480.0)).flex().flex_col().child(
            LongList::new("mails", "Mails", &self.state, |index, _, _| {
                div()
                    .h(px(60.0))
                    .debug_selector(move || format!("item-{index}"))
                    .child(format!("Mail {index}"))
            })
            .on_end_reached(move |_, _| end.add())
            .on_refresh("Refresh", self.refreshing, move |_, _| refreshed.add()),
        )
    }
}

fn page(cx: &mut TestAppContext, count: usize) -> (gpui::Entity<Page>, &mut VisualTestContext) {
    open(cx, |_, _| Page {
        state: LongListState::new(count),
        end: Count::default(),
        refreshed: Count::default(),
        refreshing: false,
    })
}

fn pan(cx: &mut VisualTestContext, by: f32) {
    let from = cx.debug_bounds("mails").unwrap().center();
    drag(cx, from, point(px(0.0), px(by)));
    cx.run_until_parked();
}

#[gpui::test]
fn only_what_is_near_the_view_is_built(cx: &mut TestAppContext) {
    let (_, cx) = page(cx, 10_000);
    assert!(cx.debug_bounds("item-0").is_some());
    assert!(cx.debug_bounds("item-100").is_none());
}

#[gpui::test]
fn the_position_stays_when_items_are_added(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 100);
    pan(cx, -200.0);
    let first = page.read_with(cx, |page, _| page.state.first_visible());
    assert!(first > 0);
    cx.update(|_, app| {
        page.update(app, |page, context| {
            page.state.set_count(200);
            context.notify();
        });
    });
    cx.run_until_parked();
    page.read_with(cx, |page, _| {
        assert_eq!(page.state.count(), 200);
        assert_eq!(page.state.first_visible(), first);
    });
}

#[gpui::test]
fn the_end_is_reported_once_per_count(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 100);
    let ends = page.read_with(cx, |page, _| page.end.clone());
    assert_eq!(ends.get(), 0);
    cx.update(|window, app| {
        page.read(app).state.scroll_to(99);
        window.refresh();
    });
    cx.run_until_parked();
    assert_eq!(ends.get(), 1);
    pan(cx, -100.0);
    assert_eq!(ends.get(), 1);
}

#[gpui::test]
fn a_short_list_reports_its_end_at_once(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 2);
    assert_eq!(page.read_with(cx, |page, _| page.end.get()), 1);
}

#[gpui::test]
fn a_pull_from_the_top_refreshes(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 100);
    let refreshed = page.read_with(cx, |page, _| page.refreshed.clone());
    pan(cx, 100.0);
    assert_eq!(refreshed.get(), 0, "too short");
    assert!(cx.debug_bounds("long-list-indicator").is_none());
    pan(cx, 200.0);
    assert_eq!(refreshed.get(), 1);
}

#[gpui::test]
fn scrolling_up_and_back_down_does_not_refresh(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 100);
    let refreshed = page.read_with(cx, |page, _| page.refreshed.clone());
    pan(cx, -200.0);
    assert!(page.read_with(cx, |page, _| page.state.first_visible()) > 0);
    pan(cx, 400.0);
    assert_eq!(refreshed.get(), 0);
}

#[gpui::test]
fn no_pull_while_refreshing(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 100);
    cx.update(|_, app| {
        page.update(app, |page, context| {
            page.refreshing = true;
            context.notify();
        });
    });
    cx.run_until_parked();
    pan(cx, 300.0);
    assert_eq!(page.read_with(cx, |page, _| page.refreshed.get()), 0);
    assert!(cx.debug_bounds("long-list-indicator").is_some());
}

#[gpui::test]
fn keyboard_refreshes_and_scrolls(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 100);
    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(page.read_with(cx, |page, _| page.refreshed.get()), 1);
    press(cx, "tab");
    press(cx, "pagedown");
    cx.run_until_parked();
    assert!(page.read_with(cx, |page, _| page.state.first_visible()) > 0);
}

#[gpui::test]
fn a_screen_reader_is_given_a_list_with_places(cx: &mut TestAppContext) {
    let (_, cx) = page(cx, 100);
    let nodes = tree(cx);
    assert_eq!(conformance::node(&nodes, "Mails")["role"], "List");
    assert!(nodes.iter().any(|node| node["role"] == "ListItem"));
    assert_eq!(conformance::node(&nodes, "Refresh")["role"], "Button");
}

#[gpui::test]
fn what_coasts_does_not_refresh(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, 100);
    let at = cx.debug_bounds("mails").unwrap().center();
    pan(cx, -100.0);
    // Down, with steps as long as after a late frame.
    coast(cx, at, point(px(0.0), px(300.0)));
    assert_eq!(page.read_with(cx, |page, _| page.refreshed.get()), 0);
}
