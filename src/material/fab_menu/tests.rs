use gpui::{Context, Render, TestAppContext, size};

use super::*;
use crate::icon::{ADD, Icon};
use crate::material::conformance::node;
use crate::material::fab::Fab;
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::overlay::OverlayHost;
use crate::test_support::{open, press, tap, tree};

#[gpui::test]
fn it_is_an_overlay(cx: &mut TestAppContext) {
    overlay::check(
        cx,
        Rules::anchored("Menu"),
        |state, anchor, clicks, dismiss| {
            let first = clicks.clone();
            FabMenu::new(state, anchor, "Add", "Close", move |e, w, app| {
                dismiss(e, w, app);
            })
            .item(FabMenuItem::new("note", ADD, "Note").on_click(move |_, _, _| first.add()))
            .item(FabMenuItem::new(
                "long",
                ADD,
                "A very long name of something to add to the page",
            ))
            .into()
        },
    );
}

struct Page {
    state: OverlayState,
    anchor: AnchorState,
    added: usize,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fab = Fab::new("add", Icon::new(ADD, "Add")).on_click(cx.listener(
            |page: &mut Page, _, window, cx| {
                page.state.open(window, cx);
                cx.notify();
            },
        ));
        let menu = FabMenu::new(
            &self.state,
            &self.anchor,
            "Add to the page",
            "Close",
            cx.listener(|page: &mut Page, _, window, cx| {
                page.state.close(window, cx);
                cx.notify();
            }),
        )
        .item(FabMenuItem::new("note", ADD, "Note").on_click(cx.listener(
            |page, _, window, cx| {
                page.added = page.added.saturating_add(1);
                page.state.close(window, cx);
                cx.notify();
            },
        )));
        let page = div()
            .size_full()
            .flex()
            .justify_end()
            .items_end()
            .p(px(16.0))
            .child(self.anchor.wrap(fab));
        OverlayHost::new(page).overlay(menu)
    }
}

#[gpui::test]
fn it_opens_over_the_button_and_closes_there(cx: &mut TestAppContext) {
    let (page, cx) = open(cx, |_, cx| Page {
        state: OverlayState::new(cx),
        anchor: AnchorState::new(),
        added: 0,
    });
    cx.simulate_resize(size(px(360.0), px(640.0)));
    cx.run_until_parked();
    let fab = cx.debug_bounds("add").unwrap();

    tap(cx, "add");
    cx.run_until_parked();
    let close = cx.debug_bounds("fab-menu-close").unwrap();
    assert_eq!(close.bottom(), fab.bottom());
    assert_eq!(close.right(), fab.right());
    assert!(cx.debug_bounds("note").unwrap().bottom() <= close.top());
    let nodes = tree(cx);
    assert_eq!(node(&nodes, "Note")["role"], "MenuItem");
    node(&nodes, "Close");

    tap(cx, "fab-menu-close");
    cx.run_until_parked();
    assert!(!page.read_with(cx, |page, _| page.state.is_open()));

    tap(cx, "add");
    cx.run_until_parked();
    press(cx, "tab");
    press(cx, "enter");
    cx.run_until_parked();
    page.read_with(cx, |page, _| {
        assert_eq!(page.added, 1);
        assert!(!page.state.is_open());
    });
}
