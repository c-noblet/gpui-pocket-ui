//! Each family of Components is drawn with its radius of [`Shapes`].

use gpui::{
    AnyElement, AnyView, Context, Entity, Render, TestAppContext, VisualTestContext, Window, div,
    prelude::*,
};

use crate::icon::{CLOSE, Icon};
use crate::material::segmented::SegmentedButton;
use crate::material::text_field::{TextField, Variant as FieldVariant};
use crate::material::{
    Autocomplete, BottomSheet, Button, Card, CodeInput, Dialog, Menu, MenuAnchor, MenuItem, Select,
    SimpleDialog, Snackbar, SnackbarHost, SplitButton, chip::Chip,
};
use crate::overlay::{OverlayHost, OverlayState};
use crate::test_support::{open, press, radii};
use crate::theme::{Shapes, Theme};

/// A radius of its own for each field, so that a painted one names its field.
const CUSTOM: Shapes = Shapes {
    button: 11.0,
    icon_button: 13.0,
    field: 3.0,
    search_bar: 17.0,
    card: 15.0,
    dialog: 23.0,
    menu: 7.0,
    sheet: 19.0,
    chip: 5.0,
    snackbar: 9.0,
};

struct Parts {
    field: Entity<TextField>,
    search: Entity<TextField>,
    code: Entity<CodeInput>,
    snackbars: Entity<SnackbarHost>,
    overlay: OverlayState,
    anchor: MenuAnchor,
}

type Draw = fn(&Parts) -> AnyElement;

struct Page {
    parts: Parts,
    draw: Draw,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.draw)(&self.parts))
    }
}

fn parts(window: &mut Window, cx: &mut Context<Page>) -> Parts {
    let snackbars = cx.new(|_| SnackbarHost::new("snackbar"));
    snackbars.update(cx, |host, cx| host.show(Snackbar::new("Saved"), cx));
    Parts {
        field: cx.new(|cx| TextField::new("field", "Name", cx).variant(FieldVariant::Outlined)),
        search: cx.new(|cx| TextField::new("search", "Search", cx).variant(FieldVariant::Search)),
        code: cx.new(|cx| CodeInput::new("code", "Code", 4, window, cx)),
        snackbars,
        overlay: OverlayState::new(cx),
        anchor: MenuAnchor::new(),
    }
}

fn shown(cx: &mut TestAppContext, shapes: Option<Shapes>, draw: Draw) -> &mut VisualTestContext {
    let (page, cx) = open(cx, |window, cx| {
        if let Some(shapes) = shapes {
            let mut theme = Theme::get(cx);
            theme.shapes = shapes;
            cx.set_global(theme);
        }
        Page {
            parts: parts(window, cx),
            draw,
        }
    });
    cx.update(|window, cx| {
        page.update(cx, |page, cx| {
            page.parts.overlay.open(window, cx);
            cx.notify();
        });
    });
    cx.run_until_parked();
    cx
}

fn over(overlay: impl Into<crate::overlay::Overlay>) -> AnyElement {
    OverlayHost::new(div().size_full())
        .overlay(overlay.into())
        .into_any_element()
}

fn view(view: impl Into<AnyView>) -> AnyElement {
    view.into().into_any_element()
}

/// What draws each family, with the radius it takes by default and in [`CUSTOM`].
fn cases() -> Vec<(&'static str, Draw, f32, f32)> {
    let button: Draw = |_| Button::new("b", "Save").into_any_element();
    let icon: Draw = |_| {
        Button::icon("i", Icon::new(CLOSE, "Close"))
            .variant(crate::material::Variant::Filled)
            .into_any_element()
    };
    let split: Draw = |_| SplitButton::new("s", "Send", "More").into_any_element();
    let segments: Draw = |_| {
        SegmentedButton::new("g", "View")
            .segment("Day")
            .segment("Week")
            .selected([0])
            .into_any_element()
    };
    let field: Draw = |p| view(p.field.clone());
    let search: Draw = |p| view(p.search.clone());
    let select: Draw = |_| Select::new("sel", "Size").into_any_element();
    let code: Draw = |p| view(p.code.clone());
    let card: Draw = |_| Card::new("c", "Card").title("Card").into_any_element();
    let pressable_card: Draw = |_| {
        Card::new("c", "Card")
            .title("Card")
            .on_click(|_, _, _| {})
            .into_any_element()
    };
    let dialog: Draw = |p| over(Dialog::new(&p.overlay, "Discard?", |_, _, _| {}));
    let simple: Draw = |p| over(SimpleDialog::new(&p.overlay, "Account", |_, _, _| {}));
    let menu: Draw = |p| {
        over(Menu::new(&p.overlay, &p.anchor, "More", |_, _, _| {}).item(MenuItem::new("x", "X")))
    };
    let list: Draw = |p| {
        Autocomplete::new("a", "Fruit", &p.field)
            .suggestion("Apple")
            .into_any_element()
    };
    let sheet: Draw =
        |p| over(BottomSheet::new(&p.overlay, "Filters", "Close", |_, _, _| {}).child("Body"));
    let chip: Draw = |_| Chip::new("h", "Tag").into_any_element();
    let snackbar: Draw = |p| view(p.snackbars.clone());
    vec![
        ("button", button, 20.0, 11.0),
        ("icon button", icon, 20.0, 13.0),
        ("split button", split, 20.0, 11.0),
        ("segmented button", segments, 20.0, 11.0),
        ("field", field, 4.0, 3.0),
        ("search bar", search, 28.0, 17.0),
        ("select", select, 4.0, 3.0),
        ("code input", code, 4.0, 3.0),
        ("card", card, 12.0, 15.0),
        ("pressable card", pressable_card, 12.0, 15.0),
        ("dialog", dialog, 28.0, 23.0),
        ("simple dialog", simple, 28.0, 23.0),
        ("menu", menu, 4.0, 7.0),
        ("autocomplete list", list, 4.0, 7.0),
        ("sheet", sheet, 28.0, 19.0),
        ("chip", chip, 8.0, 5.0),
        ("snackbar", snackbar, 4.0, 9.0),
    ]
}

#[gpui::test]
fn each_family_is_drawn_with_its_shape(cx: &mut TestAppContext) {
    for (name, draw, default, custom) in cases() {
        for (shapes, radius) in [(None, default), (Some(CUSTOM), custom)] {
            let cx = shown(cx, shapes, draw);
            let painted = radii(cx);
            assert!(
                painted.contains(&radius),
                "{name}: {radius} not in {painted:?}"
            );
        }
    }
}

#[gpui::test]
fn the_focus_ring_of_a_button_follows_its_shape(cx: &mut TestAppContext) {
    let cx = shown(cx, Some(CUSTOM), |_| {
        Button::new("b", "Save").into_any_element()
    });
    assert!(!radii(cx).contains(&15.0));

    press(cx, "tab");

    assert!(radii(cx).contains(&15.0), "{:?}", radii(cx));
}
