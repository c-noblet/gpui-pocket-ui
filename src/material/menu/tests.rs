use super::*;
use crate::material::conformance::{check, node};
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{press, tap, tree};
use gpui::TestAppContext;

#[gpui::test]
fn an_item_is_a_pressable(cx: &mut TestAppContext) {
    check(
        cx,
        "MenuItem",
        |id| id,
        |id, label, disabled, clicks| {
            MenuItem::new(id, label)
                .disabled(disabled)
                .on_click(move |_, _, _| clicks.add())
                .into_any_element()
        },
    );
}

#[gpui::test]
fn it_is_an_overlay(cx: &mut TestAppContext) {
    overlay::check(
        cx,
        Rules::anchored("Menu"),
        |state, anchor, clicks, dismiss| {
            let first = clicks.clone();
            Menu::new(state, anchor, "Edit", move |e, w, app| dismiss(e, w, app))
                .item(MenuItem::new("copy", "Copy").on_click(move |_, _, _| first.add()))
                .divider()
                .item(MenuItem::new(
                    "cut",
                    "Cut a very long selection of the whole page",
                ))
                .item(MenuItem::new("paste", "Paste").disabled(true))
                .into()
        },
    );
}

#[gpui::test]
fn arrows_move_between_items_and_state_is_spoken(cx: &mut TestAppContext) {
    let (clicks, cx) = overlay::show(cx, |state, anchor, clicks, dismiss| {
        let (first, second) = (clicks.clone(), clicks.clone());
        Menu::new(state, anchor, "Edit", move |e, w, app| dismiss(e, w, app))
            .item(
                MenuItem::new("copy", "Copy")
                    .trailing("Ctrl C")
                    .on_click(move |_, _, _| first.add()),
            )
            .item(
                MenuItem::new("wrap", "Wrap")
                    .checked(true)
                    .on_click(move |_, _, _| {
                        second.add();
                        second.add();
                    }),
            )
            .into()
    });

    press(cx, "down");
    press(cx, "enter");
    assert_eq!(clicks.get(), 1);
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(clicks.get(), 3);
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(clicks.get(), 4);
    tap(cx, "copy");
    assert_eq!(clicks.get(), 5);

    let nodes = tree(cx);
    node(&nodes, "Copy, Ctrl C");
    let wrap = node(&nodes, "Wrap");
    assert_eq!(wrap["role"], "MenuItemCheckBox");
    assert_eq!(wrap["toggled"], "True", "{wrap}");
}
