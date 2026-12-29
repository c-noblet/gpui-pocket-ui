#![expect(clippy::arithmetic_side_effects, reason = "test positions")]

use super::*;
use crate::material::conformance::{check, node};
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{open, tap, touch, tree};
use gpui::{Context, TestAppContext, TouchPhase, point};

#[gpui::test]
fn a_destination_is_a_pressable(cx: &mut TestAppContext) {
    let one = check(
        cx,
        "Button",
        |id| id,
        |id, label, disabled, clicks| {
            DrawerItem::new(id, label)
                .disabled(disabled)
                .on_click(move |_, _, _| clicks.add())
                .into_any_element()
        },
    );
    assert_eq!(one["selected"], false);
}

fn drawer() -> NavigationDrawer {
    NavigationDrawer::new("mail", "Mail")
        .headline("Folders")
        .item(DrawerItem::new("inbox", "Inbox").selected(true).badge("24"))
        .divider()
        .item(DrawerItem::new(
            "sent",
            "Sent messages of the last twelve months",
        ))
}

#[gpui::test]
fn modal_it_is_an_overlay(cx: &mut TestAppContext) {
    overlay::check(cx, Rules::anchored("Dialog"), |state, _, _, dismiss| {
        drawer().modal(state, move |e, w, app| dismiss(e, w, app))
    });
}

struct Standing;

impl Render for Standing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().w(px(600.0)).h(px(400.0)).child(drawer())
    }
}

#[gpui::test]
fn standing_it_is_named_and_says_where_the_app_is(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Standing);

    let nodes = tree(cx);
    assert_eq!(node(&nodes, "Mail")["role"], "Navigation");
    assert_eq!(node(&nodes, "Inbox, 24")["selected"], true);
    let bounds = cx.debug_bounds("drawer").unwrap();
    assert_eq!(bounds.size.width, px(360.0));
    tap(cx, "inbox");
}

#[gpui::test]
fn a_swipe_towards_its_edge_closes_a_modal_one(cx: &mut TestAppContext) {
    let (closed, cx) = overlay::show(cx, |state, _, clicks, dismiss| {
        drawer().modal(state, move |e, w, app| {
            clicks.add();
            dismiss(e, w, app);
        })
    });
    let at = cx.debug_bounds("inbox").unwrap().center();

    // Up and down, and away from the edge: it stays.
    crate::test_support::swipe(cx, at, px(-200.0));
    crate::test_support::drag(cx, at, point(px(150.0), px(0.0)));
    assert_eq!(closed.get(), 0);

    touch(cx, TouchPhase::Started, at);
    touch(cx, TouchPhase::Moved, at - point(px(60.0), px(0.0)));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("drawer").unwrap().left(), px(-60.0));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    touch(cx, TouchPhase::Ended, at - point(px(60.0), px(0.0)));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("drawer").unwrap().left(), px(0.0));
    assert_eq!(closed.get(), 0);

    crate::test_support::drag(cx, at, point(px(-200.0), px(0.0)));
    assert_eq!(closed.get(), 1);
}
