#![expect(clippy::arithmetic_side_effects, reason = "test positions")]

use gpui::{
    Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::*;
use crate::a11y::probe;
use crate::material::conformance;
use crate::material::list_tile::ListTile;
use crate::test_support::{Count, coast, drag, open, press, tap, touch, tree};

struct Page {
    archived: Count,
    deleted: Count,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (archived, deleted) = (self.archived.clone(), self.deleted.clone());
        let row = SwipeRow::new("mail", "Actions for Lunch", ListTile::new("tile", "Lunch"))
            .start_action(SwipeAction::new(
                "archive",
                "Archive",
                icon::CHECK,
                move |_, _, _| archived.add(),
            ))
            .end_action(
                SwipeAction::new("delete", "Delete", icon::CLOSE, move |_, _, _| {
                    deleted.add()
                })
                .destructive(),
            );
        div()
            .id("page")
            .w(px(360.0))
            .h(px(300.0))
            .overflow_y_scroll()
            .child(row)
            .child(div().h(px(900.0)))
    }
}

fn page(cx: &mut TestAppContext) -> (Count, Count, &mut VisualTestContext) {
    let (archived, deleted) = (Count::default(), Count::default());
    let (_, cx) = open(cx, |_, _| Page {
        archived: archived.clone(),
        deleted: deleted.clone(),
    });
    (archived, deleted, cx)
}

fn pan(cx: &mut VisualTestContext, x: f32, y: f32) {
    let from = cx.debug_bounds("tile").unwrap().center();
    drag(cx, from, point(px(x), px(y)));
    cx.run_until_parked();
}

#[gpui::test]
fn a_swipe_runs_the_action_of_its_side(cx: &mut TestAppContext) {
    let (archived, deleted, cx) = page(cx);
    pan(cx, 40.0, 0.0);
    assert_eq!((archived.get(), deleted.get()), (0, 0), "too short");
    pan(cx, 120.0, 0.0);
    assert_eq!((archived.get(), deleted.get()), (1, 0));
    pan(cx, -120.0, 0.0);
    assert_eq!((archived.get(), deleted.get()), (1, 1));
}

#[gpui::test]
fn the_row_follows_the_finger_and_goes_back(cx: &mut TestAppContext) {
    let (_, _, cx) = page(cx);
    let rest = cx.debug_bounds("mail-front").unwrap();
    let from = cx.debug_bounds("tile").unwrap().center();
    crate::test_support::touch(cx, gpui::TouchPhase::Started, from);
    let to = from + point(px(100.0), px(0.0));
    crate::test_support::touch(cx, gpui::TouchPhase::Moved, to);
    cx.run_until_parked();
    let moved = cx.debug_bounds("mail-front").unwrap();
    assert_eq!(moved.left() - rest.left(), px(100.0));
    assert!(cx.debug_bounds("archive-behind").is_some());
    crate::test_support::touch(cx, gpui::TouchPhase::Ended, to);
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("mail-front").unwrap(), rest);
    assert!(cx.debug_bounds("archive-behind").is_none());
}

#[gpui::test]
fn a_vertical_swipe_scrolls_the_page_and_runs_nothing(cx: &mut TestAppContext) {
    let (archived, deleted, cx) = page(cx);
    let before = cx.debug_bounds("mail").unwrap().top();
    pan(cx, 30.0, -100.0);
    assert!(cx.debug_bounds("mail").unwrap().top() < before);
    assert_eq!((archived.get(), deleted.get()), (0, 0));
}

#[gpui::test]
fn a_sideways_swipe_does_not_scroll_the_page(cx: &mut TestAppContext) {
    let (_, _, cx) = page(cx);
    let before = cx.debug_bounds("mail").unwrap().top();
    pan(cx, -200.0, -30.0);
    assert_eq!(cx.debug_bounds("mail").unwrap().top(), before);
}

#[gpui::test]
fn the_button_gives_the_same_actions_to_keyboard_and_reader(cx: &mut TestAppContext) {
    let (archived, deleted, cx) = page(cx);
    assert!(cx.debug_bounds("archive").is_none());
    // The tile has no action, so the button is the only stop.
    press(cx, "tab");
    press(cx, "enter");
    cx.run_until_parked();
    let nodes = tree(cx);
    assert_eq!(
        conformance::node(&nodes, "Actions for Lunch")["role"],
        "Button"
    );
    assert_eq!(conformance::node(&nodes, "Delete")["role"], "Button");
    tap(cx, "archive");
    cx.run_until_parked();
    assert_eq!((archived.get(), deleted.get()), (1, 0));
    assert!(cx.debug_bounds("archive").is_none(), "closed again");
}

struct Bare {
    deleted: Count,
}

impl Render for Bare {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let deleted = self.deleted.clone();
        let content = ListTile::new("tile", "Lunch with a name that takes several lines");
        let row = SwipeRow::new("mail", "Actions for Lunch", content)
            .hide_actions_button()
            .start_action(SwipeAction::new(
                "archive",
                "Archive",
                icon::CHECK,
                |_, _, _| {},
            ))
            .end_action(SwipeAction::new(
                "delete",
                "Delete",
                icon::CLOSE,
                move |_, _, _| deleted.add(),
            ));
        div().w(px(280.0)).child(row)
    }
}

#[gpui::test]
fn without_its_button_the_row_keeps_the_swipes_and_the_reader(cx: &mut TestAppContext) {
    let deleted = Count::default();
    let (_, cx) = open(cx, |_, _| Bare {
        deleted: deleted.clone(),
    });
    for rem in [16.0, 32.0] {
        cx.update(|window, _| {
            window.set_rem_size(px(rem));
            window.refresh();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("mail-more").is_none());
        let tile = cx.debug_bounds("tile").unwrap();
        assert_eq!(tile.size.width, px(280.0), "the room of the button");
        assert!(cx.debug_bounds("mail").unwrap().right() <= px(280.0));
    }

    let nodes = tree(cx);
    for label in ["Actions for Lunch, Archive", "Actions for Lunch, Delete"] {
        let node = conformance::node(&nodes, label);
        assert_eq!(node["role"], "Button");
        assert!(node["on_action"].to_string().contains("Click"), "{node}");
    }
    assert!(
        nodes
            .iter()
            .all(|node| node["label"] != "Actions for Lunch")
    );
    press(cx, "tab");
    press(cx, "enter");
    cx.run_until_parked();
    assert!(cx.debug_bounds("delete").is_none(), "no strip");

    pan(cx, -120.0, 0.0);
    assert_eq!(deleted.get(), 1);
}

struct Tiled {
    archived: Count,
    deleted: Count,
    disabled: bool,
}

impl Render for Tiled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (archived, deleted) = (self.archived.clone(), self.deleted.clone());
        let tile = ListTile::new("tile", "Lunch")
            .disabled(self.disabled)
            .on_click(|_, _, _| {});
        let row = SwipeRow::tile("mail", "Actions for Lunch", tile)
            .hide_actions_button()
            .start_action(SwipeAction::new(
                "archive",
                "Archive",
                icon::CHECK,
                move |_, _, _| archived.add(),
            ))
            .end_action(SwipeAction::new(
                "delete",
                "Delete",
                icon::CLOSE,
                move |_, _, _| deleted.add(),
            ));
        div().w(px(360.0)).child(row)
    }
}

fn tiled(cx: &mut TestAppContext, disabled: bool) -> (Count, Count, &mut VisualTestContext) {
    let (archived, deleted) = (Count::default(), Count::default());
    let (_, cx) = open(cx, |_, _| Tiled {
        archived: archived.clone(),
        deleted: deleted.clone(),
        disabled,
    });
    (archived, deleted, cx)
}

#[gpui::test]
fn on_android_the_actions_are_on_the_node_of_the_tile(cx: &mut TestAppContext) {
    let _android = probe::android();
    let (archived, deleted, cx) = tiled(cx, false);

    let nodes = tree(cx);

    let tile = conformance::node(&nodes, "Lunch");
    let actions = tile["on_action"].to_string();
    assert!(actions.contains("CustomAction"), "{actions}");
    assert!(
        nodes.iter().all(|node| node["label"]
            .as_str()
            .is_none_or(|label| !label.starts_with("Actions for"))),
        "no node beside the tile"
    );
    let declared = probe::declared("Lunch").unwrap().actions;
    let labels: Vec<_> = declared.iter().map(|(label, _)| label.as_ref()).collect();
    assert_eq!(labels, ["Archive", "Delete"]);
    for (_, run) in declared {
        cx.update(|window, cx| run(&ClickEvent::default(), window, cx));
    }
    assert_eq!((archived.get(), deleted.get()), (1, 1));
}

#[gpui::test]
fn a_disabled_tile_and_other_platforms_keep_the_separate_buttons(cx: &mut TestAppContext) {
    for (android, disabled) in [(true, true), (false, false)] {
        let _android = android.then(probe::android);
        let (_, _, cx) = tiled(cx, disabled);

        let nodes = tree(cx);

        for label in ["Actions for Lunch, Archive", "Actions for Lunch, Delete"] {
            assert_eq!(conformance::node(&nodes, label)["role"], "Button");
        }
        let tile = conformance::node(&nodes, "Lunch");
        assert!(!tile["on_action"].to_string().contains("CustomAction"));
    }
}

/// Rows whose action takes them out of the list: the next one moves up to their place.
struct Mail {
    rows: Vec<&'static str>,
}

impl Render for Mail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows.iter().map(|&name| {
            let delete = cx.listener(move |mail: &mut Mail, _, _, cx| {
                mail.rows.retain(|row| *row != name);
                cx.notify();
            });
            SwipeRow::new(
                name,
                format!("Actions for {name}"),
                ListTile::new(SharedString::from(format!("{name}-tile")), name),
            )
            .end_action(SwipeAction::new(
                SharedString::from(format!("{name}-delete")),
                "Delete",
                icon::CLOSE,
                delete,
            ))
        });
        div().w(px(360.0)).children(rows)
    }
}

const LEFT: f32 = -120.0;

fn mail(cx: &mut TestAppContext) -> (gpui::Entity<Mail>, &mut VisualTestContext) {
    open(cx, |_, _| Mail {
        rows: vec!["one", "two", "three", "four"],
    })
}

#[gpui::test]
fn a_swipe_that_coasts_deletes_one_row(cx: &mut TestAppContext) {
    let (list, cx) = mail(cx);
    let at = cx.debug_bounds("one").unwrap().center();

    drag(cx, at, point(px(LEFT), px(0.0)));
    cx.run_until_parked();
    coast(cx, at, point(px(LEFT), px(0.0)));

    list.read_with(cx, |list, _| {
        assert_eq!(list.rows, ["two", "three", "four"])
    });
}

/// Two swipes at the same place, the second one before the first stops coasting.
fn two_swipes(cx: &mut TestAppContext, guarded: bool) {
    let (list, cx) = mail(cx);
    let at = cx.debug_bounds("one").unwrap().center();
    let left = point(px(LEFT), px(0.0));

    drag(cx, at, left);
    cx.run_until_parked();
    if guarded {
        touch(cx, gpui::TouchPhase::Started, at);
        touch(cx, gpui::TouchPhase::Cancelled, at);
    }
    drag(cx, at, left);
    cx.run_until_parked();
    coast(cx, at, left);

    list.read_with(cx, |list, _| assert_eq!(list.rows, ["three", "four"]));
}

#[gpui::test]
fn two_quick_swipes_delete_two_rows(cx: &mut TestAppContext) {
    two_swipes(cx, false);
}

/// `gpui-pocket` stops what coasts with a contact it cancels, before the finger's own.
#[gpui::test]
fn two_quick_swipes_delete_two_rows_with_gpui_pocket(cx: &mut TestAppContext) {
    two_swipes(cx, true);
}
