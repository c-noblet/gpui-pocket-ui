#![expect(clippy::arithmetic_side_effects, reason = "test positions")]

use super::*;
use crate::material::button::Button;
use crate::material::conformance::node;
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{Count, press, swipe, tap, touch, touch_tap, tree};
use gpui::{Pixels, Point, TestAppContext, TouchPhase, VisualTestContext, point};

#[gpui::test]
fn it_is_an_overlay(cx: &mut TestAppContext) {
    overlay::check(
        cx,
        Rules::anchored("Dialog"),
        |state, _, clicks, dismiss| {
            let first = clicks.clone();
            BottomSheet::new(state, "Share", "Close", move |e, w, app| dismiss(e, w, app))
                .child(Button::new("copy", "Copy the link").on_click(move |_, _, _| first.add()))
                .child(div().child("A long explanation of what sharing does. ".repeat(4)))
                .into()
        },
    );
}

fn sheet(cx: &mut TestAppContext) -> (Count, &mut VisualTestContext) {
    overlay::show(cx, |state, _, clicks, dismiss| {
        BottomSheet::new(state, "Share", "Close", move |e, w, app| {
            clicks.add();
            dismiss(e, w, app);
        })
        .into()
    })
}

#[gpui::test]
fn the_handle_closes_it_by_tap(cx: &mut TestAppContext) {
    let (closed, cx) = sheet(cx);
    let handle = cx.debug_bounds("sheet-handle").unwrap();
    assert!(handle.size.width >= px(48.0) && handle.size.height >= px(48.0));
    assert_eq!(node(&tree(cx), "Close")["role"], "Button");

    tap(cx, "sheet-handle");

    assert_eq!(closed.get(), 1);
}

#[gpui::test]
fn the_handle_closes_it_by_finger_tap(cx: &mut TestAppContext) {
    let (closed, cx) = sheet(cx);
    touch_tap(cx, "sheet-handle");
    assert_eq!(closed.get(), 1);
}

#[gpui::test]
fn only_a_swipe_down_on_the_handle_closes_it(cx: &mut TestAppContext) {
    let (closed, cx) = sheet(cx);
    let at = cx.debug_bounds("sheet-handle").unwrap().center();

    swipe(cx, at, px(-100.0));
    swipe(cx, at, px(30.0));
    assert_eq!(closed.get(), 0);

    swipe(cx, at, px(100.0));
    assert_eq!(closed.get(), 1);
}

type Expanded = std::rc::Rc<std::cell::Cell<bool>>;

fn tall(cx: &mut TestAppContext) -> (Expanded, Count, &mut VisualTestContext) {
    let expanded = Expanded::default();
    let kept = expanded.clone();
    let (closed, cx) = overlay::show(cx, move |state, _, clicks, dismiss| {
        let kept = kept.clone();
        BottomSheet::new(state, "Share", "Close", move |e, w, app| {
            clicks.add();
            dismiss(e, w, app);
        })
        .expandable(
            kept.get(),
            "Show more",
            "Show less",
            move |to, window, _| {
                kept.set(*to);
                window.refresh();
            },
        )
        .child(div().h(px(900.0)))
        .into()
    });
    (expanded, closed, cx)
}

fn height(cx: &mut VisualTestContext) -> Pixels {
    cx.run_until_parked();
    cx.debug_bounds("sheet").unwrap().size.height
}

fn handle(cx: &mut VisualTestContext) -> Point<Pixels> {
    cx.run_until_parked();
    cx.debug_bounds("sheet-handle").unwrap().center()
}

#[gpui::test]
fn it_opens_partly_then_full_and_back(cx: &mut TestAppContext) {
    let (expanded, closed, cx) = tall(cx);
    assert_eq!(height(cx), px(320.0));
    assert_eq!(node(&tree(cx), "Show more")["role"], "Button");

    let at = handle(cx);
    swipe(cx, at, px(-100.0));
    assert!(expanded.get());
    assert_eq!(height(cx), px(640.0));

    let full = handle(cx);
    swipe(cx, full, px(100.0));
    assert!(!expanded.get());
    assert_eq!(closed.get(), 0);

    let again = handle(cx);
    swipe(cx, again, px(100.0));
    assert_eq!(closed.get(), 1);
}

#[gpui::test]
fn a_tap_and_a_key_show_the_rest(cx: &mut TestAppContext) {
    let (expanded, closed, cx) = tall(cx);
    touch_tap(cx, "sheet-handle");
    assert!(expanded.get());
    cx.run_until_parked();
    press(cx, "tab");
    press(cx, "enter");
    assert!(!expanded.get());
    assert_eq!(closed.get(), 0);
}

#[gpui::test]
fn it_follows_the_finger(cx: &mut TestAppContext) {
    let (expanded, _, cx) = tall(cx);
    let at = handle(cx);
    touch(cx, TouchPhase::Started, at);
    touch(cx, TouchPhase::Moved, at - point(px(0.0), px(40.0)));
    assert_eq!(height(cx), px(360.0));
    touch(cx, TouchPhase::Moved, at + point(px(0.0), px(30.0)));
    assert_eq!(height(cx), px(290.0));
    touch(cx, TouchPhase::Ended, at + point(px(0.0), px(30.0)));
    assert_eq!(height(cx), px(320.0));
    assert!(!expanded.get());
}
