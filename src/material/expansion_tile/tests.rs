use super::*;
use crate::material::conformance;
use crate::test_support::{open, tap, tree};
use gpui::{Context, Render, TestAppContext};

#[gpui::test]
fn the_header_follows_the_control_rules(cx: &mut TestAppContext) {
    // The name carries the state, so the shared check looks for "One, collapsed".
    let clicks = crate::test_support::Count::default();
    let seen = clicks.clone();
    let (_, cx) = open(cx, |_, _| Three(clicks));

    conformance::targets_and_pointers(cx, &seen, |id| id);
}

struct Three(crate::test_support::Count);

impl Render for Three {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let item = |id: &'static str, disabled| {
            let clicks = self.0.clone();
            ExpansionTile::new(id, id)
                .disabled(disabled)
                .on_toggle(move |_, _, _| clicks.add())
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(item("one", false))
            .child(item("off", true))
            .child(item("two", false))
    }
}

struct Page {
    open: bool,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.0)).child(
            ExpansionTile::new("docs", "Documents")
                .expanded(self.open)
                .states("ouvert", "fermé")
                .on_toggle(cx.listener(|page, _, _, cx| {
                    page.open = !page.open;
                    cx.notify();
                }))
                .child(ListTile::new("report", "Report")),
        )
    }
}

#[gpui::test]
fn it_shows_its_content_and_says_its_state(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Page { open: false });
    assert!(cx.debug_bounds("report").is_none());
    assert_eq!(
        conformance::node(&tree(cx), "Documents, fermé")["role"],
        "Button"
    );

    tap(cx, "docs");
    cx.run_until_parked();

    assert!(cx.debug_bounds("report").is_some());
    conformance::node(&tree(cx), "Documents, ouvert");
}
