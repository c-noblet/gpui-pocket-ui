use std::cell::RefCell;

use super::*;
use crate::icon::CLOSE;
use crate::material::conformance::node;
use crate::test_support::{Count, open, press, swipe, tap, touch_tap, tree};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

struct Page {
    host: Entity<SnackbarHost>,
    width: f32,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(self.width))
            .flex()
            .flex_col()
            .child(self.host.clone())
    }
}

type Said = Rc<RefCell<Vec<String>>>;

fn page(
    cx: &mut TestAppContext,
    width: f32,
) -> (Entity<SnackbarHost>, Said, &mut VisualTestContext) {
    let said = Said::default();
    let heard = said.clone();
    let (view, cx) = open(cx, |_, cx| Page {
        host: cx.new(|_| {
            SnackbarHost::new("bar").announce_with(move |text, _| {
                heard.borrow_mut().push(text.into());
            })
        }),
        width,
    });
    let host = cx.read(|app| view.read(app).host.clone());
    (host, said, cx)
}

fn show(cx: &mut VisualTestContext, host: &Entity<SnackbarHost>, snackbar: Snackbar) {
    cx.update(|_, app| host.update(app, |bars, context| bars.show(snackbar, context)));
    cx.run_until_parked();
}

fn message(cx: &VisualTestContext, host: &Entity<SnackbarHost>) -> Option<String> {
    cx.read(|app| host.read(app).message().map(ToString::to_string))
}

fn wait(cx: &mut VisualTestContext, seconds: u64) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    cx.run_until_parked();
}

#[gpui::test]
fn messages_wait_their_turn_and_are_each_said_once(cx: &mut TestAppContext) {
    let (host, said, cx) = page(cx, 360.0);
    show(cx, &host, Snackbar::new("Saved"));
    show(
        cx,
        &host,
        Snackbar::new("Sent").duration(SnackbarDuration::Long),
    );
    assert_eq!(*said.borrow(), ["Saved"]);

    wait(cx, 3);
    assert_eq!(message(cx, &host).as_deref(), Some("Saved"));
    wait(cx, 1);
    assert_eq!(message(cx, &host).as_deref(), Some("Sent"));
    wait(cx, 9);
    assert_eq!(message(cx, &host).as_deref(), Some("Sent"));
    wait(cx, 1);
    assert_eq!(message(cx, &host), None);
    assert!(cx.debug_bounds("bar").is_none());
    assert_eq!(*said.borrow(), ["Saved", "Sent"]);
}

#[gpui::test]
fn the_action_runs_on_release_and_dismisses(cx: &mut TestAppContext) {
    let (host, said, cx) = page(cx, 360.0);
    let clicks = Count::default();
    let undo = |seen: &Count| {
        let count = seen.clone();
        Snackbar::new("Deleted").action("Undo", move |_, _, _| count.add())
    };
    show(cx, &host, undo(&clicks));
    assert_eq!(*said.borrow(), ["Deleted, Undo"]);
    assert!(cx.update(|window, app| window.focused(app)).is_none());
    wait(cx, 60);

    let target = cx.debug_bounds("snackbar-action").unwrap();
    assert!(target.size.width >= px(48.0) && target.size.height >= px(48.0));
    cx.simulate_mouse_down(target.center(), MouseButton::Left, Modifiers::none());
    assert_eq!(clicks.get(), 0);
    cx.simulate_mouse_up(target.center(), MouseButton::Left, Modifiers::none());
    assert_eq!(clicks.get(), 1);
    assert_eq!(message(cx, &host), None);

    show(cx, &host, undo(&clicks));
    touch_tap(cx, "snackbar-action");
    show(cx, &host, undo(&clicks));
    press(cx, "tab");
    press(cx, "enter");
    cx.run_until_parked();
    assert_eq!(clicks.get(), 3);
    assert_eq!(message(cx, &host), None);

    show(cx, &host, undo(&clicks));
    swipe(cx, target.center(), px(120.0));
    assert_eq!(clicks.get(), 3, "a swipe clicked");
}

#[gpui::test]
fn the_close_button_shows_the_next(cx: &mut TestAppContext) {
    let (host, _, cx) = page(cx, 360.0);
    let shut = || Icon::new(CLOSE, "Dismiss");
    show(
        cx,
        &host,
        Snackbar::new("One")
            .close(shut())
            .duration(SnackbarDuration::Indefinite),
    );
    show(cx, &host, Snackbar::new("Two"));
    let nodes = tree(cx);
    assert_eq!(node(&nodes, "One")["role"], "Status");
    assert_eq!(node(&nodes, "Dismiss")["role"], "Button");

    tap(cx, "snackbar-close");
    cx.run_until_parked();
    assert_eq!(message(cx, &host).as_deref(), Some("Two"));
}

#[gpui::test]
fn a_long_message_stays_inside_and_grows_with_the_text(cx: &mut TestAppContext) {
    let (host, _, cx) = page(cx, 240.0);
    let long = "Les modifications ont été enregistrées et la fenêtre fermée";
    show(
        cx,
        &host,
        Snackbar::new(long).action("Annuler", |_, _, _| {}),
    );
    let small = cx.debug_bounds("bar").unwrap();

    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();
    let large = cx.debug_bounds("bar").unwrap();
    assert!(large.size.height > small.size.height, "{small:?} {large:?}");
    let target = cx.debug_bounds("snackbar-action").unwrap();
    assert!(target.right() <= px(240.0), "{target:?}");
    assert!(large.right() <= px(240.0), "{large:?}");
}

const IMPORTED: &str = "Import finished. This phone now holds 3 lists.";

fn resize_text(cx: &mut VisualTestContext, rem: f32) {
    cx.update(|window, _| {
        window.set_rem_size(px(rem));
        window.refresh();
    });
    cx.run_until_parked();
}

fn with_buttons(message: &str, action: &str) -> Snackbar {
    Snackbar::new(message.to_owned())
        .action(action.to_owned(), |_, _, _| {})
        .close(Icon::new(CLOSE, "Dismiss"))
}

fn at(cx: &mut VisualTestContext, id: &'static str) -> gpui::Bounds<Pixels> {
    cx.debug_bounds(id).expect("not shown")
}

/// The bar, the message and the two buttons.
fn parts(cx: &mut VisualTestContext) -> [gpui::Bounds<Pixels>; 4] {
    [
        "bar",
        "snackbar-message",
        "snackbar-action",
        "snackbar-close",
    ]
    .map(|id| at(cx, id))
}

#[gpui::test]
fn a_message_that_fits_stays_beside_its_buttons(cx: &mut TestAppContext) {
    // 320 and 360 dp windows with 8 dp at each side.
    for width in [304.0, 344.0] {
        let (host, _, cx) = page(cx, width);
        show(cx, &host, with_buttons("Saved", "Undo"));
        let [bar, message, action, close] = parts(cx);
        assert_eq!(bar.size.height, px(HEIGHT));
        assert_eq!(message.size.height, px(HEIGHT));
        assert!(message.right() <= action.left());
        assert_eq!((action.top(), close.top()), (bar.top(), bar.top()));
    }
}

#[expect(clippy::arithmetic_side_effects, reason = "test positions")]
#[gpui::test]
fn a_longer_message_takes_the_width_over_its_buttons(cx: &mut TestAppContext) {
    for width in [304.0, 344.0] {
        for rem in [16.0, 32.0] {
            let (host, _, cx) = page(cx, width);
            resize_text(cx, rem);
            show(cx, &host, with_buttons(IMPORTED, "View"));
            let [bar, message, action, close] = parts(cx);

            assert_eq!(
                message.size.width,
                px(width - SIDE - BUTTON_SIDE),
                "{width} {rem}"
            );
            assert_eq!(action.top(), message.bottom(), "no padding between");
            assert_eq!(action.top(), close.top());
            assert_eq!(action.right(), close.left());
            assert_eq!(close.right(), bar.right() - px(BUTTON_SIDE));
            assert_eq!(action.bottom(), bar.bottom());
            for target in [action, close] {
                assert!(target.size.width >= px(48.0) && target.size.height >= px(48.0));
            }
        }
    }
}

#[gpui::test]
fn a_very_long_action_stays_inside(cx: &mut TestAppContext) {
    let (host, _, cx) = page(cx, 304.0);
    resize_text(cx, 32.0);
    let long = "Voir les trois listes importées";
    show(cx, &host, with_buttons(IMPORTED, long));
    let [bar, message, action, close] = parts(cx);
    assert!(action.top() >= message.bottom());
    assert!(action.right() <= bar.right() && close.right() <= bar.right());
}

#[gpui::test]
fn a_message_without_an_action_keeps_the_close_beside(cx: &mut TestAppContext) {
    let (host, _, cx) = page(cx, 344.0);
    let shut = Icon::new(CLOSE, "Dismiss");
    show(cx, &host, Snackbar::new(IMPORTED).close(shut));
    let [message, close] = ["snackbar-message", "snackbar-close"].map(|id| at(cx, id));
    assert!(message.right() <= close.left());
    assert!(close.top() < message.bottom());
}

#[gpui::test]
fn a_change_of_width_changes_the_layout(cx: &mut TestAppContext) {
    let (host, _, cx) = page(cx, 344.0);
    show(cx, &host, with_buttons("Saved to the phone", "Undo"));
    assert_eq!(at(cx, "bar").size.height, px(HEIGHT));
    // Large text: the same message no longer fits, then fits again.
    resize_text(cx, 32.0);
    assert!(at(cx, "snackbar-action").top() >= at(cx, "snackbar-message").bottom());
    resize_text(cx, 16.0);
    assert_eq!(at(cx, "bar").size.height, px(HEIGHT));
}
