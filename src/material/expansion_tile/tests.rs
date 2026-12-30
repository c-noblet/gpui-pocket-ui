use super::*;
use crate::material::conformance;
use crate::test_support::{open, tap, tree};
use gpui::{Context, Render, TestAppContext};

#[gpui::test]
fn the_header_follows_the_control_rules(cx: &mut TestAppContext) {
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
            ExpansionTile::new(id, id, "expanded", "collapsed")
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
            ExpansionTile::new("docs", "Documents", "ouvert", "fermé")
                .expanded(self.open)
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

const LONG: &str = "Enregistrer les modifications et fermer la fenêtre";

struct Long {
    single_line: bool,
}

impl Render for Long {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(240.0)).child(
            ExpansionTile::new("long", LONG, "expanded", "collapsed")
                .on_toggle(|_, _, _| {})
                .when(self.single_line, |tile| tile.single_line()),
        )
    }
}

#[gpui::test]
fn a_long_headline_wraps_unless_it_is_kept_on_one_line(cx: &mut TestAppContext) {
    for (single_line, rem, wraps) in [
        (false, 16.0, true),
        (true, 16.0, false),
        (false, 32.0, true),
        (true, 32.0, false),
    ] {
        let (_, cx) = open(cx, |_, _| Long { single_line });
        cx.update(|window, _| {
            window.set_rem_size(px(rem));
            window.refresh();
        });
        cx.run_until_parked();

        let row = cx.debug_bounds("long").unwrap();
        let one_line = px((rem * 1.5 + 16.0).max(56.0));
        assert_eq!(row.size.height > one_line, wraps, "{rem} {row:?}");
        assert!(row.right() <= px(240.0), "{row:?}");
        // All of it is spoken.
        conformance::node(&tree(cx), &format!("{LONG}, collapsed"));
    }
}
