//! List tiles, expansion tile, cards, divider, tooltip and badge.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::{
    Badge, Card, CardVariant, Divider, ExpansionTile, ListTile, MaterialTheme,
};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme) -> Div {
    column()
        .child(section_label("List tile", theme))
        .child(
            ListTile::new(theme)
                .leading_icon("✉")
                .title("One line")
                .id("tile-one"),
        )
        .child(
            ListTile::new(theme)
                .leading_avatar("JD", 0x6750A4)
                .title("Two lines")
                .subtitle("Subtitle")
                .id("tile-two"),
        )
        .child(section_label("Expansion tile", theme))
        .child(
            ExpansionTile::new(theme)
                .title("Documents")
                .expanded(true)
                .child(ListTile::new(theme).title("Report.pdf").id("tile-child")),
        )
        .child(section_label("Cards", theme))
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
        .child(section_label("Divider", theme))
        .child(Divider::new())
        .child(section_label("Badge", theme))
        .child(
            column()
                .flex_row()
                .child(Badge::dot(theme))
                .child(Badge::label("99+", theme)),
        )
}
