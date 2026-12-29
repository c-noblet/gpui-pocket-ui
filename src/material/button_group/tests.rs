use gpui::{Context, Render, TestAppContext};

use super::*;
use crate::material::conformance::node;
use crate::test_support::{Count, open, press, swipe, tap, tree};

struct Page(Count, Count);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (main, more) = (self.0.clone(), self.1.clone());
        div()
            .w(px(360.0))
            .flex()
            .flex_col()
            .items_start()
            .child(
                SplitButton::new("send", "Send", "More ways to send")
                    .on_click(move |_, _, _| main.add())
                    .on_more(move |_, _, _| more.add()),
            )
            .child(
                ButtonGroup::new("format", "Format")
                    .button(Button::new("bold", "Bold"))
                    .button(Button::new("italic", "Italic")),
            )
    }
}

#[gpui::test]
fn each_half_has_its_target_and_its_action(cx: &mut TestAppContext) {
    let (main, more) = (Count::default(), Count::default());
    let (seen_main, seen_more) = (main.clone(), more.clone());
    let (_, cx) = open(cx, |_, _| Page(main, more));

    let (first, second) = (
        cx.debug_bounds("send").unwrap(),
        cx.debug_bounds("send-more").unwrap(),
    );
    assert!(second.size.width >= px(48.0) && second.size.height >= px(48.0));
    assert!(second.left() <= first.right() && second.left() > first.center().x);
    assert_eq!(first.size.height, second.size.height);
    tap(cx, "send-more");
    assert_eq!((seen_main.get(), seen_more.get()), (0, 1));
    tap(cx, "send");
    assert_eq!((seen_main.get(), seen_more.get()), (1, 1));

    let nodes = tree(cx);
    node(&nodes, "More ways to send");
    assert_eq!(node(&nodes, "Format")["role"], "Group");
}

#[gpui::test]
fn a_swipe_clicks_nothing_and_the_keys_reach_both_halves(cx: &mut TestAppContext) {
    let (main, more) = (Count::default(), Count::default());
    let (seen_main, seen_more) = (main.clone(), more.clone());
    let (_, cx) = open(cx, |_, _| Page(main, more));
    for id in ["send", "send-more"] {
        let at = cx.debug_bounds(id).unwrap().center();
        swipe(cx, at, px(-90.0));
        swipe(cx, at, px(90.0));
    }
    assert_eq!((seen_main.get(), seen_more.get()), (0, 0));

    press(cx, "tab");
    press(cx, "enter");
    press(cx, "tab");
    press(cx, "space");
    assert_eq!((seen_main.get(), seen_more.get()), (1, 1));
}

struct Narrow;

impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(240.0))
            .flex()
            .flex_col()
            .items_start()
            .child(SplitButton::new(
                "long",
                "Enregistrer les modifications et fermer",
                "More",
            ))
    }
}

#[gpui::test]
fn a_long_label_wraps_and_both_halves_stay_inside(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Narrow);
    let small = cx.debug_bounds("long").unwrap();
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();

    let large = cx.debug_bounds("long").unwrap();
    assert!(large.size.height > small.size.height);
    assert!(cx.debug_bounds("long-more").unwrap().right() <= px(240.0));
}
