//! Chips and segmented buttons.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::{Chip, ChipType, MaterialTheme, SegmentedButton};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme) -> Div {
    column()
        .child(section_label("Chips", theme))
        .child(Chip::new("Assist", theme).id("chip-assist"))
        .child(
            Chip::new("Filter", theme)
                .chip_type(ChipType::Filter)
                .selected(true)
                .id("chip-filter"),
        )
        .child(
            Chip::new("Input", theme)
                .chip_type(ChipType::Input)
                .on_remove(|_, _, _| {})
                .id("chip-input"),
        )
        .child(
            Chip::new("Suggestion", theme)
                .chip_type(ChipType::Suggestion)
                .id("chip-suggestion"),
        )
        .child(section_label("Segmented button", theme))
        .child(
            SegmentedButton::new(theme)
                .segment("", "Day", true, |_, _, _| {})
                .segment("", "Week", false, |_, _, _| {})
                .segment("", "Month", false, |_, _, _| {}),
        )
}
