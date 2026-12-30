//! Variants, children and the little room that a keyboard leaves.

#![expect(clippy::arithmetic_side_effects, reason = "test positions and sizes")]

use gpui::{
    Bounds, Context, Edges, Entity, Focusable, Modifiers, Pixels, Render, TestAppContext,
    VisualTestContext, WindowInsets, point, size,
};

use super::*;
use crate::material::TextField;
use crate::material::text_field::Variant as FieldVariant;
use crate::overlay::OverlayHost;
use crate::test_support::{Count, filled, open, press, swipe, touch_tap};
use crate::theme::Appearance;

type Options = fn(Dialog<'_>) -> Dialog<'_>;

struct Page {
    dialog: OverlayState,
    field: Option<Entity<TextField>>,
    body: SharedString,
    options: Options,
    insets: WindowInsets,
    dismissed: Count,
    confirmed: Count,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (dismissed, confirmed) = (self.dismissed.clone(), self.confirmed.clone());
        let mut dialog = Dialog::new(&self.dialog, "Rename", |_, _, _| {})
            .dismiss("Cancel", move |_, _, _| dismissed.add())
            .confirm("Save", move |_, _, _| confirmed.add());
        if !self.body.is_empty() {
            dialog = dialog.body(self.body.clone());
        }
        if let Some(field) = &self.field {
            dialog = dialog.child(field.clone());
        }
        OverlayHost::new(div())
            .insets(self.insets.clone())
            .overlay((self.options)(dialog))
    }
}

struct Setup {
    window: (f32, f32),
    field: bool,
    body: &'static str,
    ime: f32,
    options: Options,
    appearance: Appearance,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            window: (393.0, 851.0),
            field: false,
            body: "The text will be lost.",
            ime: 0.0,
            options: |dialog| dialog,
            appearance: Appearance::Light,
        }
    }
}

struct Shown<'a> {
    cx: &'a mut VisualTestContext,
    page: Entity<Page>,
}

fn show(cx: &mut TestAppContext, setup: Setup) -> Shown<'_> {
    let (page, cx) = open(cx, |_, context| {
        let mut theme = Theme::get(context);
        theme.appearance = setup.appearance;
        context.set_global(theme);
        let field = setup.field.then(|| {
            context.new(|field| {
                TextField::new("name", "Name", field)
                    .variant(FieldVariant::Outlined)
                    .hide_label()
                    .height(40.0)
            })
        });
        Page {
            dialog: OverlayState::new(context),
            field,
            body: setup.body.into(),
            options: setup.options,
            insets: WindowInsets::default(),
            dismissed: Count::default(),
            confirmed: Count::default(),
        }
    });
    cx.simulate_resize(size(px(setup.window.0), px(setup.window.1)));
    let mut shown = Shown { cx, page };
    shown.cx.update(|window, app| {
        shown.page.update(app, |drawn, inner| {
            drawn.dialog.open(window, inner);
            inner.notify();
        });
    });
    shown.cx.run_until_parked();
    if setup.ime > 0.0 {
        shown.keyboard(setup.ime);
    }
    shown
}

impl Shown<'_> {
    fn draw(&mut self) {
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    fn keyboard(&mut self, height: f32) {
        self.page.update(self.cx, |page, context| {
            page.insets.ime = Edges {
                bottom: px(height),
                ..Default::default()
            };
            context.notify();
        });
        self.draw();
        self.draw();
    }

    fn bounds(&mut self, id: &'static str) -> Bounds<Pixels> {
        self.cx.debug_bounds(id).expect("not drawn")
    }

    fn focus_field(&mut self) {
        touch_tap(self.cx, "name");
        self.draw();
        self.draw();
    }

    fn counts(&self) -> (usize, usize) {
        self.page.read_with(self.cx, |page, _| {
            (page.dismissed.get(), page.confirmed.get())
        })
    }
}

fn within(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
        && inner.left() >= outer.left()
        && inner.right() <= outer.right()
}

#[gpui::test]
fn without_options_the_bounds_are_material(cx: &mut TestAppContext) {
    let mut app = show(cx, Setup::default());
    // 24 around; inside: 24, title 32, 16, text 20, 16, actions 48, 24.
    let panel = app.bounds("overlay-panel");
    assert_eq!(panel.size, size(px(345.0), px(180.0)));
    assert_eq!(panel.origin, point(px(24.0), px(335.5)));
    let confirm = app.bounds("dialog-confirm");
    assert_eq!(confirm.right(), panel.right() - px(24.0));
    assert_eq!(confirm.bottom(), panel.bottom() - px(24.0));
    let c = Colors::light();
    assert!(filled(app.cx, c.primary).is_empty());
    assert!(filled(app.cx, c.error).is_empty());
}

#[gpui::test]
fn variants_and_destructive_are_painted_in_both_appearances(cx: &mut TestAppContext) {
    for (appearance, c) in [
        (Appearance::Light, Colors::light()),
        (Appearance::Dark, Colors::dark()),
    ] {
        let setup = |options| Setup {
            appearance,
            options,
            ..Setup::default()
        };
        let both = show(
            cx,
            setup(|dialog| {
                dialog
                    .confirm_variant(Variant::Filled)
                    .dismiss_variant(Variant::Tonal)
            }),
        );
        assert!(!filled(both.cx, c.surface_container_high).is_empty());
        assert!(!filled(both.cx, c.primary).is_empty());
        assert!(!filled(both.cx, c.secondary_container).is_empty());
        let gone = show(
            cx,
            setup(|dialog| dialog.destructive().confirm_variant(Variant::Filled)),
        );
        assert!(!filled(gone.cx, c.error).is_empty());
        assert!(filled(gone.cx, c.primary).is_empty());
    }
}

#[gpui::test]
fn a_field_in_it_takes_the_focus_and_the_text(cx: &mut TestAppContext) {
    let mut app = show(
        cx,
        Setup {
            field: true,
            ..Setup::default()
        },
    );
    app.focus_field();
    app.cx.simulate_input("Holidays");
    app.draw();
    let field = app.page.read_with(app.cx, |page, _| page.field.clone());
    let field = field.unwrap();
    app.cx.update(|window, context| {
        assert!(field.read(context).focus_handle(context).is_focused(window));
        assert_eq!(field.read(context).text(), "Holidays");
    });
}

#[gpui::test]
fn a_long_dialog_scrolls_and_keeps_its_actions(cx: &mut TestAppContext) {
    let mut app = show(
        cx,
        Setup {
            window: (360.0, 480.0),
            field: true,
            body: "Long text that goes on. Long text that goes on. Long text that goes on. \
                   Long text that goes on. Long text that goes on. Long text that goes on. \
                   Long text that goes on. Long text that goes on. Long text that goes on. \
                   Long text that goes on. Long text that goes on. Long text that goes on. \
                   Long text that goes on. Long text that goes on. Long text that goes on. \
                   Long text that goes on. Long text that goes on. Long text that goes on. ",
            ..Setup::default()
        },
    );
    let (panel, scroll) = (app.bounds("overlay-panel"), app.bounds("dialog-scroll"));
    assert_eq!(panel.size.height, px(432.0));
    let before = app.bounds("name");
    assert!(before.top() > scroll.bottom(), "{before:?} {scroll:?}");
    assert!(within(app.bounds("dialog-confirm"), panel));

    swipe(app.cx, scroll.center(), px(-600.0));
    app.draw();
    let after = app.bounds("name");
    assert!(within(after, scroll), "{after:?} {scroll:?}");
}

#[gpui::test]
fn the_focused_field_scrolls_into_view_when_the_keyboard_comes_up(cx: &mut TestAppContext) {
    let mut app = show(
        cx,
        Setup {
            window: (360.0, 640.0),
            field: true,
            body: "A line.\nA line.\nA line.\nA line.\nA line.\nA line.\nA line.\nA line.",
            ..Setup::default()
        },
    );
    app.focus_field();
    app.keyboard(300.0);
    let (scroll, field) = (app.bounds("dialog-scroll"), app.bounds("name"));
    assert!(app.bounds("overlay-panel").bottom() <= px(340.0));
    assert!(within(field, scroll), "{field:?} {scroll:?}");
}

#[gpui::test]
fn sideways_with_the_keyboard_up_the_field_and_the_actions_are_usable(cx: &mut TestAppContext) {
    let mut app = show(
        cx,
        Setup {
            window: (640.0, 360.0),
            field: true,
            body: "",
            ..Setup::default()
        },
    );
    app.focus_field();
    app.keyboard(245.0);
    let free = Bounds::new(point(px(0.0), px(0.0)), size(px(640.0), px(115.0)));
    let panel = app.bounds("overlay-panel");
    assert!(within(panel, free), "{panel:?}");
    assert!(
        panel.top() >= px(8.0) && panel.bottom() <= px(107.0),
        "{panel:?}"
    );
    let scroll = app.bounds("dialog-scroll");
    let area = app.bounds("name-touch");
    assert!(within(area, scroll), "{area:?} {scroll:?}");
    for id in ["dialog-dismiss", "dialog-confirm"] {
        let button = app.bounds(id);
        assert!(within(button, panel), "{id}: {button:?} {panel:?}");
        assert!(button.left() >= scroll.right(), "{id}: beside");
        assert!(button.size.height >= px(48.0) && button.size.width >= px(48.0));
        app.cx.simulate_click(button.center(), Modifiers::none());
    }
    assert_eq!(app.counts(), (1, 1));
}

#[gpui::test]
fn low_and_narrow_keeps_the_actions_under(cx: &mut TestAppContext) {
    let mut app = show(
        cx,
        Setup {
            window: (360.0, 640.0),
            field: true,
            ime: 440.0,
            ..Setup::default()
        },
    );
    let (panel, scroll) = (app.bounds("overlay-panel"), app.bounds("dialog-scroll"));
    assert!(panel.bottom() <= px(200.0 - 8.0), "{panel:?}");
    assert_eq!(panel.left(), px(8.0));
    let confirm = app.bounds("dialog-confirm");
    assert!(confirm.top() >= scroll.bottom() && within(confirm, panel));
}

#[gpui::test]
fn text_at_200_percent_scrolls_and_the_actions_stay_in_reach(cx: &mut TestAppContext) {
    let mut app = show(
        cx,
        Setup {
            window: (320.0, 480.0),
            field: true,
            body: "Its readings and its notes are kept with the new name, on this phone only.",
            ..Setup::default()
        },
    );
    app.cx.update(|window, _| window.set_rem_size(px(32.0)));
    app.draw();
    let window = Bounds::new(point(px(0.0), px(0.0)), size(px(320.0), px(480.0)));
    let panel = app.bounds("overlay-panel");
    assert!(within(panel, window), "{panel:?}");
    for id in ["dialog-dismiss", "dialog-confirm"] {
        assert!(within(app.bounds(id), panel), "{id}");
    }
    let scroll = app.bounds("dialog-scroll");
    assert!(app.bounds("name").bottom() > scroll.bottom());
    swipe(app.cx, scroll.center(), px(-600.0));
    app.draw();
    let field = app.bounds("name");
    assert!(within(field, scroll), "{field:?} {scroll:?}");
}

#[gpui::test]
fn tab_goes_through_the_field_and_the_actions_and_stays_inside(cx: &mut TestAppContext) {
    let app = show(
        cx,
        Setup {
            field: true,
            ..Setup::default()
        },
    );
    let (inside, field) = app.page.read_with(app.cx, |page, context| {
        let field = page.field.as_ref().unwrap();
        (page.dialog.focus_handle(), field.focus_handle(context))
    });
    let mut reached = false;
    for key in ["tab", "tab", "tab", "tab", "shift-tab", "shift-tab"] {
        press(app.cx, key);
        app.cx.update(|window, context| {
            assert!(inside.contains_focused(window, context), "{key}");
            reached |= field.is_focused(window);
        });
    }
    assert!(reached);
}
