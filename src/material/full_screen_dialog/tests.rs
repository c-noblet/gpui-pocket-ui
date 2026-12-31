#![expect(clippy::arithmetic_side_effects, reason = "test sizes")]

use super::*;
use crate::material::conformance::node;
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{tap, tree};
use gpui::{TestAppContext, VisualTestContext, size};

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

fn long_at<'a>(
    cx: &'a mut TestAppContext,
    rem: f32,
    title: &'static str,
) -> &'a mut VisualTestContext {
    let (_, cx) = overlay::show(cx, move |state, _, _, dismiss| {
        FullScreenDialog::new(state, title, "Close", move |e, w, app| dismiss(e, w, app))
            .action("Enregistrer", |_, _, _| {})
            .into()
    });
    cx.simulate_resize(size(px(360.0), px(760.0)));
    cx.update(|window, _| window.set_rem_size(px(rem)));
    // The bar is measured, then drawn again.
    for _ in 0..2 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    cx
}

fn check_at(cx: &mut TestAppContext, scale: f32) {
    let rem = 16.0 * scale;
    let cx = long_at(cx, rem, "Modifier le rendez-vous de la semaine");
    let title = cx.debug_bounds("full-dialog-title").expect("no title");
    let action = cx.debug_bounds("full-dialog-action").expect("no action");
    let line = px(TITLE_LINE * rem);
    assert!((title.size.height - line).abs() < px(1.0), "{title:?}");
    assert!(action.top() >= title.bottom(), "{action:?} {title:?}");
    assert_eq!(action.size.width, px(360.0 - 2.0 * BAR_PADDING));
}

#[gpui::test]
fn at_large_text_the_title_keeps_one_line_and_the_action_goes_below(cx: &mut TestAppContext) {
    check_at(cx, 1.3);
}

#[gpui::test]
fn at_twice_the_text_size_too(cx: &mut TestAppContext) {
    check_at(cx, 2.0);
}

#[gpui::test]
fn an_action_that_fits_stays_beside_the_title(cx: &mut TestAppContext) {
    let cx = long_at(cx, 16.0, "Note");
    let title = cx.debug_bounds("full-dialog-title").expect("no title");
    let action = cx.debug_bounds("full-dialog-action").expect("no action");
    assert!(action.left() >= title.right(), "{action:?} {title:?}");
}

#[gpui::test]
fn a_title_is_cut_between_two_words(cx: &mut TestAppContext) {
    let (_, cx) = crate::test_support::open(cx, |_, _| gpui::Empty);
    let title: SharedString = "Modifier le rendez-vous".into();
    cx.update(|window, _| {
        let wide = |text: &str| line_width(text, TITLE_SIZE, FontWeight::NORMAL, window);
        let room = wide("Modifier le rend");
        assert_eq!(fitted(title.clone(), room, window), "Modifier le…");
        assert_eq!(fitted(title.clone(), wide(&title), window), title);
        // Not even the first word fits: it is left to the ellipsis of the line.
        assert_eq!(fitted(title.clone(), wide("Mod"), window), title);
    });
}
