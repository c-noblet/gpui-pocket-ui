#![expect(clippy::arithmetic_side_effects, reason = "test positions and sizes")]

use std::time::Duration;

use gpui::{
    Bounds, Context, Modifiers, MouseButton, Pixels, Render, TestAppContext, TouchPhase,
    VisualTestContext, Window, div, point, px, size,
};

use super::*;
use crate::a11y::probe;
use crate::icon::CLOSE;
use crate::material::button_group::SplitButton;
use crate::test_support::{Count, filled, open, press, swipe, tap, touch, touch_tap, tree};
use crate::theme::Appearance;

/// Past the 500 ms of a long press.
const HELD: Duration = Duration::from_millis(600);

type Draw = fn() -> Button;

struct Page {
    draw: Draw,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(320.0))
            .flex()
            .flex_col()
            .items_start()
            .child((self.draw)())
    }
}

fn show(cx: &mut TestAppContext, appearance: Appearance, draw: Draw) -> &mut VisualTestContext {
    let (_, cx) = open(cx, |_, cx| {
        let mut theme = Theme::get(cx);
        theme.appearance = appearance;
        cx.set_global(theme);
        Page { draw }
    });
    cx
}

/// The colours of the outlines that are painted.
fn outlines(cx: &mut VisualTestContext) -> Vec<Hsla> {
    cx.update(|window, _| {
        window
            .painted_quads()
            .iter()
            .filter(|quad| quad.border_widths.top.as_f32() > 0.0)
            .map(|quad| quad.border_color)
            .collect()
    })
}

fn of(appearance: Appearance) -> Colors {
    if appearance == Appearance::Dark {
        Colors::dark()
    } else {
        Colors::light()
    }
}

const APPEARANCES: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

#[gpui::test]
fn destructive_is_painted_in_the_error_colours(cx: &mut TestAppContext) {
    for appearance in APPEARANCES {
        let c = of(appearance);
        let plain = show(cx, appearance, || Button::new("b", "Delete"));
        assert!(!filled(plain, c.primary).is_empty());
        let full = show(cx, appearance, || Button::new("b", "Delete").destructive());
        assert!(!filled(full, c.error).is_empty());
        let lined = show(cx, appearance, || {
            Button::new("b", "Delete")
                .variant(Variant::Outlined)
                .destructive()
        });
        assert!(outlines(lined).contains(&c.error));
    }
}

#[test]
fn destructive_covers_every_variant_and_toggle() {
    for c in [Colors::light(), Colors::dark()] {
        let of = |variant, icon_only, selected| {
            let paint = paint(variant, icon_only, selected, true, &c);
            (paint.fill, paint.content, paint.outline)
        };
        let low = Some(c.surface_container_highest);
        for icon_only in [false, true] {
            assert_eq!(
                of(Variant::Filled, icon_only, None),
                (Some(c.error), c.on_error, None)
            );
            assert_eq!(
                of(Variant::Filled, icon_only, Some(false)),
                (low, c.error, None)
            );
            assert_eq!(
                of(Variant::Tonal, icon_only, Some(true)),
                (Some(c.error_container), c.on_error_container, None)
            );
            assert_eq!(
                of(Variant::Tonal, icon_only, Some(false)),
                (low, c.error, None)
            );
            assert_eq!(
                of(Variant::Elevated, icon_only, None),
                (Some(c.surface_container_low), c.error, None)
            );
            assert_eq!(
                of(Variant::Outlined, icon_only, None),
                (None, c.error, Some(c.error))
            );
            assert_eq!(
                of(Variant::Outlined, icon_only, Some(true)),
                (Some(c.error), c.on_error, None)
            );
            assert_eq!(of(Variant::Text, icon_only, None), (None, c.error, None));
        }
        let grey = Button::new("b", "Delete").destructive().disabled(true);
        assert_eq!(
            grey.paint(&c).content,
            c.on_surface.opacity(DISABLED_CONTENT)
        );
    }
}

#[test]
fn fill_is_for_an_outlined_button_that_is_not_on() {
    let c = Colors::light();
    let fill = |button: Button| button.fill(|chosen| chosen.surface_dim).paint(&c).fill;
    let outlined = || Button::new("b", "Skip").variant(Variant::Outlined);

    assert_eq!(outlined().paint(&c).fill, None);
    assert_eq!(fill(outlined()), Some(c.surface_dim));
    assert_eq!(fill(outlined().selected(false)), Some(c.surface_dim));
    assert_eq!(fill(outlined().selected(true)), Some(c.inverse_surface));
    assert_eq!(fill(Button::new("b", "Save")), Some(c.primary));
    assert_eq!(
        fill(outlined().disabled(true)),
        Some(c.on_surface.opacity(DISABLED_FILL))
    );
}

#[gpui::test]
fn fill_is_painted_in_both_appearances(cx: &mut TestAppContext) {
    for appearance in APPEARANCES {
        let cx = show(cx, appearance, || {
            Button::new("b", "Skip")
                .variant(Variant::Outlined)
                .fill(|c| c.surface_container_high)
        });
        assert!(!filled(cx, of(appearance).surface_container_high).is_empty());
    }
}

/// The box filled by the one button of the page.
fn drawn(cx: &mut TestAppContext, draw: Draw) -> Bounds<Pixels> {
    let cx = show(cx, Appearance::Light, draw);
    filled(cx, Colors::light().primary)[0]
}

#[gpui::test]
fn full_width_widens_what_is_drawn(cx: &mut TestAppContext) {
    let hugging = drawn(cx, || Button::new("b", "Save"));
    assert!(hugging.size.width < px(160.0), "{hugging:?}");

    let wide = drawn(cx, || Button::new("b", "Save").full_width());
    assert_eq!(wide.size.width, px(312.0));
}

#[gpui::test]
fn height_is_40_unless_given(cx: &mut TestAppContext) {
    let default = drawn(cx, || Button::new("b", "Save"));
    assert_eq!(default.size.height, px(40.0));

    let tall = drawn(cx, || Button::new("b", "Save").height(56.0));
    assert_eq!(tall.size.height, px(56.0));
    let low = drawn(cx, || Button::new("b", "Save").height(24.0));
    assert_eq!(low.size.height, px(24.0));

    let square = drawn(cx, || {
        Button::icon("i", Icon::new(CLOSE, "Close"))
            .variant(Variant::Filled)
            .height(64.0)
            .full_width()
    });
    assert_eq!(square.size, size(px(64.0), px(64.0)));
}

#[gpui::test]
fn the_target_stays_48_dp_and_grows_with_the_height(cx: &mut TestAppContext) {
    let small = show(cx, Appearance::Light, || Button::new("b", "A").height(24.0));
    let low = small.debug_bounds("b").unwrap().size;
    assert!(low.height >= px(48.0) && low.width >= px(48.0), "{low:?}");

    let tall = show(cx, Appearance::Light, || Button::new("b", "A").height(72.0));
    assert_eq!(tall.debug_bounds("b").unwrap().size.height, px(80.0));
}

#[gpui::test]
fn large_text_wraps_a_wide_low_button_inside_its_box(cx: &mut TestAppContext) {
    let cx = show(cx, Appearance::Light, || {
        Button::new("b", "Enregistrer les modifications et fermer la fenêtre")
            .destructive()
            .full_width()
            .height(32.0)
    });
    let small = cx.debug_bounds("b").unwrap();
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();
    let large = cx.debug_bounds("b").unwrap();

    assert!(large.right() <= px(320.0), "{large:?}");
    assert!(large.size.height > small.size.height, "{small:?} {large:?}");
}

#[gpui::test]
fn a_destructive_split_button_has_both_halves_in_error(cx: &mut TestAppContext) {
    struct Split;
    impl Render for Split {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(SplitButton::new("s", "Delete", "More").destructive())
        }
    }
    let (_, cx) = open(cx, |_, _| Split);
    cx.update(|window, _| window.refresh());
    let c = cx.update(|window, cx| Theme::colors(window, cx));

    let halves: Vec<_> = ["s", "s-more"]
        .map(|id| cx.debug_bounds(id).unwrap())
        .into();
    let error = filled(cx, c.error);
    for half in halves {
        assert!(error.iter().any(|quad| half.contains(&quad.center())));
    }
    assert!(filled(cx, c.primary).is_empty());
}

#[derive(Default, Clone)]
struct Runs {
    clicks: Count,
    holds: Count,
}

struct Holding {
    runs: Runs,
    disabled: bool,
}

impl Render for Holding {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (clicks, holds) = (self.runs.clicks.clone(), self.runs.holds.clone());
        div()
            .id("scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_start()
            .child(
                Button::new("play", "Play")
                    .disabled(self.disabled)
                    .on_click(move |_, _, _| clicks.add())
                    .on_long_press("Play from the start", move |event, _, _| {
                        assert!(matches!(event, ClickEvent::Keyboard(_)) || event.is_secondary());
                        holds.add();
                    }),
            )
            .child(div().flex_none().h(px(2000.0)))
    }
}

fn holding(cx: &mut TestAppContext, disabled: bool) -> (Runs, &mut VisualTestContext) {
    let runs = Runs::default();
    let seen = runs.clone();
    let (_, cx) = open(cx, |_, _| Holding { runs, disabled });
    (seen, cx)
}

fn wait(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(HELD);
    cx.run_until_parked();
}

fn counts(runs: &Runs) -> (usize, usize) {
    (runs.clicks.get(), runs.holds.get())
}

fn center(cx: &mut VisualTestContext) -> gpui::Point<Pixels> {
    cx.debug_bounds("play").unwrap().center()
}

#[gpui::test]
fn a_held_finger_runs_the_long_press_and_lifting_does_not_click(cx: &mut TestAppContext) {
    let (runs, cx) = holding(cx, false);
    let at = center(cx);

    touch(cx, TouchPhase::Started, at);
    wait(cx);
    assert_eq!(counts(&runs), (0, 1));
    touch(cx, TouchPhase::Ended, at);
    assert_eq!(counts(&runs), (0, 1));

    touch_tap(cx, "play");
    wait(cx);
    assert_eq!(counts(&runs), (1, 1));
}

#[gpui::test]
fn a_finger_that_moves_scrolls_and_runs_nothing(cx: &mut TestAppContext) {
    let (runs, cx) = holding(cx, false);
    let before = cx.debug_bounds("play").unwrap();

    swipe(cx, before.center(), px(-200.0));
    wait(cx);

    assert!(cx.debug_bounds("play").unwrap().top() < before.top());
    assert_eq!(counts(&runs), (0, 0));
}

#[gpui::test]
fn a_mouse_held_still_runs_the_long_press_without_a_click(cx: &mut TestAppContext) {
    let (runs, cx) = holding(cx, false);
    let at = center(cx);
    let none = Modifiers::none();

    cx.simulate_mouse_down(at, MouseButton::Left, none);
    wait(cx);
    cx.simulate_mouse_up(at, MouseButton::Left, none);
    assert_eq!(counts(&runs), (0, 1));

    tap(cx, "play");
    wait(cx);
    assert_eq!(counts(&runs), (1, 1));
}

#[gpui::test]
fn a_mouse_that_moves_away_is_not_held(cx: &mut TestAppContext) {
    let (runs, cx) = holding(cx, false);
    let at = center(cx);

    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        at + point(px(20.0), px(0.0)),
        MouseButton::Left,
        Modifiers::none(),
    );
    wait(cx);

    assert_eq!(runs.holds.get(), 0);
}

#[gpui::test]
fn shift_enter_and_menu_run_the_long_press(cx: &mut TestAppContext) {
    let (runs, cx) = holding(cx, false);

    press(cx, "tab");
    press(cx, "shift-enter");
    assert_eq!(counts(&runs), (0, 1));
    press(cx, "menu");
    assert_eq!(counts(&runs), (0, 2));
    press(cx, "enter");
    assert_eq!(counts(&runs), (1, 2));
}

#[gpui::test]
fn a_screen_reader_finds_the_long_press_as_a_button(cx: &mut TestAppContext) {
    let (runs, cx) = holding(cx, false);

    let nodes = tree(cx);

    let spoken = nodes
        .iter()
        .find(|n| n["label"] == "Play from the start")
        .unwrap();
    assert_eq!(spoken["role"], "Button");
    assert!(spoken["on_action"].to_string().contains("Click"));
    // Touches go through its node.
    let target = cx.debug_bounds("play").unwrap();
    let low = point(target.center().x, target.bottom() - px(2.0));
    cx.simulate_click(low, Modifiers::none());
    assert_eq!(counts(&runs), (1, 0));
}

#[gpui::test]
fn on_android_the_long_press_is_on_the_buttons_own_node(cx: &mut TestAppContext) {
    let _android = probe::android();
    let (runs, cx) = holding(cx, false);

    let nodes = tree(cx);

    assert!(nodes.iter().all(|n| n["label"] != "Play from the start"));
    let button = nodes.iter().find(|n| n["label"] == "Play").unwrap();
    let actions = button["on_action"].to_string();
    assert!(actions.contains("ShowContextMenu"), "{actions}");
    assert!(actions.contains("Click"), "{actions}");
    let declared = probe::declared("Play").unwrap();
    assert!(declared.actions.is_empty());
    let (label, run) = declared.long_press.unwrap();
    assert_eq!(label, "Play from the start");
    cx.update(|window, cx| run(&ClickEvent::default(), window, cx));
    assert_eq!(counts(&runs), (0, 1));
}

#[gpui::test]
fn a_disabled_button_has_no_long_press(cx: &mut TestAppContext) {
    let (runs, cx) = holding(cx, true);
    let at = center(cx);

    touch(cx, TouchPhase::Started, at);
    wait(cx);
    touch(cx, TouchPhase::Ended, at);

    assert_eq!(counts(&runs), (0, 0));
    assert!(tree(cx).iter().all(|n| n["label"] != "Play from the start"));
}

#[test]
fn content_colours_label_and_icon_unless_disabled_destructive_or_on() {
    let c = Colors::light();
    let quiet = |colors: &Colors| colors.on_surface_variant;
    let painted = |button: Button| button.content(|colors| colors.tertiary).themed(quiet, &c);
    let close = || Button::icon("close", Icon::new(CLOSE, "Close"));
    assert_eq!(painted(Button::new("b", "Skip")).content, c.tertiary);
    assert_eq!(painted(close()).content, c.tertiary);
    let grey = c.on_surface.opacity(0.38);
    assert_eq!(painted(close().disabled(true)).content, grey);
    assert_eq!(painted(close().destructive()).content, c.error);
    let on = Button::new("b", "Bold").selected(true);
    assert_eq!(painted(on).content, c.on_primary);
}
