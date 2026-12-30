//! `fill`, `hide_label` and `height`, on the field and on the Components that look like it.

#![expect(clippy::arithmetic_side_effects, reason = "test positions and sizes")]

use gpui::{
    Bounds, Context, Entity, FocusHandle, Focusable, Pixels, Point, Render, TestAppContext,
    TouchPhase, VisualTestContext, Window, div, point, prelude::*, px, size,
};

use super::{Kind, TextField, Variant};
use crate::icon::{CLOSE, Icon, SEARCH};
use crate::material::conformance::node;
use crate::material::{Button, CodeInput, Select};
use crate::test_support::{filled, open, touch, tree};
use crate::theme::{Appearance, Colors, Theme};

type Make = fn(&mut Context<Page>) -> Entity<TextField>;

/// One field in a column, with a button beside it when asked. The page tracks a focus of its
/// own, as an overlay does, and takes it on a press that nothing else claims.
struct Page {
    focus: FocusHandle,
    field: Entity<TextField>,
    width: f32,
    button: bool,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = div()
            .flex()
            .items_center()
            .w(px(self.width))
            .child(div().flex_1().min_w_0().child(self.field.clone()))
            .children(
                self.button
                    .then(|| Button::icon("go", Icon::new(SEARCH, "Go")).height(48.0)),
            );
        div()
            .track_focus(&self.focus)
            .size_full()
            .pt(px(100.0))
            .child(row)
    }
}

struct Shown<'a> {
    cx: &'a mut VisualTestContext,
    field: Entity<TextField>,
    page: Entity<Page>,
}

fn show(cx: &mut TestAppContext, appearance: Appearance, make: Make) -> Shown<'_> {
    let (page, cx) = open(cx, |_, cx| {
        let mut theme = Theme::get(cx);
        theme.appearance = appearance;
        cx.set_global(theme);
        Page {
            focus: cx.focus_handle(),
            field: make(cx),
            width: 320.0,
            button: false,
        }
    });
    cx.simulate_resize(size(px(393.0), px(640.0)));
    cx.run_until_parked();
    let field = page.read_with(cx, |page, _| page.field.clone());
    Shown { cx, field, page }
}

fn light(app: &mut TestAppContext, make: Make) -> Shown<'_> {
    show(app, Appearance::Light, make)
}

impl Shown<'_> {
    fn draw(&mut self) {
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    fn bounds(&mut self, id: &'static str) -> Bounds<Pixels> {
        self.cx.debug_bounds(id).expect("not drawn")
    }

    fn tap_at(&mut self, at: Point<Pixels>) {
        touch(self.cx, TouchPhase::Started, at);
        touch(self.cx, TouchPhase::Ended, at);
        self.draw();
    }

    fn caret_x(&mut self, offset: usize) -> Pixels {
        self.field
            .read_with(self.cx, |field, _| field.window_position(offset).x)
    }

    fn caret(&mut self) -> usize {
        self.field
            .read_with(self.cx, |field, _| field.editor.caret())
    }

    fn focused(&mut self) -> bool {
        let field = self.field.clone();
        self.cx
            .update(|window, cx| field.read(cx).focus_handle(cx).is_focused(window))
    }
}

macro_rules! make {
    ($($option:tt)*) => {
        |page: &mut Context<Page>| page.new(|field| TextField::new("f", "Name", field)$($option)*)
    };
}

#[gpui::test]
fn without_options_the_three_variants_keep_their_bounds(cx: &mut TestAppContext) {
    let filled_field = make!();
    let outlined = make!(.variant(Variant::Outlined));
    let search =
        |page: &mut Context<Page>| page.new(|field| TextField::search_bar("f", "Search", field));
    // The label, 4 dp and a box of 56; the search bar is the box alone.
    for (make, total) in [
        (filled_field as Make, 76.0),
        (outlined, 76.0),
        (search, 56.0),
    ] {
        let mut app = light(cx, make);
        assert_eq!(app.bounds("f-box").size, size(px(320.0), px(56.0)));
        assert_eq!(app.bounds("f-touch"), app.bounds("f-box"));
        assert_eq!(app.bounds("f").size.height, px(56.0));
        let root = app.bounds("f-touch").bottom() - px(100.0);
        assert_eq!(root, px(total));
    }
}

#[gpui::test]
fn a_height_sets_the_box_and_the_room_around_the_text(cx: &mut TestAppContext) {
    let cases: [(Make, f32, f32); 3] = [
        (make!(.height(48.0)), 48.0, 48.0),
        (make!(.height(40.0)), 40.0, 48.0),
        // 40 is the floor.
        (make!(.height(12.0)), 40.0, 48.0),
    ];
    for (make, drawn, target) in cases {
        let mut app = light(cx, make);
        assert_eq!(app.bounds("f-box").size.height, px(drawn));
        assert_eq!(app.bounds("f").size.height, px(drawn));
        assert_eq!(app.bounds("f-touch").size.height, px(target));
    }
}

#[gpui::test]
fn icons_do_not_make_a_low_box_taller(cx: &mut TestAppContext) {
    let make: Make = make!(
        .height(40.0)
        .leading_icon(SEARCH)
        .trailing(Icon::new(CLOSE, "Clear"), |_, _, _| {})
    );
    let mut app = light(cx, make);
    assert_eq!(app.bounds("f-box").size.height, px(40.0));
    let button = app.bounds("f-trailing");
    assert_eq!(button.size.height, px(48.0));
    assert_eq!(button.center().y, app.bounds("f-box").center().y);
}

#[gpui::test]
fn a_touch_just_off_a_low_box_places_the_caret(cx: &mut TestAppContext) {
    let mut app = light(cx, make!(.height(40.0).with_text("bonjour")));
    let (area, drawn) = (app.bounds("f-touch"), app.bounds("f-box"));
    assert!(area.top() < drawn.top() && area.bottom() > drawn.bottom());
    for y in [drawn.top() - px(2.0), drawn.bottom() + px(2.0)] {
        let x = app.caret_x(3) + px(1.0);
        app.tap_at(point(x, y));
        assert!(app.focused());
        assert_eq!(app.caret(), 3, "{y:?}");
    }
}

#[gpui::test]
fn a_tap_and_a_long_press_hit_the_text_at_40_and_48(cx: &mut TestAppContext) {
    let cases: [Make; 2] = [
        make!(.height(40.0).with_text("un deux")),
        make!(.height(48.0).with_text("un deux")),
    ];
    for make in cases {
        let mut app = light(cx, make);
        let text = app.bounds("f");
        let at = point(app.caret_x(4) + px(1.0), text.center().y);
        app.tap_at(at);
        assert_eq!(app.caret(), 4);
        touch(app.cx, TouchPhase::Started, at);
        app.cx
            .executor()
            .advance_clock(std::time::Duration::from_secs(1));
        app.cx.run_until_parked();
        touch(app.cx, TouchPhase::Ended, at);
        app.draw();
        app.field.read_with(app.cx, |field, _| {
            assert_eq!(field.editor.selected_text(), "deux");
            // The caret's line is inside the box.
            assert_eq!(field.frame.bounds.size.height, px(24.0));
            assert!(text.contains(&field.frame.bounds.center()));
        });
    }
}

#[gpui::test]
fn a_low_multiline_field_grows_and_keeps_the_caret_in_view(cx: &mut TestAppContext) {
    let mut app = light(cx, make!(.kind(Kind::Multiline).height(40.0)));
    let typed = app.field.clone();
    app.cx.update(|window, window_app| {
        typed.update(window_app, |input, inner| {
            input.focus(window, inner);
            input.set_text("a\nb\nc\nd\ne\nf\ng\nh", window, inner);
        });
    });
    app.draw();
    // Five lines and 8 dp above and below.
    assert_eq!(app.bounds("f-box").size.height, px(136.0));
    app.field.read_with(app.cx, |field, _| {
        let caret = field.window_position(field.editor.caret());
        assert!(caret.y >= field.frame.bounds.top());
        assert!(caret.y + field.frame.shaped.line_height <= field.frame.bounds.bottom());
    });
}

#[gpui::test]
fn large_text_makes_a_low_box_taller_and_stays_in_it(cx: &mut TestAppContext) {
    let make: Make =
        make!(.height(40.0).with_text("a text long enough to leave the box").fill(|c| c.surface));
    let mut app = light(cx, make);
    app.page.update(app.cx, |page, _| page.width = 240.0);
    app.cx.update(|window, _| window.set_rem_size(px(32.0)));
    app.draw();
    let drawn = app.bounds("f-box");
    // A line of 48 and 8 dp above and below.
    assert_eq!(drawn.size, size(px(240.0), px(64.0)));
    assert!(app.bounds("f").right() <= drawn.right());
}

#[gpui::test]
fn a_hidden_label_is_not_drawn_and_still_names_the_field(cx: &mut TestAppContext) {
    let make: Make = make!(.hide_label().supporting("Help"));
    let mut app = light(cx, make);
    assert_eq!(app.bounds("f-box").top(), px(100.0));
    let nodes = tree(app.cx);
    assert_eq!(node(&nodes, "Name")["role"], "TextInput");
    assert_eq!(node(&nodes, "Help")["role"], "Label");
}

#[gpui::test]
fn a_field_of_48_lines_up_with_a_button_of_48(cx: &mut TestAppContext) {
    let make: Make = make!(.hide_label().height(48.0).variant(Variant::Outlined).fill(|c| c.surface_container_lowest));
    let mut app = light(cx, make);
    app.page.update(app.cx, |page, context| {
        page.button = true;
        context.notify();
    });
    app.draw();
    let field = app.bounds("f-box");
    // What the button draws is 4 dp inside its target.
    let button = app.bounds("go").dilate(px(-4.0));
    assert_eq!(
        (field.top(), field.bottom()),
        (button.top(), button.bottom())
    );
}

#[gpui::test]
fn fill_is_painted_in_every_variant_and_both_appearances(cx: &mut TestAppContext) {
    let cases: [Make; 3] = [
        make!(.fill(|c| c.surface_container_lowest)),
        make!(.fill(|c| c.surface_container_lowest).variant(Variant::Outlined)),
        make!(.fill(|c| c.surface_container_lowest).variant(Variant::Search)),
    ];
    for (appearance, c) in [
        (Appearance::Light, Colors::light()),
        (Appearance::Dark, Colors::dark()),
    ] {
        for make in cases {
            let app = show(cx, appearance, make);
            assert!(!filled(app.cx, c.surface_container_lowest).is_empty());
        }
        let bare = show(cx, appearance, make!(.variant(Variant::Outlined)));
        assert!(filled(bare.cx, c.surface_container_lowest).is_empty());
        let grey = show(
            cx,
            appearance,
            make!(.variant(Variant::Outlined).fill(|roles| roles.surface).disabled(true)),
        );
        assert!(!filled(grey.cx, c.on_surface.opacity(0.04)).is_empty());
    }
}

/// A select and a code, plain or with every option.
struct Others {
    options: bool,
    code: Entity<CodeInput>,
}

impl Render for Others {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut select = Select::new("s", "Size").option("Small").selected(Some(0));
        if self.options {
            select = select
                .fill(|c| c.surface_container_lowest)
                .hide_label()
                .height(40.0);
        }
        div()
            .w(px(240.0))
            .flex()
            .flex_col()
            .child(select)
            .child(self.code.clone())
    }
}

fn others(
    cx: &mut TestAppContext,
    appearance: Appearance,
    options: bool,
) -> &mut VisualTestContext {
    let (_, cx) = open(cx, |window, cx| {
        let mut theme = Theme::get(cx);
        theme.appearance = appearance;
        cx.set_global(theme);
        let code = cx.new(|cx| {
            let code = CodeInput::new("c", "Code", 4, window, cx);
            if options {
                code.fill(|c| c.surface_bright)
            } else {
                code
            }
        });
        Others { options, code }
    });
    cx.run_until_parked();
    cx
}

#[gpui::test]
fn select_and_code_keep_their_look_without_options(cx: &mut TestAppContext) {
    let plain = others(cx, Appearance::Light, false);
    assert_eq!(plain.debug_bounds("s-box").unwrap().size.height, px(56.0));
    // The label, 4 dp, the box and the target around them.
    assert_eq!(plain.debug_bounds("s").unwrap().size.height, px(84.0));
    let c = Colors::light();
    assert!(filled(plain, c.surface_container_lowest).is_empty());
    assert!(filled(plain, c.surface_bright).is_empty());
}

#[gpui::test]
fn select_takes_the_three_options_and_code_takes_fill(cx: &mut TestAppContext) {
    for (appearance, c) in [
        (Appearance::Light, Colors::light()),
        (Appearance::Dark, Colors::dark()),
    ] {
        let cx = others(cx, appearance, true);
        assert_eq!(cx.debug_bounds("s-box").unwrap().size.height, px(40.0));
        assert_eq!(cx.debug_bounds("s").unwrap().size.height, px(48.0));
        // The same quad is listed once per frame drawn.
        let mut listed = filled(cx, c.surface_container_lowest);
        listed.dedup();
        assert_eq!(listed.len(), 1);
        let mut boxes = filled(cx, c.surface_bright);
        boxes.dedup();
        assert_eq!(boxes.len(), 4);
        assert_eq!(node(&tree(cx), "Size")["value"], "Small");

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let drawn = cx.debug_bounds("s-box").unwrap();
        assert!(
            drawn.size.height > px(40.0) && drawn.right() <= px(240.0),
            "{drawn:?}"
        );
    }
}
