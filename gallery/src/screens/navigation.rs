//! App bars, navigation, tabs and scaffold.

use gpui::{Context, Div, div, prelude::*, px};
use gpui_pocket_ui::icon::{CHECK, CLOSE, Icon, MENU, MORE, SEARCH};
use gpui_pocket_ui::material::{
    BottomAppBar, Button, Destination, NavigationBar, NavigationRail, Scaffold, Tab, TabBar,
    TabBarVariant, TopAppBar, TopAppBarVariant, Variant,
};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
#[derive(Default)]
pub(crate) struct State {
    place: usize,
    section: usize,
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

/// A tab that the page selects.
fn section(
    router: &Router,
    cx: &mut Context<Router>,
    id: &'static str,
    label: &'static str,
    index: usize,
) -> Tab {
    Tab::new(id, label)
        .selected(router.navigation.section == index)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.navigation.section = index;
            cx.notify();
        }))
}

/// The bars and the rail on a role of the app's choice.
fn filled() -> Div {
    column()
        .child(
            TopAppBar::new("bar-filled", "Filled bar").fill(|colors| colors.surface_container_high),
        )
        .child(
            TabBar::new("tabs-filled", "Filled tabs")
                .fill(|colors| colors.surface_container_high)
                .tab(Tab::new("filled-tab", "Filled tab").selected(true)),
        )
        .child(
            div().h(px(96.0)).child(
                NavigationRail::new("rail-filled", "Filled rail")
                    .fill(|colors| colors.surface_container_high)
                    .destination(Destination::new("filled-place", "Filled place", MENU)),
            ),
        )
        .child(
            div().h(px(96.0)).child(
                Scaffold::new("scaffold-filled", "Filled screen")
                    .embedded()
                    .fill(|colors| colors.surface_container_high)
                    .body(div().p_4().child("Filled body")),
            ),
        )
}

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    bars(column())
        .child(section_label("Navigation bar"))
        .child(
            NavigationBar::new("nav-bar", "Places")
                .destination(place(router, cx, "bar-home", "Home", MENU, 0))
                .destination(place(router, cx, "bar-find", "Find", SEARCH, 1).badge("3"))
                .destination(Destination::new("bar-off", "Closed", CLOSE).disabled(true)),
        )
        .child(section_label("Tab bar"))
        .child(
            TabBar::new("tabs", "Sections")
                .tab(section(router, cx, "tab-first", "First", 0).icon(CHECK))
                .tab(
                    section(router, cx, "tab-second", "Second", 1)
                        .icon(SEARCH)
                        .badge("3"),
                )
                .tab(
                    Tab::new("tab-off", "Closed section")
                        .icon(CLOSE)
                        .disabled(true),
                ),
        )
        .child(
            TabBar::new("subtabs", "Subsections")
                .variant(TabBarVariant::Secondary)
                .scrollable(true)
                .tab(section(router, cx, "sub-first", "Overview", 0))
                .tab(section(router, cx, "sub-second", "Details of the trip", 1))
                .tab(Tab::new("sub-third", "Documents"))
                .tab(Tab::new("sub-fourth", "Participants")),
        )
        .child(section_label("Navigation rail"))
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
        .child(section_label("On another background"))
        .child(filled())
        .child(section_label("Scaffold"))
        .child(
            div().h(px(240.0)).child(
                Scaffold::new("scaffold", "Example screen")
                    .embedded()
                    .top_bar(TopAppBar::new("scaffold-bar", "Scaffold"))
                    .body(div().p_4().child("Body"))
                    .floating(
                        Button::icon("scaffold-add", Icon::new(CHECK, "Add"))
                            .variant(Variant::Tonal),
                    ),
            ),
        )
}

fn bars(page: Div) -> Div {
    page.child(section_label("Top app bar"))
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
        .child(section_label("Bottom app bar"))
        .child(
            BottomAppBar::new("bottom-bar", "Note actions")
                .action(Button::icon("bottom-search", Icon::new(SEARCH, "Search")))
                .action(Button::icon("bottom-more", Icon::new(MORE, "More")))
                .end(Button::icon("bottom-done", Icon::new(CHECK, "Done")).variant(Variant::Tonal)),
        )
}
