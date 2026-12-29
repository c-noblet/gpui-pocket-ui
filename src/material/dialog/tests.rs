use super::*;
use crate::a11y::probe;
use crate::overlay::{AnchorState, OverlayHost, Placement};
use crate::test_support::{Count, open, press, tap, touch, tree};
use gpui::accesskit::Role;
use gpui::{
    Context, Edges, Entity, FocusHandle, Modifiers, TestAppContext, TouchPhase, VisualTestContext,
    WindowInsets, point, size,
};

struct Page {
    dialog: OverlayState,
    scrim_dismisses: bool,
    body: SharedString,
    insets: WindowInsets,
    opener: FocusHandle,
    under: Count,
    confirmed: Count,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let under = self.under.clone();
        let confirmed = self.confirmed.clone();
        let page = div().size_full().flex().flex_col().items_start().child(
            div()
                .track_focus(&self.opener)
                .child(Button::new("under", "Under").on_click(move |_, _, _| under.add())),
        );

        OverlayHost::new(page).insets(self.insets.clone()).overlay(
            Dialog::new(&self.dialog, "Discard draft?", cx.listener(Self::dismissed))
                .body(self.body.clone())
                .scrim_dismisses(self.scrim_dismisses)
                .dismiss("Cancel", cx.listener(Self::cancelled))
                .confirm("Discard", move |_, _, _| confirmed.add()),
        )
    }
}

impl Page {
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog.close(window, cx);
        cx.notify();
    }

    fn dismissed(&mut self, _: &DismissEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
    }

    fn cancelled(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
    }
}

struct Seen {
    under: Count,
    confirmed: Count,
}

fn page(cx: &mut TestAppContext) -> (Entity<Page>, Seen, &mut VisualTestContext) {
    let seen = Seen {
        under: Count::default(),
        confirmed: Count::default(),
    };
    let (under, confirmed) = (seen.under.clone(), seen.confirmed.clone());
    let (view, cx) = open(cx, |_, cx| Page {
        dialog: OverlayState::new(cx),
        scrim_dismisses: true,
        body: "The text will be lost.".into(),
        insets: WindowInsets::default(),
        opener: cx.focus_handle(),
        under,
        confirmed,
    });
    (view, seen, cx)
}

fn show(view: &Entity<Page>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            window.focus(&this.opener, cx);
            this.dialog.open(window, cx);
            cx.notify();
        });
    });
    cx.run_until_parked();
}

fn is_open(view: &Entity<Page>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |page, _| page.dialog.is_open())
}

fn change(view: &Entity<Page>, cx: &mut VisualTestContext, f: impl FnOnce(&mut Page)) {
    view.update(cx, |page, cx| {
        f(page);
        cx.notify();
    });
    cx.run_until_parked();
}

fn corner() -> gpui::Point<gpui::Pixels> {
    point(px(4.0), px(4.0))
}

#[gpui::test]
fn back_and_escape_close_it(cx: &mut TestAppContext) {
    let (view, _, cx) = page(cx);
    for key in ["back", "escape"] {
        show(&view, cx);
        cx.simulate_keystrokes(key);
        assert!(!is_open(&view, cx), "{key}");
    }
}

#[gpui::test]
fn focus_goes_in_and_returns(cx: &mut TestAppContext) {
    let (view, _, cx) = page(cx);
    let opener = view.read_with(cx, |page, _| page.opener.clone());

    show(&view, cx);
    cx.update(|window, cx| {
        let inside = view.read(cx).dialog.focus_handle();
        assert!(inside.is_focused(window));
    });

    cx.simulate_keystrokes("back");
    cx.update(|window, _| assert!(opener.is_focused(window)));
}

#[gpui::test]
fn tab_stays_inside(cx: &mut TestAppContext) {
    let (view, seen, cx) = page(cx);
    show(&view, cx);
    let inside = view.read_with(cx, |page, _| page.dialog.focus_handle());

    let keys = ["tab", "tab", "tab", "tab", "tab", "shift-tab", "shift-tab"];
    for key in keys {
        press(cx, key);
        cx.update(|window, cx| {
            assert!(inside.contains_focused(window, cx), "{key}");
            assert!(!inside.is_focused(window), "{key}");
        });
    }
    // Seven steps over two actions end on the first, "Cancel".
    press(cx, "enter");
    assert!(!is_open(&view, cx));
    assert_eq!((seen.under.get(), seen.confirmed.get()), (0, 0));
}

#[gpui::test]
fn the_page_behind_takes_no_touch(cx: &mut TestAppContext) {
    let (view, seen, cx) = page(cx);
    change(&view, cx, |page| page.scrim_dismisses = false);
    let under = cx.debug_bounds("under").unwrap().center();
    show(&view, cx);

    cx.simulate_click(under, Modifiers::none());
    touch(cx, TouchPhase::Started, under);
    touch(cx, TouchPhase::Ended, under);

    assert_eq!(seen.under.get(), 0);
    assert!(is_open(&view, cx));
    // The focus stayed, so Back still reaches the dialog.
    press(cx, "back");
    assert!(!is_open(&view, cx));
}

#[gpui::test]
fn the_page_behind_is_hidden_from_screen_readers(cx: &mut TestAppContext) {
    let (view, _, cx) = page(cx);
    probe::take();
    tree(cx);
    assert!(probe::take().iter().all(|node| !node.hidden));

    show(&view, cx);
    let nodes = tree(cx);

    // Only the page's wrapper is hidden.
    let hidden = probe::take();
    assert!(!hidden.is_empty());
    assert!(
        hidden
            .iter()
            .all(|node| node.hidden && node.role == Role::Group)
    );
    let dialog = nodes.iter().find(|n| n["role"] == "Dialog").unwrap();
    assert_eq!(dialog["label"], "Discard draft?");
}

#[gpui::test]
fn the_scrim_closes_it_when_allowed(cx: &mut TestAppContext) {
    let (view, _, cx) = page(cx);

    change(&view, cx, |page| page.scrim_dismisses = false);
    show(&view, cx);
    cx.simulate_click(corner(), Modifiers::none());
    assert!(is_open(&view, cx));

    change(&view, cx, |page| page.scrim_dismisses = true);
    cx.simulate_click(corner(), Modifiers::none());
    assert!(!is_open(&view, cx));
}

#[gpui::test]
fn a_tap_on_an_action_runs_it_and_not_the_scrim(cx: &mut TestAppContext) {
    let (view, seen, cx) = page(cx);
    show(&view, cx);

    tap(cx, "dialog-confirm");

    assert_eq!(seen.confirmed.get(), 1);
    assert!(is_open(&view, cx));
    tap(cx, "dialog-dismiss");
    assert!(!is_open(&view, cx));
}

#[gpui::test]
fn it_keeps_clear_of_the_safe_area_and_the_keyboard(cx: &mut TestAppContext) {
    let (view, _, cx) = page(cx);
    cx.simulate_resize(size(px(360.0), px(640.0)));
    change(&view, cx, |page| {
        page.body = "Long text. ".repeat(200).into();
        page.insets = WindowInsets {
            safe_area: Edges {
                top: px(40.0),
                bottom: px(24.0),
                ..Default::default()
            },
            ime: Edges {
                bottom: px(280.0),
                ..Default::default()
            },
            ..Default::default()
        };
    });
    show(&view, cx);

    let panel = cx.debug_bounds("overlay-panel").unwrap();

    assert!(panel.top() >= px(40.0), "{panel:?}");
    assert!(panel.bottom() <= px(640.0 - 280.0), "{panel:?}");
}

#[gpui::test]
fn text_at_200_percent_stays_in_a_small_window(cx: &mut TestAppContext) {
    let (view, _, cx) = page(cx);
    cx.simulate_resize(size(px(320.0), px(640.0)));
    cx.update(|window, _| window.set_rem_size(px(32.0)));
    show(&view, cx);

    for id in ["overlay-panel", "dialog-dismiss", "dialog-confirm"] {
        let bounds = cx.debug_bounds(id).unwrap();
        assert!(
            bounds.left() >= px(0.0) && bounds.right() <= px(320.0),
            "{id}: {bounds:?}"
        );
    }
}

#[gpui::test]
fn sheets_and_drawers_sit_at_their_edge(cx: &mut TestAppContext) {
    struct Edge(OverlayState, Placement);
    impl Render for Edge {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let content = div().w_full().min_h(px(100.0));
            let overlay = Overlay::new(&self.0, "Sheet", content, Rc::new(|_, _, _| {}));
            OverlayHost::new(div()).overlay(overlay.placement(self.1))
        }
    }
    let (view, cx) = open(cx, |_, cx| Edge(OverlayState::new(cx), Placement::Bottom));
    cx.simulate_resize(size(px(360.0), px(640.0)));
    cx.update(|window, cx| {
        view.update(cx, |edge, cx| {
            edge.0.open(window, cx);
            cx.notify();
        });
    });
    cx.run_until_parked();
    let sheet = cx.debug_bounds("overlay-panel").unwrap();
    assert_eq!((sheet.bottom(), sheet.size.width), (px(640.0), px(360.0)));

    view.update(cx, |edge, cx| {
        edge.1 = Placement::Start;
        cx.notify();
    });
    cx.run_until_parked();
    let drawer = cx.debug_bounds("overlay-panel").unwrap();
    assert_eq!((drawer.left(), drawer.size.height), (px(0.0), px(640.0)));
    // Room is left to tap the scrim.
    assert_eq!(drawer.right(), px(304.0));
}

struct Anchored {
    menu: OverlayState,
    anchor: AnchorState,
    top: f32,
    left: f32,
}

impl Render for Anchored {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let target = div().w(px(100.0)).h(px(48.0));
        let page = div()
            .size_full()
            .pt(px(self.top))
            .pl(px(self.left))
            .flex()
            .items_start()
            .child(self.anchor.wrap(target));
        let content = div().w(px(200.0)).h(px(150.0));
        OverlayHost::new(page).overlay(
            Overlay::new(&self.menu, "Menu", content, Rc::new(|_, _, _| {}))
                .placement(self.anchor.placement()),
        )
    }
}

#[gpui::test]
fn an_anchored_overlay_takes_the_side_with_room(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, |_, cx| Anchored {
        menu: OverlayState::new(cx),
        anchor: AnchorState::new(),
        top: 100.0,
        left: 16.0,
    });
    cx.simulate_resize(size(px(360.0), px(640.0)));
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.menu.open(window, cx);
            cx.notify();
        });
    });
    cx.run_until_parked();

    let panel = cx.debug_bounds("overlay-panel").unwrap();
    assert_eq!((panel.left(), panel.top()), (px(16.0), px(148.0)));
    assert_eq!(panel.size, size(px(200.0), px(150.0)));

    view.update(cx, |this, cx| {
        (this.top, this.left) = (560.0, 244.0);
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();

    let moved = cx.debug_bounds("overlay-panel").unwrap();
    assert_eq!((moved.right(), moved.bottom()), (px(344.0), px(560.0)));
}
