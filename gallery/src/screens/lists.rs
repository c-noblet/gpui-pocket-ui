//! List tiles, expansion tile, cards, divider, tooltip and badge.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::{
    Badge, CardBuilder, CardVariant, Divider, ExpansionTile, ListTile, MaterialTheme, Tooltip,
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
                CardVariant::Filled,
                CardVariant::Elevated,
                CardVariant::Outlined,
            ]
            .map(|variant| {
                CardBuilder::new(theme)
                    .variant(variant)
                    .title(format!("{variant:?} card"))
                    .body("Supporting text.")
                    .build()
            }),
        )
        .child(section_label("Divider", theme))
        .child(Divider::new(theme))
        .child(section_label("Tooltip", theme))
        .child(Tooltip::plain("Save to favorites", theme))
        .child(section_label("Badge", theme))
        .child(
            column()
                .flex_row()
                .child(Badge::dot(theme))
                .child(Badge::label("99+", theme)),
        )
}
