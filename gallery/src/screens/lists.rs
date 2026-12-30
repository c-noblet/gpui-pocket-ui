//! List tiles, expansion tile, cards, divider, tooltip and badge.

use gpui::{Context, Div, prelude::*};
use gpui_pocket_ui::icon::{CHECK, CHEVRON, SEARCH};
use gpui_pocket_ui::material::{
    Badge, BadgeVariant, Card, CardVariant, Divider, ExpansionTile, ListTile,
};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
#[derive(Default)]
pub(crate) struct State {
    documents: bool,
    long_title: bool,
}

/// Too long for one line of a phone.
const LONG_TITLE: &str = "A title too long for one line, cut at the end of the row";

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    tiles(column())
        .child(section_label("Expansion tile"))
        .child(
            ExpansionTile::new("documents", "Documents", "expanded", "collapsed")
                .expanded(router.lists.documents)
                .on_toggle(cx.listener(|this, _, _, cx| {
                    this.lists.documents = !this.lists.documents;
                    cx.notify();
                }))
                .child(ListTile::new("tile-child", "Report.pdf")),
        )
        .child(
            ExpansionTile::new("long-title", LONG_TITLE, "expanded", "collapsed")
                .single_line()
                .expanded(router.lists.long_title)
                .on_toggle(cx.listener(|this, _, _, cx| {
                    this.lists.long_title = !this.lists.long_title;
                    cx.notify();
                }))
                .child(ListTile::new("long-title-child", "Its content")),
        )
        .child(section_label("Cards"))
        .children(
            [
                ("card-filled", "Filled card", CardVariant::Filled),
                ("card-elevated", "Elevated card", CardVariant::Elevated),
                ("card-outlined", "Outlined card", CardVariant::Outlined),
            ]
            .map(|(id, label, variant)| {
                Card::new(id, label)
                    .variant(variant)
                    .title(label)
                    .body("Supporting text.")
            }),
        )
        .child(
            Card::new("card-pressed", "Open the trip")
                .title("Pressed card")
                .body("The whole card is one button.")
                .on_click(|_, _, _| {}),
        )
        .child(
            Card::new("card-disabled", "Closed trip")
                .title("Disabled card")
                .disabled(true)
                .on_click(|_, _, _| {}),
        )
        .child(section_label("Divider"))
        .child(Divider::new())
        .child(section_label("Badge"))
        .child(
            column()
                .flex_row()
                .child(Badge::dot("badge-dot", "New messages"))
                .child(Badge::new("badge-count", "99+"))
                .child(Badge::new("badge-tonal", "Beta").variant(BadgeVariant::Tonal))
                .child(Badge::new("badge-outlined", "Draft").variant(BadgeVariant::Outlined)),
        )
}

fn tiles(page: Div) -> Div {
    page.child(section_label("List tile"))
        .child(ListTile::new("tile-one", "One line").leading_icon(SEARCH))
        .child(
            ListTile::new("tile-two", "Two lines")
                .supporting("Supporting text")
                .trailing_text("10:24")
                .on_click(|_, _, _| {}),
        )
        .child(
            ListTile::new("tile-three", "Three lines")
                .overline("Overline")
                .supporting("Supporting text")
                .trailing_icon(CHEVRON)
                .on_click(|_, _, _| {}),
        )
        .child(
            ListTile::new("tile-selected", "Selected")
                .selected(true)
                .trailing_icon(CHECK)
                .on_click(|_, _, _| {}),
        )
        .child(
            ListTile::new("tile-disabled", "Disabled")
                .disabled(true)
                .on_click(|_, _, _| {}),
        )
}
