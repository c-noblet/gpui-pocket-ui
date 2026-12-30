use super::*;
use crate::a11y::probe;
use crate::material::conformance;
use crate::test_support::{Count, open, tree};
use gpui::{Context, Render, TestAppContext};

#[gpui::test]
fn a_pressed_tile_follows_the_control_rules(cx: &mut TestAppContext) {
    conformance::check(
        cx,
        "Button",
        |id| id,
        |id, label, disabled, clicks| {
            ListTile::new(id, label)
                .disabled(disabled)
                .on_click(move |_, _, _| clicks.add())
                .into_any_element()
        },
    );
}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(320.0))
            .flex()
            .flex_col()
            .child(ListTile::new("one", "One"))
            .child(ListTile::new("two", "Two").supporting("Under"))
            .child(
                ListTile::new("three", "Three")
                    .overline("Over")
                    .supporting("Under")
                    .trailing_text("10:24")
                    .selected(true),
            )
            .child(ListTile::new("off", "Off").disabled(true))
    }
}

#[gpui::test]
fn heights_follow_the_number_of_texts(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Page);

    for (id, height) in [("one", 56.0), ("two", 72.0), ("three", 88.0)] {
        let size = cx.debug_bounds(id).unwrap().size;
        assert_eq!(size.width, px(320.0), "{id}");
        assert!(size.height >= px(height), "{id}: {size:?}");
    }
    assert_eq!(cx.debug_bounds("one").unwrap().size.height, px(56.0));
}

#[gpui::test]
fn a_still_tile_is_one_list_item_with_all_its_texts(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Page);

    let nodes = tree(cx);

    let three = conformance::node(&nodes, "Over, Three, Under, 10:24");
    assert_eq!(three["role"], "ListItem");
    assert_eq!(three["selected"], true);
    assert!(!three["on_action"].to_string().contains("Click"));
}

struct Acting {
    pinned: Count,
}

impl Render for Acting {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let pinned = self.pinned.clone();
        div().w(px(320.0)).child(
            ListTile::new("mail", "Lunch")
                .on_click(|_, _, _| {})
                .action("Pin", move |_, _, _| pinned.add()),
        )
    }
}

#[gpui::test]
fn a_named_action_is_on_the_node_on_android_and_a_button_elsewhere(cx: &mut TestAppContext) {
    for android in [true, false] {
        let _android = android.then(probe::android);
        let (_, cx) = open(cx, |_, _| Acting {
            pinned: Count::default(),
        });

        let nodes = tree(cx);

        let tile = conformance::node(&nodes, "Lunch")["on_action"].to_string();
        assert_eq!(tile.contains("CustomAction"), android, "{tile}");
        let apart = nodes.iter().any(|node| node["label"] == "Lunch, Pin");
        assert_eq!(apart, !android);
    }
}

#[test]
fn only_a_resting_tile_takes_the_icon_role() {
    let c = Colors::light();
    let role: fn(&Colors) -> gpui::Hsla = |colors| colors.tertiary;
    assert_eq!(icons(false, false, role, &c), c.tertiary);
    assert_eq!(icons(true, false, role, &c), c.on_secondary_container);
    assert_ne!(icons(false, true, role, &c), c.tertiary);
}
