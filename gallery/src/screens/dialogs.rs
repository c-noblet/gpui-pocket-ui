//! Dialogs and bottom sheet.

use gpui::{Div, div, prelude::*, px};
use gpui_pocket_ui::material::{
    BasicDialog, FullScreenDialog, MaterialTheme, SimpleDialog, bottom_sheet,
};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme, dark: bool) -> Div {
    column()
        .child(section_label("Basic dialog", theme))
        .child(
            BasicDialog::new(theme)
                .show_scrim(false)
                .title("Discard draft?")
                .content("The text will be lost.")
                .dismiss_button("Cancel", |_, _, _| {})
                .confirm_button("Discard", |_, _, _| {}),
        )
        .child(section_label("Simple dialog", theme))
        .child(
            SimpleDialog::new(theme)
                .show_scrim(false)
                .title("Account")
                .item("Personal", |_, _, _| {})
                .item("Work", |_, _, _| {}),
        )
        .child(section_label("Full screen dialog", theme))
        .child(
            div().h(px(240.0)).child(
                FullScreenDialog::new(theme)
                    .title("New event")
                    .close_button(|_, _, _| {})
                    .save_button("Save", |_, _, _| {}),
            ),
        )
        .child(section_label("Bottom sheet", theme))
        .child(bottom_sheet(dark))
}
