//! App bars, navigation, tabs and scaffold.

use gpui::{Context, Div, div, prelude::*, px};
use gpui_pocket_ui::icon::{CHECK, CLOSE, Icon, MENU, MORE, SEARCH};
use gpui_pocket_ui::material::{
    BottomAppBar, Button, Destination, MaterialTheme, NavigationBar, NavigationRail, Scaffold,
    TabBar, TopAppBar, TopAppBarVariant, Variant,
};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
#[derive(Default)]
pub(crate) struct State {
    place: usize,
}

/// A destination that the page selects.
fn place(
    router: &Router,
    cx: &mut Context<Router>,
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    index: usize,
) -> Destination {
    Destination::new(id, label, icon)
        .selected(router.navigation.place == index)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.navigation.place = index;
            cx.notify();
        }))
}

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    bars(column(), theme)
        .child(section_label("Navigation bar", theme))
        .child(
            NavigationBar::new("nav-bar", "Places")
                .destination(place(router, cx, "bar-home", "Home", MENU, 0))
                .destination(place(router, cx, "bar-find", "Find", SEARCH, 1).badge("3"))
                .destination(Destination::new("bar-off", "Closed", CLOSE).disabled(true)),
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
                NavigationRail::new("rail", "Places, down the side")
                    .header(Button::icon(
                        "rail-menu",
                        Icon::new(MENU, "Menu of the rail"),
                    ))
                    .destination(place(router, cx, "rail-home", "Home", MENU, 0))
                    .destination(place(router, cx, "rail-find", "Find", SEARCH, 1).badge("3")),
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
