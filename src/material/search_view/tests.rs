use super::*;
use crate::material::conformance::{check, node};
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{tap, tree};
use gpui::TestAppContext;

fn field(cx: &mut TestAppContext) -> Entity<TextField> {
    cx.new(|cx| TextField::search_bar("query", "Search mail", cx))
}

#[gpui::test]
fn a_suggestion_is_a_pressable(cx: &mut TestAppContext) {
    check(
        cx,
        "Button",
        |id| id,
        |id, label, disabled, clicks| {
            let mut suggestion =
                SearchSuggestion::new(id, label).on_click(move |_, _, _| clicks.add());
            suggestion.row.disabled = disabled;
            suggestion.into_any_element()
        },
    );
}

#[gpui::test]
fn it_is_an_overlay(cx: &mut TestAppContext) {
    let field = field(cx);
    overlay::check(
        cx,
        Rules::full("Dialog"),
        move |state, _, clicks, dismiss| {
            SearchView::new(state, "Search", "Back", &field, move |e, w, app| {
                dismiss(e, w, app);
            })
            .child(
                SearchSuggestion::new("recent", "Invoices").on_click(move |_, _, _| clicks.add()),
            )
            .into()
        },
    );
}

#[gpui::test]
fn the_field_types_and_the_arrow_closes(cx: &mut TestAppContext) {
    let field = field(cx);
    let typed = field.clone();
    let (clicks, cx) = overlay::show(cx, move |state, _, clicks, dismiss| {
        let closed = clicks.clone();
        SearchView::new(state, "Search", "Back", &field, move |e, w, app| {
            closed.add();
            dismiss(e, w, app);
        })
        .child(
            SearchSuggestion::new("recent", "Invoices").on_click(move |_, _, _| {
                clicks.add();
            }),
        )
        .into()
    });
    cx.update(|window, cx| typed.update(cx, |entry, ctx| entry.focus(window, ctx)));
    cx.run_until_parked();
    cx.simulate_input("tax");
    assert_eq!(
        typed.read_with(cx, |entry, _| entry.text().to_owned()),
        "tax"
    );

    let nodes = tree(cx);
    assert_eq!(node(&nodes, "Back")["role"], "Button");
    assert_eq!(node(&nodes, "Invoices")["role"], "Button");

    tap(cx, "recent");
    assert_eq!(clicks.get(), 1);
    tap(cx, "search-back");
    assert_eq!(clicks.get(), 2);
}

#[gpui::test]
fn back_closes_it_from_the_field(cx: &mut TestAppContext) {
    let field = field(cx);
    let typed = field.clone();
    let (closed, cx) = overlay::show(cx, move |state, _, clicks, dismiss| {
        SearchView::new(state, "Search", "Back", &field, move |e, w, app| {
            clicks.add();
            dismiss(e, w, app);
        })
        .into()
    });
    cx.update(|window, cx| typed.update(cx, |entry, ctx| entry.focus(window, ctx)));
    cx.run_until_parked();

    cx.simulate_keystrokes("back");

    assert_eq!(closed.get(), 1);
}
