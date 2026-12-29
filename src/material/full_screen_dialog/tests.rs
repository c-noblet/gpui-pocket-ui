use super::*;
use crate::material::conformance::node;
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{tap, tree};
use gpui::TestAppContext;

#[gpui::test]
fn it_is_an_overlay(cx: &mut TestAppContext) {
    overlay::check(cx, Rules::full("Dialog"), |state, _, clicks, dismiss| {
        FullScreenDialog::new(
            state,
            "A new event with a long title",
            "Close",
            move |e, w, app| {
                dismiss(e, w, app);
            },
        )
        .action("Save", move |_, _, _| clicks.add())
        .child(div().child("Body. ".repeat(200)))
        .into()
    });
}

#[gpui::test]
fn the_cross_closes_and_the_action_runs(cx: &mut TestAppContext) {
    let (clicks, cx) = overlay::show(cx, |state, _, clicks, dismiss| {
        let closed = clicks.clone();
        FullScreenDialog::new(state, "New event", "Close", move |e, w, app| {
            closed.add();
            closed.add();
            dismiss(e, w, app);
        })
        .action("Save", move |_, _, _| clicks.add())
        .into()
    });

    let nodes = tree(cx);
    assert_eq!(node(&nodes, "Close")["role"], "Button");
    assert_eq!(node(&nodes, "Save")["role"], "Button");

    tap(cx, "full-dialog-action");
    assert_eq!(clicks.get(), 1);
    tap(cx, "full-dialog-close");
    assert_eq!(clicks.get(), 3);
    cx.run_until_parked();
    assert!(cx.debug_bounds("overlay-panel").is_none());
}
