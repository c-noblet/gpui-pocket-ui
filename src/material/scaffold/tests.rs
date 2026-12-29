#![expect(clippy::arithmetic_side_effects, reason = "test positions")]

use super::*;
use crate::material::conformance;
use crate::test_support::{open, tap, tree};
use gpui::{Context, Edges, Render, TestAppContext};

struct Page {
    keyboard: f32,
    clicks: crate::test_support::Count,
}

fn part(id: &'static str, height: f32) -> impl IntoElement {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex_none()
        .h(px(height))
        .w(px(56.0))
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let insets = WindowInsets {
            safe_area: Edges {
                top: px(24.0),
                bottom: px(16.0),
                ..Default::default()
            },
            ime: Edges {
                bottom: px(self.keyboard),
                ..Default::default()
            },
            ..Default::default()
        };
        div().w(px(360.0)).h(px(600.0)).child(
            Scaffold::new("screen", "Inbox")
                .insets(insets)
                .top_bar(part("top", 64.0))
                .body(
                    div()
                        .id("content")
                        .debug_selector(|| "content".into())
                        .size_full()
                        .on_click(move |_, _, _| clicks.add()),
                )
                .floating(part("fab", 56.0))
                .snackbar(part("snack", 48.0))
                .bottom_bar(part("bottom", 80.0)),
        )
    }
}

fn page(cx: &mut TestAppContext, keyboard: f32) -> &mut gpui::VisualTestContext {
    open(cx, |_, _| Page {
        keyboard,
        clicks: Default::default(),
    })
    .1
}

#[gpui::test]
fn it_lays_the_parts_out_clear_of_the_insets(cx: &mut TestAppContext) {
    let window = page(cx, 0.0);
    let at = |visual: &mut gpui::VisualTestContext, id| visual.debug_bounds(id).unwrap();

    assert_eq!(at(window, "top").top(), px(24.0));
    assert_eq!(at(window, "bottom").bottom(), px(584.0));
    let body = at(window, "scaffold-body");
    assert_eq!(body.top(), at(window, "top").bottom());
    assert_eq!(body.bottom(), at(window, "bottom").top());
    let fab = at(window, "fab");
    assert_eq!(body.bottom() - fab.bottom(), px(16.0));
    assert_eq!(fab.right(), px(344.0));
    assert_eq!(fab.top() - at(window, "snack").bottom(), px(16.0));
}

#[gpui::test]
fn it_keeps_clear_of_the_keyboard(cx: &mut TestAppContext) {
    let cx = page(cx, 200.0);

    assert_eq!(cx.debug_bounds("bottom").unwrap().bottom(), px(400.0));
}

#[gpui::test]
fn the_body_is_named_and_what_floats_leaves_it_the_touches(cx: &mut TestAppContext) {
    let clicks = crate::test_support::Count::default();
    let (_, cx) = open(cx, |_, _| Page {
        keyboard: 0.0,
        clicks: clicks.clone(),
    });

    // The middle of the content is beside what floats.
    tap(cx, "content");
    assert_eq!(clicks.get(), 1);
    assert_eq!(conformance::node(&tree(cx), "Inbox")["role"], "Main");
}
