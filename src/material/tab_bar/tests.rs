use super::*;
use crate::icon::CHECK;
use crate::material::conformance;
use crate::test_support::{Count, open, press, tree};
use gpui::{Context, Render, TestAppContext};

fn bar_of(id: &'static str) -> &'static str {
    match id {
        "one" => "bar-one",
        "off" => "bar-off",
        "two" => "bar-two",
        _ => "bar-long",
    }
}

#[gpui::test]
fn a_tab_follows_the_control_rules(cx: &mut TestAppContext) {
    conformance::check(
        cx,
        "Tab",
        |id| id,
        |id, label, disabled, clicks| {
            TabBar::new(bar_of(id), "Sections")
                .tab(
                    Tab::new(id, label)
                        .disabled(disabled)
                        .on_click(move |_, _, _| clicks.add()),
                )
                .into_any_element()
        },
    );
}

struct Page {
    second: Count,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.second.clone();
        div()
            .w(px(360.0))
            .child(
                TabBar::new("bar", "Sections")
                    .tab(Tab::new("first", "First").selected(true))
                    .tab(
                        Tab::new("second", "Second")
                            .badge("3")
                            .on_click(move |_, _, _| clicks.add()),
                    ),
            )
            .child(TabBar::new("icons", "Icons").tab(Tab::new("done", "Done").icon(CHECK)))
    }
}

#[gpui::test]
fn tabs_share_the_width_and_say_which_is_shown(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Page {
        second: Count::default(),
    });

    let first = cx.debug_bounds("first").unwrap().size;
    assert_eq!(first, cx.debug_bounds("second").unwrap().size);
    assert_eq!(first.height, px(48.0));
    assert_eq!(cx.debug_bounds("done").unwrap().size.height, px(72.0));
    let nodes = tree(cx);
    assert_eq!(conformance::node(&nodes, "Sections")["role"], "TabList");
    assert_eq!(conformance::node(&nodes, "First")["selected"], true);
    assert_eq!(conformance::node(&nodes, "Second, 3")["selected"], false);
}

#[gpui::test]
fn arrows_move_between_tabs_and_stay_in_the_bar(cx: &mut TestAppContext) {
    let second = Count::default();
    let (_, cx) = open(cx, |_, _| Page {
        second: second.clone(),
    });

    press(cx, "tab");
    press(cx, "right");
    press(cx, "right");
    press(cx, "enter");
    assert_eq!(second.get(), 1);
    press(cx, "left");
    press(cx, "left");
    press(cx, "right");
    press(cx, "enter");
    assert_eq!(second.get(), 2);
}

struct Narrow;

impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(240.0)).child(
            TabBar::new("bar", "Sections")
                .tab(Tab::new("first", "Participants"))
                .tab(Tab::new("second", "Documents of the trip"))
                .tab(Tab::new("third", "Expenses").badge("12")),
        )
    }
}

#[gpui::test]
fn a_large_text_scrolls_the_bar_instead_of_cutting_words(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Narrow);
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();

    let word =
        cx.update(|window, _| widest_word("Participants", LABEL.0, FontWeight::NORMAL, window));
    let first = cx.debug_bounds("first").unwrap();
    assert!(first.size.width >= word, "{first:?}");
    assert!(cx.debug_bounds("third").unwrap().right() > px(240.0));
    assert!(cx.debug_bounds("bar").unwrap().right() <= px(240.0));
}
