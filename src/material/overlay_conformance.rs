//! The host rules every overlay of `docs/component-model.md` passes.

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    Context, DismissEvent, Edges, Entity, FocusHandle, Modifiers, Pixels, Point, Render,
    TestAppContext, TouchPhase, VisualTestContext, Window, WindowInsets, div, point, prelude::*,
    px, size,
};

use crate::a11y::probe;
use crate::material::button::Button;
use crate::overlay::{AnchorState, OnDismiss, Overlay, OverlayHost, OverlayState};
use crate::test_support::{Count, open, press, touch, tree};

type Build = Box<dyn Fn(&OverlayState, &AnchorState, Count, OnDismiss) -> Overlay>;

/// What differs between overlays.
pub(crate) struct Rules {
    /// The role of its node.
    pub(crate) role: &'static str,
    /// Whether a tap outside it closes it; there is no outside for a full window one.
    pub(crate) scrim: bool,
}

impl Rules {
    pub(crate) fn anchored(role: &'static str) -> Self {
        Self { role, scrim: true }
    }

    pub(crate) fn full(role: &'static str) -> Self {
        Self { role, scrim: false }
    }
}

struct Page {
    build: Build,
    state: OverlayState,
    anchor: AnchorState,
    insets: WindowInsets,
    opener: FocusHandle,
    under: Count,
    clicks: Count,
}

impl Page {
    fn dismissed(&mut self, _: &DismissEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.state.close(window, cx);
        cx.notify();
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let under = self.under.clone();
        let opener = self.anchor.wrap(
            div()
                .track_focus(&self.opener)
                .child(Button::new("under", "Under").on_click(move |_, _, _| under.add())),
        );
        let page = div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(opener);
        let dismiss: OnDismiss = Rc::new(cx.listener(Self::dismissed));
        let overlay = (self.build)(&self.state, &self.anchor, self.clicks.clone(), dismiss);
        OverlayHost::new(page)
            .insets(self.insets.clone())
            .overlay(overlay)
    }
}

fn set_open(page: &Entity<Page>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        page.update(cx, |page, cx| {
            window.focus(&page.opener, cx);
            page.state.open(window, cx);
            cx.notify();
        });
    });
    cx.run_until_parked();
}

fn is_open(page: &Entity<Page>, cx: &mut VisualTestContext) -> bool {
    page.read_with(cx, |page, _| page.state.is_open())
}

fn build_page(
    cx: &mut TestAppContext,
    build: impl Fn(&OverlayState, &AnchorState, Count, OnDismiss) -> Overlay + 'static,
) -> (Entity<Page>, Count, &mut VisualTestContext) {
    let clicks = Count::default();
    let count = clicks.clone();
    let (page, cx) = open(cx, |_, cx| Page {
        build: Box::new(build),
        state: OverlayState::new(cx),
        anchor: AnchorState::new(),
        insets: WindowInsets::default(),
        opener: cx.focus_handle(),
        under: Count::default(),
        clicks: count,
    });
    cx.simulate_resize(size(px(360.0), px(640.0)));
    cx.run_until_parked();
    (page, clicks, cx)
}

/// A window with the overlay `build` makes, open. The count is the one `build` is given.
pub(crate) fn show(
    cx: &mut TestAppContext,
    build: impl Fn(&OverlayState, &AnchorState, Count, OnDismiss) -> Overlay + 'static,
) -> (Count, &mut VisualTestContext) {
    let (page, clicks, cx) = build_page(cx, build);
    set_open(&page, cx);
    (clicks, cx)
}

/// The seven rules of an overlay.
pub(crate) fn check(
    cx: &mut TestAppContext,
    rules: Rules,
    build: impl Fn(&OverlayState, &AnchorState, Count, OnDismiss) -> Overlay + 'static,
) {
    let (page, _, cx) = build_page(cx, build);
    keys_and_focus(&page, cx);
    hides_the_page(&page, cx, rules.role);
    if rules.scrim {
        scrim(&page, cx);
    }
    stays_clear(&page, cx);
}

fn keys_and_focus(page: &Entity<Page>, cx: &mut VisualTestContext) {
    let opener = page.read_with(cx, |page, _| page.opener.clone());
    let inside = page.read_with(cx, |page, _| page.state.focus_handle());
    for key in ["back", "escape"] {
        set_open(page, cx);
        cx.update(|window, _| assert!(inside.is_focused(window), "{key}"));
        cx.simulate_keystrokes(key);
        assert!(!is_open(page, cx), "{key}");
        cx.update(|window, _| assert!(opener.is_focused(window), "{key}"));
    }
    set_open(page, cx);
    for key in [
        "tab",
        "tab",
        "tab",
        "tab",
        "shift-tab",
        "shift-tab",
        "shift-tab",
    ] {
        press(cx, key);
        cx.update(|window, cx| assert!(inside.contains_focused(window, cx), "{key}"));
    }
}

/// A point of the page's button.
fn under(cx: &mut VisualTestContext) -> Point<Pixels> {
    cx.debug_bounds("under").expect("no page").center()
}

fn hides_the_page(page: &Entity<Page>, cx: &mut VisualTestContext, role: &str) {
    probe::take();
    let nodes = tree(cx);
    assert!(nodes.iter().any(|node| node["role"] == role), "{nodes:?}");
    let flagged = probe::take();
    assert!(
        flagged
            .iter()
            .any(|node| node.hidden && node.role == Role::Group),
        "the page is not hidden"
    );
    let at = under(cx);
    touch(cx, TouchPhase::Started, at);
    touch(cx, TouchPhase::Ended, at);
    let taken = page.read_with(cx, |page, _| page.under.get());
    assert_eq!(taken, 0, "the page took a touch");
}

/// A corner of the window that `panel` does not cover.
fn outside(cx: &mut VisualTestContext) -> Point<Pixels> {
    let panel = cx.debug_bounds("overlay-panel").expect("not drawn");
    [
        point(px(4.0), px(4.0)),
        point(px(356.0), px(4.0)),
        point(px(356.0), px(636.0)),
        point(px(4.0), px(636.0)),
    ]
    .into_iter()
    .find(|corner| !panel.contains(corner))
    .expect("the overlay covers the window")
}

fn scrim(page: &Entity<Page>, cx: &mut VisualTestContext) {
    set_open(page, cx);
    let at = outside(cx);
    cx.simulate_click(at, Modifiers::none());
    assert!(!is_open(page, cx), "a tap outside did not close it");
}

fn stays_clear(page: &Entity<Page>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(320.0), px(640.0)));
    cx.update(|window, _| window.set_rem_size(px(32.0)));
    page.update(cx, |page, cx| {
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
        cx.notify();
    });
    set_open(page, cx);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let panel = cx.debug_bounds("overlay-panel").expect("not drawn");
    assert!(
        panel.left() >= px(0.0) && panel.right() <= px(320.0),
        "{panel:?}"
    );
    assert!(panel.top() >= px(40.0), "{panel:?}");
    assert!(panel.bottom() <= px(640.0 - 280.0), "{panel:?}");
}
