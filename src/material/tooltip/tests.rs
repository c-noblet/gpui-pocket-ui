use super::*;
use crate::material::conformance::node;
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{Count, open, press, tap, touch, touch_tap, tree};
use gpui::{Context, TestAppContext, VisualTestContext, size};

struct Page {
    clicks: Count,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .pt(px(200.0))
            .child(Tooltip::new(
                "tip",
                "Enregistrer les modifications et fermer la fenêtre",
                Button::new("save", "Save").on_click(move |_, _, _| clicks.add()),
            ))
    }
}

fn page(cx: &mut TestAppContext) -> (Count, &mut VisualTestContext) {
    let clicks = Count::default();
    let count = clicks.clone();
    let (_, cx) = open(cx, |_, _| Page { clicks: count });
    (clicks, cx)
}

fn shown(cx: &mut VisualTestContext) -> bool {
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    cx.debug_bounds("tooltip").is_some()
}

#[gpui::test]
fn a_finger_that_rests_shows_it_and_clicks_nothing(cx: &mut TestAppContext) {
    let (clicks, cx) = page(cx);
    assert!(!shown(cx));
    let at = cx.debug_bounds("save").unwrap().center();

    touch(cx, TouchPhase::Started, at);
    cx.executor().advance_clock(Duration::from_secs(1));
    assert!(shown(cx));
    let tip = cx.debug_bounds("tooltip").unwrap();
    assert!(
        tip.bottom() <= cx.debug_bounds("save").unwrap().top(),
        "{tip:?}"
    );
    touch(cx, TouchPhase::Ended, at);

    assert_eq!(clicks.get(), 0);
    assert!(shown(cx));
    cx.executor().advance_clock(STAYS);
    assert!(!shown(cx));
}

#[gpui::test]
fn a_tap_clicks_the_target_and_shows_nothing(cx: &mut TestAppContext) {
    let (clicks, cx) = page(cx);
    touch_tap(cx, "save");
    assert_eq!(clicks.get(), 1);
    assert!(!shown(cx));
}

#[gpui::test]
fn the_focus_of_a_keyboard_shows_it(cx: &mut TestAppContext) {
    let (clicks, cx) = page(cx);
    press(cx, "tab");
    assert!(shown(cx));
    press(cx, "enter");
    assert_eq!(clicks.get(), 1);
    assert_eq!(node(&tree(cx), "Save")["role"], "Button");
}

#[gpui::test]
fn it_stays_inside_a_small_window_at_200_percent(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    cx.simulate_resize(size(px(240.0), px(640.0)));
    cx.update(|window, _| window.set_rem_size(px(32.0)));
    press(cx, "tab");
    assert!(shown(cx));

    let tip = cx.debug_bounds("tooltip").unwrap();
    assert!(tip.left() >= px(0.0) && tip.right() <= px(240.0), "{tip:?}");
    assert!(tip.size.height > px(32.0), "{tip:?}");
}

#[gpui::test]
fn the_rich_one_is_an_overlay(cx: &mut TestAppContext) {
    overlay::check(
        cx,
        Rules::anchored("Dialog"),
        |state, anchor, clicks, dismiss| {
            RichTooltip::new(
                state,
                anchor,
                "Auto-delete",
                "After 30 days.",
                move |e, w, app| {
                    dismiss(e, w, app);
                },
            )
            .action("Settings", move |_, _, _| clicks.add())
            .into()
        },
    );
}

#[gpui::test]
fn the_action_of_the_rich_one_runs(cx: &mut TestAppContext) {
    let (clicks, cx) = overlay::show(cx, |state, anchor, clicks, dismiss| {
        RichTooltip::new(
            state,
            anchor,
            "Auto-delete",
            "After 30 days.",
            move |e, w, app| {
                dismiss(e, w, app);
            },
        )
        .action("Settings", move |_, _, _| clicks.add())
        .into()
    });
    assert_eq!(node(&tree(cx), "Auto-delete")["role"], "Dialog");
    tap(cx, "tooltip-action");
    assert_eq!(clicks.get(), 1);
}
