//! Buttons, icon buttons and FABs.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::{
    ElevatedButton, ExtendedFab, FilledButton, FilledTonalButton, FloatingActionButton, IconButton,
    MaterialTheme, OutlinedButton, TextButton,
};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme) -> Div {
    column()
        .child(section_label("Buttons", theme))
        .child(FilledButton::new("Filled", theme))
        .child(FilledTonalButton::new("Tonal", theme))
        .child(ElevatedButton::new("Elevated", theme))
        .child(OutlinedButton::new("Outlined", theme))
        .child(TextButton::new("Text", theme))
        .child(FilledButton::new("Disabled", theme).disabled(true))
        .child(section_label("Icon buttons", theme))
        .child(
            column()
                .flex_row()
                .child(IconButton::new("★", theme).id("icon-standard"))
                .child(IconButton::new("★", theme).filled().id("icon-filled"))
                .child(IconButton::new("★", theme).filled_tonal().id("icon-tonal"))
                .child(IconButton::new("★", theme).outlined().id("icon-outlined")),
        )
        .child(section_label("Floating action buttons", theme))
        .child(
            column()
                .flex_row()
                .child(
                    FloatingActionButton::new("+", theme)
                        .small()
                        .id("fab-small"),
                )
                .child(FloatingActionButton::new("+", theme).id("fab-regular"))
                .child(
                    FloatingActionButton::new("+", theme)
                        .large()
                        .id("fab-large"),
                ),
        )
        .child(ExtendedFab::new("+", "Compose", theme))
}
