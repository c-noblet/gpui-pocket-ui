//! Each box the app may fill keeps its own role, and takes the one `fill` names.

#![expect(clippy::arithmetic_side_effects, reason = "test positions")]

use gpui::{
    AnyElement, Context, Hsla, Render, TestAppContext, TouchPhase, VisualTestContext, Window, div,
    point, prelude::*, px,
};

use crate::icon::CHECK;
use crate::material::app_bar::TopAppBar;
use crate::material::card::{Card, CardVariant};
use crate::material::full_screen_dialog::FullScreenDialog;
use crate::material::tab_bar::{Tab, TabBar};
use crate::material::{
    Avatar, AvatarStatus, Destination, ListTile, NavigationDrawer, NavigationRail, ReorderItem,
    ReorderList, Scaffold, SwipeAction, SwipeRow,
};
use crate::overlay::{OverlayHost, OverlayState};
use crate::test_support::{bordered, filled, open, touch};
use crate::theme::{Appearance, Colors, Theme};

type Role = fn(&Colors) -> Hsla;
type Draw = fn(Option<Role>, &OverlayState) -> AnyElement;

/// A role no Component here paints by itself.
const PROBE: Role = |colors| colors.tertiary_container;
const SURFACE: Role = |colors| colors.surface;

struct Page {
    fill: Option<Role>,
    draw: Draw,
    overlay: OverlayState,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(280.0))
            .h(px(500.0))
            .flex()
            .flex_col()
            .child((self.draw)(self.fill, &self.overlay))
    }
}

/// `draw` in a narrow box, with this appearance and rem size.
fn shown(
    cx: &mut TestAppContext,
    appearance: Appearance,
    rem: f32,
    fill: Option<Role>,
    draw: Draw,
) -> (Colors, &mut VisualTestContext) {
    let (page, cx) = open(cx, |_, cx| {
        let mut theme = Theme::get(cx);
        theme.appearance = appearance;
        cx.set_global(theme);
        Page {
            fill,
            draw,
            overlay: OverlayState::new(cx),
        }
    });
    let colors = cx.update(|window, cx| {
        window.set_rem_size(px(rem));
        page.update(cx, |page, context| page.overlay.open(window, context));
        window.refresh();
        Theme::colors(window, cx)
    });
    cx.run_until_parked();
    (colors, cx)
}

fn with<T>(element: T, fill: Option<Role>, set: fn(T, Role) -> T) -> T {
    match fill {
        Some(fill) => set(element, fill),
        None => element,
    }
}

fn card(variant: CardVariant, fill: Option<Role>) -> AnyElement {
    let card = Card::new("box", "Trip").variant(variant).title("Trip");
    with(card, fill, Card::fill).into_any_element()
}

/// Each Component with its default role and the id of the box that is filled.
const CASES: [(&str, Role, Draw); 9] = [
    (
        "box",
        |c| c.surface_container_highest,
        |fill, _| card(CardVariant::Filled, fill),
    ),
    (
        "box",
        |c| c.surface_container_low,
        |fill, _| card(CardVariant::Elevated, fill),
    ),
    ("box", SURFACE, |fill, _| card(CardVariant::Outlined, fill)),
    ("tabs", SURFACE, |fill, _| {
        let bar = TabBar::new("tabs", "Sections").tab(Tab::new("one", "One"));
        with(bar, fill, TabBar::fill).into_any_element()
    }),
    ("bar", SURFACE, |fill, _| {
        with(TopAppBar::new("bar", "Inbox"), fill, TopAppBar::fill).into_any_element()
    }),
    ("screen", SURFACE, |fill, _| {
        with(Scaffold::new("screen", "Inbox"), fill, Scaffold::fill).into_any_element()
    }),
    ("rail", SURFACE, |fill, _| {
        let rail = NavigationRail::new("rail", "Places")
            .destination(Destination::new("inbox", "Inbox", CHECK));
        with(rail, fill, NavigationRail::fill).into_any_element()
    }),
    ("drawer", SURFACE, |fill, _| {
        let drawer = NavigationDrawer::new("drawer", "Mail").headline("Mail");
        with(drawer, fill, NavigationDrawer::fill).into_any_element()
    }),
    (
        "drawer",
        |c| c.surface_container_low,
        |fill, state| {
            let drawer = NavigationDrawer::new("drawer", "Mail").headline("Mail");
            let drawer = with(drawer, fill, NavigationDrawer::fill);
            OverlayHost::new(div().size_full())
                .overlay(drawer.modal(state, |_, _, _| {}))
                .into_any_element()
        },
    ),
];

/// Whether a quad of `color` has the place and width of the box `id`.
fn painted(cx: &mut VisualTestContext, color: Hsla, id: &'static str) -> bool {
    let at = cx.debug_bounds(id).expect("no such box");
    filled(cx, color)
        .iter()
        .any(|quad| (quad.left(), quad.size.width) == (at.left(), at.size.width))
}

#[gpui::test]
fn a_box_keeps_its_role_until_the_app_names_one(cx: &mut TestAppContext) {
    for appearance in [Appearance::Light, Appearance::Dark] {
        for rem in [16.0, 32.0] {
            for (index, (id, default, draw)) in CASES.into_iter().enumerate() {
                let (colors, shown_cx) = shown(cx, appearance, rem, None, draw);
                assert!(painted(shown_cx, default(&colors), id), "{index} default");
                assert!(!painted(shown_cx, PROBE(&colors), id), "{index} default");

                let (other, other_cx) = shown(cx, appearance, rem, Some(PROBE), draw);
                assert!(painted(other_cx, PROBE(&other), id), "{index} filled");
                assert!(!painted(other_cx, default(&other), id), "{index} filled");
            }
        }
    }
}

#[gpui::test]
fn a_scrolled_app_bar_stays_tinted(cx: &mut TestAppContext) {
    let (colors, cx) = shown(cx, Appearance::Light, 16.0, Some(PROBE), |fill, _| {
        let bar = TopAppBar::new("bar", "Inbox").scrolled(true);
        with(bar, fill, TopAppBar::fill).into_any_element()
    });
    assert!(painted(cx, colors.surface_container, "bar"));
    assert!(!painted(cx, PROBE(&colors), "bar"));
}

#[gpui::test]
fn a_full_screen_dialog_is_filled_to_its_edges(cx: &mut TestAppContext) {
    let draw: Draw = |fill, state| {
        let dialog = FullScreenDialog::new(state, "New event", "Close", |_, _, _| {});
        OverlayHost::new(div().size_full())
            .overlay(with(dialog, fill, FullScreenDialog::fill))
            .into_any_element()
    };
    for appearance in [Appearance::Light, Appearance::Dark] {
        let (colors, shown_cx) = shown(cx, appearance, 32.0, None, draw);
        assert!(!filled(shown_cx, colors.surface).is_empty());
        assert!(filled(shown_cx, PROBE(&colors)).is_empty());

        let (other, other_cx) = shown(cx, appearance, 32.0, Some(PROBE), draw);
        assert!(!filled(other_cx, PROBE(&other)).is_empty());
        assert!(filled(other_cx, other.surface).is_empty());
    }
}

#[gpui::test]
fn the_cut_out_edge_of_an_avatar_takes_the_colour_behind(cx: &mut TestAppContext) {
    let draw: Draw = |fill, _| {
        let avatar = Avatar::new("jane", "Jane")
            .initials("J")
            .ring()
            .status(AvatarStatus::Away, "Away");
        with(avatar, fill, Avatar::fill).into_any_element()
    };
    for appearance in [Appearance::Light, Appearance::Dark] {
        let (colors, shown_cx) = shown(cx, appearance, 32.0, None, draw);
        // The ring and the dot; gpui paints a rounded border in several quads.
        let edges = bordered(shown_cx, colors.surface);
        assert!(!edges.is_empty());

        let (other, other_cx) = shown(cx, appearance, 32.0, Some(PROBE), draw);
        assert_eq!(bordered(other_cx, PROBE(&other)), edges);
        assert!(bordered(other_cx, other.surface).is_empty());
    }
}

const LOWEST: Role = |colors| colors.surface_container_lowest;

fn swipe_rows(fill: Option<Role>) -> AnyElement {
    let row = |id: &'static str| {
        let row = SwipeRow::new(id, "Actions", ListTile::new((id, 0usize), id)).end_action(
            SwipeAction::new((id, 1usize), "Delete", CHECK, |_, _, _| {}),
        );
        with(row, fill, SwipeRow::fill)
    };
    with(Card::new("card", "Mail"), fill, Card::fill)
        .child(row("first"))
        .child(row("second"))
        .into_any_element()
}

fn reorder_rows(fill: Option<Role>) -> AnyElement {
    let item = |id: &'static str| ReorderItem::new(id, id, ListTile::new(id, id));
    let list = ReorderList::new("list", "Mail", "Up", "Down")
        .item(item("first"))
        .item(item("second"));
    with(Card::new("card", "Mail"), fill, Card::fill)
        .child(with(list, fill, ReorderList::fill))
        .into_any_element()
}

/// A finger that goes down on `id` and stays down, moved by `by`.
fn hold(cx: &mut VisualTestContext, id: &'static str, x: f32, y: f32) {
    let from = cx.debug_bounds(id).expect("no such control").center();
    touch(cx, TouchPhase::Started, from);
    touch(cx, TouchPhase::Moved, from + point(px(x), px(y)));
    cx.run_until_parked();
}

/// Whether a quad of `color` covers exactly the row whose front is `id`.
fn row_painted(cx: &mut VisualTestContext, color: Hsla, id: &'static str) -> bool {
    let at = cx.debug_bounds(id).expect("no such row");
    filled(cx, color).contains(&at)
}

#[gpui::test]
fn a_swiped_row_in_a_card_is_painted_only_while_it_moves(cx: &mut TestAppContext) {
    for appearance in [Appearance::Light, Appearance::Dark] {
        let (colors, shown_cx) = shown(cx, appearance, 16.0, Some(LOWEST), |f, _| swipe_rows(f));
        assert!(painted(shown_cx, LOWEST(&colors), "card"));
        assert!(!row_painted(shown_cx, LOWEST(&colors), "first-front"));
        assert!(filled(shown_cx, colors.surface).is_empty());

        hold(shown_cx, "first", -40.0, 0.0);
        assert!(row_painted(shown_cx, LOWEST(&colors), "first-front"));
        assert!(!row_painted(shown_cx, LOWEST(&colors), "second-front"));

        let (other, other_cx) = shown(cx, appearance, 16.0, None, |f, _| swipe_rows(f));
        assert!(row_painted(other_cx, other.surface, "first-front"));
        assert!(row_painted(other_cx, other.surface, "second-front"));
    }
}

#[gpui::test]
fn reordered_rows_in_a_card_are_painted_only_during_a_drag(cx: &mut TestAppContext) {
    for appearance in [Appearance::Light, Appearance::Dark] {
        let (colors, shown_cx) = shown(cx, appearance, 16.0, Some(LOWEST), |f, _| reorder_rows(f));
        assert!(painted(shown_cx, LOWEST(&colors), "card"));
        assert!(!row_painted(shown_cx, LOWEST(&colors), "first-front"));
        assert!(!row_painted(shown_cx, LOWEST(&colors), "second-front"));
        assert!(filled(shown_cx, colors.surface).is_empty());

        hold(shown_cx, "first-handle", 0.0, 20.0);
        assert!(row_painted(shown_cx, LOWEST(&colors), "second-front"));
        let held = colors.surface_container_high;
        assert!(row_painted(shown_cx, held, "first-front"));

        let (other, other_cx) = shown(cx, appearance, 16.0, None, |f, _| reorder_rows(f));
        assert!(row_painted(other_cx, other.surface, "first-front"));
        assert!(row_painted(other_cx, other.surface, "second-front"));
    }
}
