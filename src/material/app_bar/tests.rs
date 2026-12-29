use super::*;
use crate::icon::{ARROW_BACK, CLOSE, Icon};
use crate::material::conformance;
use crate::test_support::{Count, open, tap, tree};
use gpui::{Context, Render, TestAppContext};

const LONG: &str = "Enregistrer les modifications et fermer la fenêtre";

struct Page(Count);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.0.clone();
        div()
            .w(px(320.0))
            .child(
                TopAppBar::new("small", "Inbox")
                    .leading(
                        Button::icon("back", Icon::new(ARROW_BACK, "Back"))
                            .on_click(move |_, _, _| clicks.add()),
                    )
                    .action(Button::icon("close", Icon::new(CLOSE, "Close"))),
            )
            .child(TopAppBar::new("medium", "Medium").variant(TopAppBarVariant::Medium))
            .child(TopAppBar::new("large", LONG).variant(TopAppBarVariant::Large))
    }
}

#[gpui::test]
fn heights_and_buttons(cx: &mut TestAppContext) {
    let clicks = Count::default();
    let (_, cx) = open(cx, |_, _| Page(clicks.clone()));

    assert_eq!(cx.debug_bounds("small").unwrap().size.height, px(64.0));
    assert_eq!(cx.debug_bounds("medium").unwrap().size.height, px(112.0));
    assert!(cx.debug_bounds("large").unwrap().size.height >= px(152.0));
    let bar = cx.debug_bounds("small").unwrap();
    assert!(
        cx.debug_bounds("back").unwrap().left() < cx.debug_bounds("small-title").unwrap().left()
    );
    assert!(cx.debug_bounds("close").unwrap().right() <= bar.right());
    tap(cx, "back");
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn the_title_is_a_heading_that_wraps_and_grows(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Page(Count::default()));
    let small = cx.debug_bounds("large-title").unwrap();

    assert_eq!(conformance::node(&tree(cx), "Inbox")["role"], "Heading");
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();

    let large = cx.debug_bounds("large-title").unwrap();
    assert!(large.right() <= px(320.0), "{large:?}");
    assert!(large.size.height > small.size.height);
}
