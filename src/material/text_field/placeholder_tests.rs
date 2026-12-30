//! A placeholder that does not fit a field of one line.

use gpui::{
    Bounds, Context, Edges, Entity, EntityInputHandler, Pixels, Render, TestAppContext,
    VisualTestContext, Window, WindowInsets, div, point, prelude::*, px, size,
};

use super::{Kind, TextField, Variant};
use crate::material::Dialog;
use crate::material::conformance::node;
use crate::overlay::{OverlayHost, OverlayState};
use crate::test_support::{open, touch_tap, tree};

const HINT: &str = "Nom (le magasin)";
const LONG: &str = "Nom (le magasin), ou celui de la personne qui a fait les courses";

type Make = fn(&mut Context<Page>) -> Entity<TextField>;

/// The field in a narrow column, or in a dialog over the page.
struct Page {
    field: Entity<TextField>,
    dialog: Option<OverlayState>,
    keyboard: f32,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let insets = WindowInsets {
            ime: Edges {
                bottom: px(self.keyboard),
                ..Edges::default()
            },
            ..WindowInsets::default()
        };
        let column = div()
            .w(px(240.0))
            .children(self.dialog.is_none().then(|| self.field.clone()));
        let dialog = self.dialog.as_ref().map(|state| {
            Dialog::new(state, "Rename", |_, _, _| {})
                .child(self.field.clone())
                .confirm("Rename", |_, _, _| {})
        });
        let mut host = OverlayHost::new(div().size_full().child(column)).insets(insets);
        if let Some(dialog) = dialog {
            host = host.overlay(dialog);
        }
        host
    }
}

struct Shown<'a> {
    cx: &'a mut VisualTestContext,
    page: Entity<Page>,
    field: Entity<TextField>,
}

fn show(cx: &mut TestAppContext, dialog: bool, make: Make) -> Shown<'_> {
    let (page, cx) = open(cx, |_, cx| Page {
        field: make(cx),
        dialog: dialog.then(|| OverlayState::new(cx)),
        keyboard: 0.0,
    });
    cx.simulate_resize(size(px(360.0), px(640.0)));
    let field = page.read_with(cx, |page, _| page.field.clone());
    let mut shown = Shown { cx, page, field };
    shown.draw();
    shown
}

impl Shown<'_> {
    fn draw(&mut self) {
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    fn large_text(&mut self) {
        self.cx.update(|window, _| window.set_rem_size(px(32.0)));
        self.draw();
    }

    fn bounds(&mut self, id: &'static str) -> Bounds<Pixels> {
        self.cx.debug_bounds(id).expect("not drawn")
    }

    fn texts(&mut self) -> (usize, Vec<String>) {
        self.field.read_with(self.cx, |field, _| {
            (field.frame.shaped.rows(), field.frame.shaped.texts())
        })
    }

    fn set_text(&mut self, text: &'static str) {
        let field = self.field.clone();
        self.cx.update(|window, app| {
            field.update(app, |field, field_cx| {
                field.set_text(text, window, field_cx)
            });
        });
        self.draw();
    }
}

fn low(cx: &mut Context<Page>) -> Entity<TextField> {
    cx.new(|cx| {
        TextField::new("f", "Name", cx)
            .hide_label()
            .height(48.0)
            .placeholder(HINT)
    })
}

fn long(cx: &mut Context<Page>) -> Entity<TextField> {
    cx.new(|cx| TextField::new("f", "Name", cx).placeholder(LONG))
}

#[gpui::test]
fn a_long_placeholder_is_one_line_ending_in_an_ellipsis(cx: &mut TestAppContext) {
    let makes: [Make; 3] = [
        long,
        |page| {
            page.new(|own| {
                TextField::new("f", "Name", own)
                    .kind(Kind::Secret)
                    .placeholder(LONG)
            })
        },
        |page| page.new(|own| TextField::search_bar("f", LONG, own)),
    ];
    for make in makes {
        let mut app = show(cx, false, make);
        for _ in 0..2 {
            let (rows, texts) = app.texts();
            assert_eq!(rows, 1, "{texts:?}");
            assert!(texts[0].ends_with('…'), "{texts:?}");
            app.large_text();
        }
    }
}

#[gpui::test]
fn the_empty_field_is_as_high_as_the_typed_one_at_200_percent(cx: &mut TestAppContext) {
    for make in [low as Make, long] {
        let mut app = show(cx, false, make);
        app.large_text();
        let empty = app.bounds("f-box").size.height;
        app.set_text("a");
        assert_eq!(app.bounds("f-box").size.height, empty);
    }
}

#[gpui::test]
fn a_placeholder_that_fits_is_whole(cx: &mut TestAppContext) {
    let mut app = show(cx, false, low);
    assert_eq!(app.texts(), (1, vec![HINT.to_owned()]));
}

#[gpui::test]
fn a_multiline_field_still_wraps_its_placeholder(cx: &mut TestAppContext) {
    let mut app = show(cx, false, |cx| {
        cx.new(|cx| {
            TextField::new("f", "Name", cx)
                .kind(Kind::Multiline)
                .placeholder(LONG)
        })
    });
    let (rows, texts) = app.texts();
    assert!(rows > 1, "{texts:?}");
    assert_eq!(texts, [LONG]);
}

#[gpui::test]
fn screen_readers_get_the_whole_placeholder(cx: &mut TestAppContext) {
    let app = show(cx, false, long);
    let nodes = tree(app.cx);
    assert_eq!(node(&nodes, "Name")["placeholder"], LONG);
}

#[gpui::test]
fn the_caret_stays_at_the_start_of_an_empty_field(cx: &mut TestAppContext) {
    let mut app = show(cx, false, long);
    app.large_text();
    touch_tap(app.cx, "f");
    app.draw();
    app.field.read_with(app.cx, |field, _| {
        assert_eq!(field.editor.caret(), 0);
        assert_eq!(field.window_position(0), field.frame.bounds.origin);
        assert_eq!(field.scroll, point(px(0.0), px(0.0)));
    });
}

#[gpui::test]
fn a_composition_starts_and_ends_on_an_empty_field(cx: &mut TestAppContext) {
    let mut app = show(cx, false, |cx| {
        cx.new(|cx| {
            TextField::new("f", "Name", cx)
                .variant(Variant::Outlined)
                .placeholder(LONG)
        })
    });
    touch_tap(app.cx, "f");
    let field = app.field.clone();
    for (typed, shown) in [("に", "に"), ("", "…")] {
        app.cx.update(|window, app_cx| {
            field.update(app_cx, |field, field_cx| {
                field.replace_and_mark_text_in_range(None, typed, None, window, field_cx);
            });
        });
        app.draw();
        let (rows, texts) = app.texts();
        assert!(rows == 1 && texts[0].ends_with(shown), "{texts:?}");
    }
}

#[gpui::test]
fn an_empty_field_of_a_dialog_is_not_cut_with_the_keyboard_up(cx: &mut TestAppContext) {
    let mut app = show(cx, true, low);
    // Narrow enough that the hint does not fit at 200 %.
    app.cx.simulate_resize(size(px(240.0), px(640.0)));
    app.large_text();
    app.cx.update(|window, app_cx| {
        app.page.update(app_cx, |page, page_cx| {
            page.dialog
                .as_mut()
                .expect("a dialog")
                .open(window, page_cx);
            page_cx.notify();
        });
    });
    app.draw();
    touch_tap(app.cx, "f");
    app.page.update(app.cx, |page, page_cx| {
        page.keyboard = 300.0;
        page_cx.notify();
    });
    app.draw();
    app.draw();
    let (rows, texts) = app.texts();
    assert!(rows == 1 && texts[0].ends_with('…'), "{texts:?}");
    let (scroll, field) = (app.bounds("dialog-scroll"), app.bounds("f-box"));
    // One line of 48 and the room of a box of 48, as with text typed in it.
    assert_eq!(field.size.height, px(72.0));
    assert!(
        field.top() >= scroll.top() && field.bottom() <= scroll.bottom(),
        "{field:?} {scroll:?}"
    );
}
