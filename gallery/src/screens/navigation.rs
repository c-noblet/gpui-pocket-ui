//! App bars, navigation, tabs and scaffold.

use gpui::{Div, div, prelude::*, px};
use gpui_pocket_ui::icon::{CHECK, Icon, MORE, SEARCH};
use gpui_pocket_ui::material::{
    BottomAppBar, Button, MaterialTheme, NavigationBarBuilder, NavigationRail, Scaffold, TabBar,
    TopAppBar, Variant,
};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme, dark: bool) -> Div {
    column()
        .child(section_label("Top app bar", theme))
        .child(TopAppBar::medium("Medium", theme).leading_icon("←", |_, _, _| {}))
        .child(TopAppBar::large("Large", theme))
        .child(section_label("Bottom app bar", theme))
        .child(
            BottomAppBar::new("bottom-bar", "Note actions")
                .action(Button::icon("bottom-search", Icon::new(SEARCH, "Search")))
                .action(Button::icon("bottom-more", Icon::new(MORE, "More")))
                .end(Button::icon("bottom-done", Icon::new(CHECK, "Done")).variant(Variant::Tonal)),
        )
        .child(section_label("Navigation bar", theme))
        .child(
            NavigationBarBuilder::new(dark)
                .item("🏠", "Home", true, |_, _, _| {})
                .item("★", "Saved", false, |_, _, _| {})
                .build(),
        )
        .child(section_label("Tab bar", theme))
        .child(
            TabBar::primary(theme)
                .text_tab("First", true, |_, _, _| {})
                .text_tab("Second", false, |_, _, _| {}),
        )
        .child(section_label("Navigation rail", theme))
        .child(
            div().h(px(280.0)).child(
                NavigationRail::new(theme)
                    .item("🏠", "Home", true, |_, _, _| {})
                    .item("★", "Saved", false, |_, _, _| {}),
            ),
        )
        .child(section_label("Scaffold", theme))
        .child(
            div().h(px(240.0)).child(
                Scaffold::new(theme)
                    .top_bar(TopAppBar::small("Scaffold", theme))
                    .body(div().p_4().child("Body")),
            ),
        )
}
