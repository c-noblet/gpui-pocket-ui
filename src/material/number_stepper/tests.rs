use gpui::{Context, Render, TestAppContext};

use super::*;
use crate::material::conformance::node;
use crate::test_support::{open, press, swipe, tap, tree};

struct Page(i64);

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        NumberStepper::new("guests", "Guests", ["One less", "One more"])
            .bounds(1, 3)
            .value(self.0)
            .on_change(cx.listener(|page, to, _, cx| {
                page.0 = *to;
                cx.notify();
            }))
    }
}

#[gpui::test]
fn the_buttons_stop_at_the_bounds(cx: &mut TestAppContext) {
    let (page, cx) = open(cx, |_, _| Page(1));
    let value = |app: &mut gpui::VisualTestContext| page.read_with(app, |page, _| page.0);
    for id in ["guests-less", "guests-more", "guests"] {
        let size = cx.debug_bounds(id).unwrap().size;
        assert!(size.width >= px(48.0) && size.height >= px(48.0), "{id}");
    }

    tap(cx, "guests-less");
    assert_eq!(value(cx), 1);
    for _ in 0..3 {
        tap(cx, "guests-more");
        cx.run_until_parked();
    }
    assert_eq!(value(cx), 3);
    tap(cx, "guests-less");
    assert_eq!(value(cx), 2);
    // A swipe over the number scrolls the page; it changes nothing.
    let at = cx.debug_bounds("guests").unwrap().center();
    swipe(cx, at, px(-120.0));
    swipe(cx, at, px(120.0));
    assert_eq!(value(cx), 2);
}

#[gpui::test]
fn it_is_adjustable_by_keys_and_spoken(cx: &mut TestAppContext) {
    let (page, cx) = open(cx, |_, _| Page(2));

    // At 2 both buttons are on: the number is the second stop.
    press(cx, "tab");
    press(cx, "tab");
    for (key, expected) in [("up", 3), ("up", 3), ("left", 2), ("home", 1), ("end", 3)] {
        press(cx, key);
        cx.run_until_parked();
        assert_eq!(page.read_with(cx, |page, _| page.0), expected, "{key}");
    }

    let nodes = tree(cx);
    let number = node(&nodes, "Guests");
    assert_eq!(number["role"], "SpinButton");
    assert_eq!(number["value"], "3");
    assert!(
        number["on_action"].to_string().contains("Increment"),
        "{number}"
    );
}
