//! `Theme::text`, on the Components that follow it.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated,
    reason = "test sizes and cases"
)]

use gpui::{
    Bounds, Context, Pixels, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
};

use crate::icon::CLOSE;
use crate::material::segmented::SegmentedButton;
use crate::material::{Button, Dialog, Fab, SimpleDialog, SplitButton, Variant};
use crate::overlay::{Overlay, OverlayHost, OverlayState};
use crate::test_support::{filled, open};
use crate::theme::{ButtonText, Colors, DialogTitle, Theme};

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(360.0))
            .flex()
            .flex_col()
            .items_start()
            .child(Button::new("plain", "Save"))
            .child(Button::new("outlined", "Save").variant(Variant::Outlined))
            .child(Button::new("icon", "Save").leading_icon(CLOSE))
            .child(SplitButton::new("split", "Save", "More"))
            .child(SegmentedButton::new("segments", "Period").segment("Day"))
            .child(Fab::extended("fab", "Compose a message"))
    }
}

const IDS: [&str; 6] = ["plain", "outlined", "icon", "split", "segments-0", "fab"];

fn show(cx: &mut TestAppContext, button: ButtonText, rem: f32) -> &mut VisualTestContext {
    let (_, cx) = open(cx, |_, cx| {
        let mut theme = Theme::get(cx);
        theme.text.button = button;
        cx.set_global(theme);
        Page
    });
    cx.update(|window, _| {
        window.set_rem_size(px(rem));
        window.refresh();
    });
    cx.run_until_parked();
    cx
}

fn bounds(cx: &mut VisualTestContext) -> [Bounds<Pixels>; 6] {
    IDS.map(|id| cx.debug_bounds(id).expect("not drawn"))
}

fn large() -> ButtonText {
    ButtonText {
        size: 16.0,
        line: 24.0,
        weight: gpui::FontWeight::SEMIBOLD,
        ..ButtonText::default()
    }
}

/// The height of what the first button draws.
fn drawn_height(cx: &mut VisualTestContext) -> Pixels {
    let primary = Colors::light().primary;
    filled(cx, primary).first().expect("no fill").size.height
}

#[test]
fn the_default_button_label_is_material() {
    let text = ButtonText::default();
    assert_eq!([text.size, text.line, text.icon], [14.0, 20.0, 18.0]);
    assert_eq!(text.weight, gpui::FontWeight::MEDIUM);
    assert_eq!(Theme::default().text.button, text);
}

#[gpui::test]
fn a_larger_label_widens_without_growing_a_button_it_fits(cx: &mut TestAppContext) {
    let small = bounds(show(cx, ButtonText::default(), 16.0));
    let cx = show(cx, large(), 16.0);
    let big = bounds(cx);
    for ((id, small), big) in IDS.iter().zip(small).zip(big) {
        assert_eq!(big.size.height, small.size.height, "{id}");
        assert!(big.size.width >= small.size.width, "{id}");
    }
    assert!(big[0].size.width > small[0].size.width);
    assert!(big[5].size.width > small[5].size.width);
    assert_eq!(drawn_height(cx), px(40.0));
}

#[gpui::test]
fn a_label_that_does_not_fit_makes_the_button_taller(cx: &mut TestAppContext) {
    let tall = ButtonText {
        line: 48.0,
        ..ButtonText::default()
    };
    let cx = show(cx, tall, 16.0);
    assert_eq!(drawn_height(cx), px(48.0));
}

#[gpui::test]
fn the_label_follows_the_text_size(cx: &mut TestAppContext) {
    let small = bounds(show(cx, large(), 16.0));
    let big = bounds(show(cx, large(), 32.0));
    for ((id, small), big) in IDS.iter().zip(small).zip(big) {
        assert!(big.size.height > small.size.height, "{id}");
    }
}

#[gpui::test]
fn the_leading_icon_size_is_the_themes(cx: &mut TestAppContext) {
    let small = bounds(show(cx, ButtonText::default(), 16.0));
    let wide = ButtonText {
        icon: 30.0,
        ..ButtonText::default()
    };
    let big = bounds(show(cx, wide, 16.0));
    assert_eq!(big[2].size.width - small[2].size.width, px(12.0));
    assert_eq!(big[0].size.width, small[0].size.width);
}

struct Titled {
    state: OverlayState,
    simple: bool,
}

impl Render for Titled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let overlay: Overlay = if self.simple {
            SimpleDialog::new(&self.state, "Title", |_, _, _| {}).into()
        } else {
            Dialog::new(&self.state, "Title", |_, _, _| {}).into()
        };
        OverlayHost::new(div().size_full()).overlay(overlay)
    }
}

fn title_height(cx: &mut TestAppContext, title: DialogTitle, simple: bool, rem: f32) -> Pixels {
    let (page, cx) = open(cx, |_, cx| {
        let mut theme = Theme::get(cx);
        theme.text.dialog_title = title;
        cx.set_global(theme);
        Titled {
            state: OverlayState::new(cx),
            simple,
        }
    });
    cx.update(|window, app| {
        window.set_rem_size(px(rem));
        page.update(app, |page, cx| page.state.open(window, cx));
        window.refresh();
    });
    cx.run_until_parked();
    cx.debug_bounds("dialog-title")
        .expect("no title")
        .size
        .height
}

#[gpui::test]
fn both_dialogs_take_the_title_of_the_theme(cx: &mut TestAppContext) {
    let material = DialogTitle::default();
    assert_eq!([material.size, material.line], [24.0, 32.0]);
    assert_eq!(material.weight, gpui::FontWeight::NORMAL);
    let small = DialogTitle {
        size: 18.0,
        line: 24.0,
        ..material
    };
    for simple in [false, true] {
        // The simple dialog pads its title by 16 below.
        let below = if simple { px(16.0) } else { px(0.0) };
        assert_eq!(title_height(cx, material, simple, 16.0), px(32.0) + below);
        assert_eq!(title_height(cx, small, simple, 16.0), px(24.0) + below);
        assert_eq!(title_height(cx, small, simple, 32.0), px(48.0) + below);
    }
}
