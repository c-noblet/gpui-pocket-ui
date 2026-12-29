//! App bars, navigation, tabs and scaffold.

use gpui::{Div, div, prelude::*, px};
use gpui_pocket_ui::icon::{CHECK, Icon, MENU, MORE, SEARCH};
use gpui_pocket_ui::material::{
    BottomAppBar, Button, MaterialTheme, NavigationBarBuilder, NavigationRail, Scaffold, TabBar,
    TopAppBar, TopAppBarVariant, Variant,
};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme, dark: bool) -> Div {
    bars(column(), theme)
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
                    .top_bar(TopAppBar::new("scaffold-bar", "Scaffold"))
                    .body(div().p_4().child("Body")),
            ),
        )
}

fn bars(page: Div, theme: MaterialTheme) -> Div {
    page.child(section_label("Top app bar", theme))
        .child(
            TopAppBar::new("bar-small", "Small")
                .leading(Button::icon("bar-menu", Icon::new(MENU, "Menu")))
                .action(Button::icon(
                    "bar-search",
                    Icon::new(SEARCH, "Search in bar"),
                ))
                .action(Button::icon("bar-more", Icon::new(MORE, "More actions"))),
        )
        .child(TopAppBar::new("bar-scrolled", "Scrolled under").scrolled(true))
        .child(TopAppBar::new("bar-medium", "Medium").variant(TopAppBarVariant::Medium))
        .child(TopAppBar::new("bar-large", "Large").variant(TopAppBarVariant::Large))
        .child(section_label("Bottom app bar", theme))
        .child(
            BottomAppBar::new("bottom-bar", "Note actions")
                .action(Button::icon("bottom-search", Icon::new(SEARCH, "Search")))
                .action(Button::icon("bottom-more", Icon::new(MORE, "More")))
                .end(Button::icon("bottom-done", Icon::new(CHECK, "Done")).variant(Variant::Tonal)),
        )
}
