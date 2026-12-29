use super::*;
use crate::material::button::Button;
use crate::material::conformance::node;
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{Count, swipe, tap, touch_tap, tree};
use gpui::{TestAppContext, VisualTestContext};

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
