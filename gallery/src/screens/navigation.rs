//! App bars, navigation, tabs and scaffold.

use gpui::{Div, div, prelude::*, px};
use gpui_pocket_ui::material::{
    BottomAppBar, MaterialTheme, ModalNavigationDrawer, NavigationBarBuilder, NavigationDrawer,
    NavigationRail, Scaffold, TabBar, TopAppBar,
};

use crate::common::{column, section_label};

fn drawer(theme: MaterialTheme) -> NavigationDrawer {
    NavigationDrawer::new(theme)
        .section("Mail")
        .item("📥", "Inbox", true, |_, _, _| {})
        .item("📤", "Sent", false, |_, _, _| {})
}

/// The page.
pub fn render(theme: MaterialTheme, dark: bool) -> Div {
    column()
        .child(section_label("Top app bar", theme))
        .child(TopAppBar::medium("Medium", theme).leading_icon("←", |_, _, _| {}))
        .child(TopAppBar::large("Large", theme))
        .child(section_label("Bottom app bar", theme))
        .child(
            BottomAppBar::new(theme)
                .icon("🔍", false, |_, _, _| {})
                .icon("★", true, |_, _, _| {})
                .fab("+", |_, _, _| {}),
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
        .child(section_label("Navigation drawer", theme))
        .child(div().h(px(200.0)).child(drawer(theme)))
        .child(section_label("Modal navigation drawer", theme))
        .child(
            div().h(px(200.0)).relative().overflow_hidden().child(
                ModalNavigationDrawer::new(theme)
                    .drawer(drawer(theme))
                    .open(true),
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
