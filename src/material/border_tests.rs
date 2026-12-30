//! `Theme::borders`, around the menus and the dialogs.

use gpui::{
    AnyElement, Bounds, Context, Hsla, Modifiers, Pixels, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};

use crate::material::{
    Autocomplete, Dialog, DialogOption, Menu, MenuAnchor, MenuItem, SimpleDialog,
};
use crate::overlay::{Overlay, OverlayHost, OverlayState};
use crate::test_support::{bordered, open};
use crate::theme::{Colors, Theme};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Menu,
    Suggestions,
    Dialog,
    Simple,
}

/// What is measured in each kind: the container, and something laid out in it.
const KINDS: [(Kind, &str, &str); 4] = [
    (Kind::Menu, "menu", "copy"),
    (Kind::Suggestions, "list", "list-0"),
    (Kind::Dialog, "dialog", "dialog-confirm"),
    (Kind::Simple, "dialog", "work"),
];

struct Page {
    kind: Kind,
    state: OverlayState,
    anchor: MenuAnchor,
    field: gpui::Entity<crate::material::TextField>,
}

impl Page {
    fn inline(&self) -> Option<AnyElement> {
        (self.kind == Kind::Suggestions).then(|| {
            Autocomplete::new("list", "Cities", &self.field)
                .suggestion("Lyon")
                .suggestion("Paris")
                .into_any_element()
        })
    }

    fn overlay(&self) -> Option<Overlay> {
        let none = |_: &gpui::DismissEvent, _: &mut Window, _: &mut gpui::App| {};
        Some(match self.kind {
            Kind::Menu => Menu::new(&self.state, &self.anchor, "Edit", none)
                .item(MenuItem::new("copy", "Copy"))
                .into(),
            Kind::Dialog => Dialog::new(&self.state, "Title", none)
                .confirm("Ok", |_, _, _| {})
                .into(),
            Kind::Simple => SimpleDialog::new(&self.state, "Account", none)
                .item(DialogOption::new("work", "Work"))
                .into(),
            Kind::Suggestions => return None,
        })
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = div().size_full().children(self.inline());
        let mut host = OverlayHost::new(page);
        if let Some(overlay) = self.overlay() {
            host = host.overlay(overlay);
        }
        host
    }
}

/// A role no Component draws a border with.
fn role(colors: &Colors) -> Hsla {
    colors.tertiary
}

fn show(cx: &mut TestAppContext, kind: Kind, bordered_too: bool) -> &mut VisualTestContext {
    let (page, cx) = open(cx, |_, cx| {
        let mut theme = Theme::get(cx);
        if bordered_too {
            theme.borders.menu = Some(role);
            theme.borders.dialog = Some(role);
        }
        cx.set_global(theme);
        Page {
            kind,
            state: OverlayState::new(cx),
            anchor: MenuAnchor::new(),
            field: cx.new(|cx| crate::material::TextField::new("city", "City", cx)),
        }
    });
    cx.update(|window, app| {
        page.update(app, |page, page_cx| {
            if page.kind != Kind::Suggestions {
                page.state.open(window, page_cx);
            }
            page_cx.notify();
        });
    });
    cx.run_until_parked();
    cx
}

fn color() -> Hsla {
    role(&Colors::light())
}

fn bounds(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id).expect("not drawn")
}

#[gpui::test]
fn there_is_no_border_by_default(cx: &mut TestAppContext) {
    let borders = Theme::default().borders;
    assert!(borders.menu.is_none() && borders.dialog.is_none());
    for (kind, _, _) in KINDS {
        let cx = show(cx, kind, false);
        assert!(bordered(cx, color()).is_empty(), "{kind:?}");
    }
}

#[gpui::test]
fn a_border_goes_around_the_container_and_moves_nothing(cx: &mut TestAppContext) {
    for (kind, container, inside) in KINDS {
        let plain = show(cx, kind, false);
        let before = [bounds(plain, container), bounds(plain, inside)];

        let cx = show(cx, kind, true);
        assert_eq!(
            [bounds(cx, container), bounds(cx, inside)],
            before,
            "{kind:?}"
        );
        // gpui may paint one border as several quads, all with its bounds.
        let edges = bordered(cx, color());
        assert!(
            !edges.is_empty() && edges.iter().all(|edge| *edge == before[0]),
            "{kind:?}"
        );
    }
}

#[gpui::test]
fn the_press_layer_of_a_row_does_not_cover_the_border(cx: &mut TestAppContext) {
    for (kind, _, inside) in KINDS {
        let cx = show(cx, kind, true);
        let row = bounds(cx, inside);
        cx.simulate_mouse_move(row.center(), None, Modifiers::none());
        cx.run_until_parked();
        let last = cx.update(|window, _| {
            let quads = window.painted_quads();
            quads.iter().rposition(|quad| quad.border_color == color())
        });
        // Nothing of the row is painted after it.
        let after = cx.update(|window, _| {
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            quads
                .iter()
                .skip(last.expect("no border").saturating_add(1))
                .filter(|quad| {
                    let at = quad.bounds.center();
                    row.contains(&gpui::point(
                        px(at.x.as_f32() / scale),
                        px(at.y.as_f32() / scale),
                    ))
                })
                .count()
        });
        assert_eq!(after, 0, "{kind:?}");
    }
}
