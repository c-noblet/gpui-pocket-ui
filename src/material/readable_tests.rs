//! Text that a Component draws from the app is read by a screen reader, once.

use gpui::{
    AnyElement, Context, Render, TestAppContext, VisualTestContext, Window, div, prelude::*,
};
use serde_json::Value;

use crate::glass;
use crate::material::overlay_conformance as overlay;
use crate::material::{
    Card, DateNames, DatePicker, Dialog, FlowStepper, Menu, MenuAnchor, Month, NavigationDrawer,
    RichTooltip, Select, Slider, Step, Tooltip,
};
use crate::overlay::{OverlayHost, OverlayState};
use crate::test_support::{open, press, tree};

struct Page(Box<dyn Fn() -> AnyElement>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().child((self.0)())
    }
}

fn drawn(
    cx: &mut TestAppContext,
    build: impl Fn() -> AnyElement + 'static,
) -> &mut VisualTestContext {
    let (_, cx) = open(cx, |_, _| Page(Box::new(build)));
    cx
}

/// How many nodes say exactly `text` as a text of their own.
fn texts(nodes: &[Value], text: &str) -> usize {
    nodes
        .iter()
        .filter(|node| node["role"] == "Label" && node["label"] == text)
        .count()
}

/// How many nodes hold `text` anywhere in what they say.
fn said(nodes: &[Value], text: &str) -> usize {
    nodes
        .iter()
        .filter(|node| {
            ["label", "value"]
                .iter()
                .any(|key| node[*key].as_str().is_some_and(|s| s.contains(text)))
        })
        .count()
}

#[gpui::test]
fn the_body_of_a_dialog_is_read(cx: &mut TestAppContext) {
    let (_, cx) = overlay::show(cx, |state, _, _, dismiss| {
        Dialog::new(state, "Delete?", move |e, w, app| dismiss(e, w, app))
            .body("The file is lost.")
            .into()
    });
    assert_eq!(texts(&tree(cx), "The file is lost."), 1);
}

#[gpui::test]
fn the_title_and_body_of_a_card_are_read(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        Card::new("trip", "Trip")
            .title("Nantes")
            .body("Two nights")
            .into_any_element()
    });
    let nodes = tree(cx);
    assert_eq!(texts(&nodes, "Nantes"), 1);
    assert_eq!(texts(&nodes, "Two nights"), 1);
}

#[gpui::test]
fn a_card_does_not_say_twice_what_its_name_says(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        Card::new("trip", "Nantes")
            .title("Nantes")
            .into_any_element()
    });
    assert_eq!(said(&tree(cx), "Nantes"), 1);
}

#[gpui::test]
fn a_pressable_card_says_its_texts_in_its_name(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        Card::new("trip", "Open the trip")
            .title("Nantes")
            .body("Two nights")
            .on_click(|_, _, _| {})
            .into_any_element()
    });
    let nodes = tree(cx);
    crate::material::conformance::node(&nodes, "Open the trip, Nantes, Two nights");
    assert_eq!(said(&nodes, "Two nights"), 1);
}

#[gpui::test]
fn the_text_of_a_tooltip_is_read_while_it_shows(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        let target = crate::material::Button::new("save", "Save");
        Tooltip::new("tip", "Saves the draft", target).into_any_element()
    });
    press(cx, "tab");
    cx.run_until_parked();
    assert_eq!(texts(&tree(cx), "Saves the draft"), 1);
}

#[gpui::test]
fn the_text_of_a_rich_tooltip_is_read(cx: &mut TestAppContext) {
    let (_, cx) = overlay::show(cx, |state, anchor, _, dismiss| {
        RichTooltip::new(
            state,
            anchor,
            "Auto-delete",
            "After 30 days.",
            move |e, w, app| {
                dismiss(e, w, app);
            },
        )
        .into()
    });
    assert_eq!(texts(&tree(cx), "After 30 days."), 1);
}

#[gpui::test]
fn the_month_of_a_date_picker_is_read(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        let names = DateNames {
            months: ["January"; 12].map(Into::into),
            weekdays: ["Day"; 7].map(Into::into),
            short_weekdays: ["D"; 7].map(Into::into),
            previous_month: "Previous".into(),
            next_month: "Next".into(),
            today: "today".into(),
        };
        let month = Month::new(2026, 1).expect("a month");
        DatePicker::new("date", "Departure", month, names)
            .title(|_| "Winter 2026".into())
            .into_any_element()
    });
    assert_eq!(texts(&tree(cx), "Winter 2026"), 1);
}

#[gpui::test]
fn the_help_of_a_select_is_in_its_name(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        Select::new("size", "Size")
            .supporting("In centimetres")
            .into_any_element()
    });
    crate::material::conformance::node(&tree(cx), "Size, In centimetres");
}

#[gpui::test]
fn the_line_under_a_step_is_in_its_name(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        FlowStepper::new("order", "Order")
            .step(Step::new("Address").supporting("Where to send it"))
            .step(Step::new("Payment").supporting("Card").done("done"))
            .into_any_element()
    });
    let nodes = tree(cx);
    crate::material::conformance::node(&nodes, "Address, Where to send it");
    crate::material::conformance::node(&nodes, "Payment, done, Card");
}

#[gpui::test]
fn the_header_of_a_menu_is_read(cx: &mut TestAppContext) {
    struct Open(OverlayState, MenuAnchor);
    impl Render for Open {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let menu = Menu::new(&self.0, &self.1, "Actions", |_, _, _| {}).header("Sort by");
            OverlayHost::new(self.1.wrap(div())).overlay(menu)
        }
    }
    let (page, cx) = open(cx, |_, cx| Open(OverlayState::new(cx), MenuAnchor::new()));
    cx.update(|window, cx| {
        page.update(cx, |this, cx| {
            this.0.open(window, cx);
            cx.notify();
        });
    });
    cx.run_until_parked();
    assert_eq!(texts(&tree(cx), "Sort by"), 1);
}

#[gpui::test]
fn the_headline_of_a_drawer_is_read(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        NavigationDrawer::new("places", "Places")
            .headline("Folders")
            .into_any_element()
    });
    assert_eq!(texts(&tree(cx), "Folders"), 1);
}

#[gpui::test]
fn the_formatted_value_of_a_slider_is_its_value(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        Slider::new("volume", "Volume")
            .bounds(0.0, 100.0)
            .value(50.0)
            .value_label(|value| format!("{value:.0} %").into())
            .into_any_element()
    });
    let node = crate::material::conformance::node(&tree(cx), "Volume");
    assert_eq!(node["value"], "50 %");
}

#[gpui::test]
fn the_texts_given_to_glass_are_read(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        let ink = gpui::black();
        div()
            .child(glass::button_plain("Later", false))
            .child(glass::button_tinted("Danger", 0.0, 0.7, 0.5))
            .child(glass::notification(
                "*", "Mail", "Mail", "now", ink, ink, false,
            ))
            .child(glass::settings_row(
                "*",
                "Wi-Fi",
                Some("Home"),
                false,
                ink,
                ink,
                false,
            ))
            .child(glass::slider_row("Volume", "*", 0.5, 0, ink, false))
            .into_any_element()
    });
    let nodes = tree(cx);
    for text in ["Later", "Danger", "now", "Wi-Fi", "Home", "Volume", "50%"] {
        assert_eq!(texts(&nodes, text), 1, "{text}");
    }
    assert_eq!(texts(&nodes, "Mail"), 2, "the app and the message");
}

#[gpui::test]
fn a_text_inside_a_longer_word_of_the_name_is_still_read(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        Card::new("room", "Room 12")
            .title("Room")
            .body("1")
            .into_any_element()
    });
    let nodes = tree(cx);
    assert_eq!(texts(&nodes, "1"), 1);
    assert_eq!(texts(&nodes, "Room"), 0);
}

/// Two equal ids would stop the test here, as in a debug build.
#[gpui::test]
fn rows_of_glass_with_the_same_detail_are_both_read(cx: &mut TestAppContext) {
    let cx = drawn(cx, || {
        let ink = gpui::black();
        div()
            .children(
                ["Wi-Fi", "Bluetooth"].map(|title| {
                    glass::settings_row("*", title, Some("Off"), false, ink, ink, false)
                }),
            )
            .children(
                ["Volume", "Light"].map(|label| glass::slider_row(label, "*", 0.5, 0, ink, false)),
            )
            .into_any_element()
    });
    let nodes = tree(cx);
    assert_eq!(texts(&nodes, "Off"), 2);
    assert_eq!(texts(&nodes, "50%"), 2);
}
