use gpui::{Context, Render, TestAppContext};

use super::*;
use crate::material::conformance::{check, node};
use crate::overlay::OverlayHost;
use crate::test_support::{open, press, tap, tree};

#[gpui::test]
fn the_field_is_a_pressable(cx: &mut TestAppContext) {
    check(
        cx,
        "ComboBox",
        |id| id,
        |id, label, disabled, clicks| {
            Select::new(id, label)
                .disabled(disabled)
                .on_open(move |_, _, _| clicks.add())
                .into_any_element()
        },
    );
}

struct Page {
    state: OverlayState,
    anchor: MenuAnchor,
    selected: Option<usize>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let select = Select::new("size", "Size")
            .option("Small")
            .option("Large")
            .selected(self.selected);
        let field = select.clone().on_open(cx.listener(|page, _, window, cx| {
            page.state.open(window, cx);
            cx.notify();
        }));
        let menu = select.menu(
            &self.state,
            &self.anchor,
            cx.listener(|page: &mut Page, index: &usize, window, cx| {
                page.selected = Some(*index);
                page.state.close(window, cx);
                cx.notify();
            }),
            cx.listener(|page: &mut Page, _, window, cx| {
                page.state.close(window, cx);
                cx.notify();
            }),
        );
        OverlayHost::new(self.anchor.wrap(field)).overlay(menu)
    }
}

#[gpui::test]
fn a_choice_is_made_in_the_menu_and_spoken(cx: &mut TestAppContext) {
    let (page, cx) = open(cx, |_, cx| Page {
        state: OverlayState::new(cx),
        anchor: MenuAnchor::new(),
        selected: None,
    });

    tap(cx, "size");
    cx.run_until_parked();
    tap(cx, "size-1");
    cx.run_until_parked();

    page.read_with(cx, |page, _| {
        assert_eq!(page.selected, Some(1));
        assert!(!page.state.is_open());
    });
    assert_eq!(node(&tree(cx), "Size")["value"], "Large");

    press(cx, "tab");
    press(cx, "enter");
    cx.run_until_parked();
    page.read_with(cx, |page, _| assert!(page.state.is_open()));
    cx.simulate_keystrokes("back");
    page.read_with(cx, |page, _| assert!(!page.state.is_open()));
}
