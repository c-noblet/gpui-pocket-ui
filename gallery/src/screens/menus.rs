//! Menu and search.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::{MaterialTheme, Menu, SearchView};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme) -> Div {
    column()
        .child(section_label("Menu", theme))
        .child(
            Menu::new(theme)
                .item("Copy", "⧉", |_, _, _| {})
                .item_checked("Wrap lines", "↵", true, |_, _, _| {})
                .divider()
                .item_disabled("Paste", "📋"),
        )
        .child(section_label("Search view", theme))
        .child(SearchView::new(theme).placeholder("Search").suggestion(
            "🕘",
            "A recent search",
            |_, _, _| {},
        ))
}
