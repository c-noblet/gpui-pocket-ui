//! The host rules every pressable control of `docs/component-model.md` passes.

#![expect(clippy::arithmetic_side_effects, reason = "test positions and counts")]

use gpui::{
    AnyElement, Context, IntoElement, Render, SharedString, TestAppContext, VisualTestContext,
    Window, div, prelude::*, px,
};
use serde_json::Value;

use crate::test_support::{Count, open, press, swipe, tap, touch_tap, tree};

type Build = Box<dyn Fn(&'static str, SharedString, bool, Count) -> AnyElement>;

const LONG: &str = "Enregistrer les modifications et fermer la fenêtre";

struct Page {
    build: Build,
    clicks: Count,
    narrow: bool,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let item = |id, label: &str, disabled| {
            (self.build)(id, label.to_owned().into(), disabled, self.clicks.clone())
        };
        if self.narrow {
            return div()
                .w(px(240.0))
                .flex()
                .flex_col()
                .items_start()
                .child(item("long", LONG, false));
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(item("one", "One", false))
            .child(item("off", "Off", true))
            .child(item("two", "Two", false))
    }
}

/// The node a screen reader is given under `label`.
pub(crate) fn node(nodes: &[Value], label: &str) -> Value {
    nodes
        .iter()
        .find(|n| n["label"] == label)
        .cloned()
        .unwrap_or_else(|| panic!("no node {label}: {nodes:?}"))
}

/// The screen reader node of the control `build` makes under the label "One".
///
/// `target` gives the id of the pressable part of the control built with an id.
pub(crate) fn check(
    cx: &mut TestAppContext,
    role: &str,
    target: fn(&'static str) -> &'static str,
    build: impl Fn(&'static str, SharedString, bool, Count) -> AnyElement + 'static,
) -> Value {
    let clicks = Count::default();
    let (page, cx) = open(cx, |_, _| Page {
        build: Box::new(build),
        clicks: clicks.clone(),
        narrow: false,
    });
    targets_and_pointers(cx, &clicks, target);
    keyboard(cx, &clicks);
    let nodes = tree(cx);
    let (one, off) = (node(&nodes, "One"), node(&nodes, "Off"));
    assert_eq!(one["role"], role);
    assert_eq!(off["role"], role);
    assert!(one["on_action"].to_string().contains("Click"));
    assert!(!off["on_action"].to_string().contains("Click"));

    cx.update(|_, app| {
        page.update(app, |page, context| {
            page.narrow = true;
            context.notify();
        });
    });
    long_label(cx, target("long"));
    one
}

pub(crate) fn targets_and_pointers(
    cx: &mut VisualTestContext,
    clicks: &Count,
    target: fn(&'static str) -> &'static str,
) {
    for id in ["one", "off", "two"] {
        let size = cx.debug_bounds(target(id)).expect("not drawn").size;
        assert!(
            size.width >= px(48.0) && size.height >= px(48.0),
            "{id}: {size:?}"
        );
    }
    let center = cx.debug_bounds(target("one")).expect("not drawn").center();
    cx.simulate_mouse_down(center, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert_eq!(clicks.get(), 0, "clicked on press");
    cx.simulate_mouse_up(center, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert_eq!(clicks.get(), 1);
    touch_tap(cx, target("one"));
    assert_eq!(clicks.get(), 2);
    swipe(cx, center, px(120.0));
    assert_eq!(clicks.get(), 2, "a swipe clicked");
    tap(cx, target("off"));
    assert_eq!(clicks.get(), 2, "the disabled one clicked");
}

fn keyboard(cx: &mut VisualTestContext, clicks: &Count) {
    let before = clicks.get();
    press(cx, "tab");
    press(cx, "enter");
    press(cx, "tab");
    press(cx, "space");
    press(cx, "shift-tab");
    press(cx, "enter");
    assert_eq!(clicks.get(), before + 3);
}

fn long_label(cx: &mut VisualTestContext, id: &'static str) {
    cx.run_until_parked();
    let small = cx.debug_bounds(id).expect("not drawn");
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();
    let large = cx.debug_bounds(id).expect("not drawn");
    assert!(large.right() <= px(240.0), "{large:?}");
    assert!(large.size.height > small.size.height, "{small:?} {large:?}");
}
