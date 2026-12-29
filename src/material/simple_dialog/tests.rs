use super::*;
use crate::material::conformance::{check, node};
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{press, tap, tree};
use gpui::TestAppContext;

#[gpui::test]
fn a_choice_is_a_pressable(cx: &mut TestAppContext) {
    check(
        cx,
        "Button",
        |id| id,
        |id, label, disabled, clicks| {
            DialogOption::new(id, label)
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
        Rules::anchored("Dialog"),
        |state, _, clicks, dismiss| {
            let first = clicks.clone();
            SimpleDialog::new(state, "Account", move |e, w, app| dismiss(e, w, app))
                .item(DialogOption::new("work", "Work").on_click(move |_, _, _| first.add()))
                .item(DialogOption::new(
                    "home",
                    "A personal account with a very long name",
                ))
                .into()
        },
    );
}

#[gpui::test]
fn a_choice_is_taken_and_the_current_one_is_spoken(cx: &mut TestAppContext) {
    let (clicks, cx) = overlay::show(cx, |state, _, clicks, dismiss| {
        let first = clicks.clone();
        SimpleDialog::new(state, "Account", move |e, w, app| dismiss(e, w, app))
            .item(
                DialogOption::new("work", "Work")
                    .selected(true)
                    .on_click(move |_, _, _| first.add()),
            )
            .item(DialogOption::new("home", "Home").selected(false))
            .into()
    });

    tap(cx, "work");
    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(clicks.get(), 2);

    let nodes = tree(cx);
    assert_eq!(node(&nodes, "Work")["selected"], true);
    assert_eq!(node(&nodes, "Home")["selected"], false);
    assert_eq!(node(&nodes, "Account")["role"], "Dialog");
}
