//! What the pages open over the window: it has to sit at the root, in the `OverlayHost`.

use gpui::{App, Context, Entity, Window, prelude::*};
use gpui_pocket_ui::icon;
use gpui_pocket_ui::material::{
    BottomSheet, Button, Dialog, DialogOption, DrawerItem, FullScreenDialog, Menu, MenuAnchor,
    MenuItem, NavigationDrawer, RichTooltip, SearchSuggestion, SearchView, SimpleDialog, Submenu,
    TextField, Variant,
};
use gpui_pocket_ui::overlay::{OverlayHost, OverlayState};

use super::Router;

/// Whether each of them is open, and what was last chosen in one.
pub(crate) struct State {
    pub(crate) menu: OverlayState,
    pub(crate) menu_anchor: MenuAnchor,
    /// A menu that opens over a card.
    pub(crate) card_menu: OverlayState,
    pub(crate) card_anchor: MenuAnchor,
    wrap_lines: bool,
    export_open: bool,
    pub(crate) account: OverlayState,
    pub(crate) event: OverlayState,
    pub(crate) share: OverlayState,
    pub(crate) places: OverlayState,
    places_expanded: bool,
    pub(crate) drawer: OverlayState,
    pub(crate) tip: OverlayState,
    pub(crate) tip_anchor: MenuAnchor,
    pub(crate) search: OverlayState,
    query: Entity<TextField>,
    pub(crate) remove: OverlayState,
    pub(crate) rename: OverlayState,
    name: Entity<TextField>,
    pub(crate) publish: OverlayState,
    pub(crate) update: OverlayState,
    pub(crate) chosen: &'static str,
}

impl State {
    pub(crate) fn new(cx: &mut App) -> Self {
        Self {
            menu: OverlayState::new(cx),
            menu_anchor: MenuAnchor::new(),
            card_menu: OverlayState::new(cx),
            card_anchor: MenuAnchor::new(),
            wrap_lines: false,
            export_open: false,
            account: OverlayState::new(cx),
            event: OverlayState::new(cx),
            share: OverlayState::new(cx),
            places: OverlayState::new(cx),
            places_expanded: false,
            drawer: OverlayState::new(cx),
            tip: OverlayState::new(cx),
            tip_anchor: MenuAnchor::new(),
            search: OverlayState::new(cx),
            query: cx.new(|cx| TextField::search_bar("query", "Search the mail", cx)),
            remove: OverlayState::new(cx),
            rename: OverlayState::new(cx),
            name: cx.new(|cx| {
                TextField::new("dialog-name", "New name", cx)
                    .placeholder("New name, as written on the sign")
                    .hide_label()
                    .height(48.0)
            }),
            publish: OverlayState::new(cx),
            update: OverlayState::new(cx),
            chosen: "Nothing chosen yet",
        }
    }
}

impl State {
    /// Show the search view, ready to be typed in.
    pub(crate) fn open_search(&mut self, window: &mut Window, cx: &mut App) {
        self.search.open(window, cx);
        self.query.update(cx, |field, cx| field.focus(window, cx));
    }
}

/// Which overlay.
pub(crate) type Pick = fn(&mut State) -> &mut OverlayState;

/// A listener that opens the overlay `pick` gives.
pub(crate) fn opens<E: 'static>(
    cx: &mut Context<Router>,
    pick: Pick,
) -> impl Fn(&E, &mut Window, &mut App) + 'static + use<E> {
    let router = cx.entity();
    move |_, window, app| {
        router.update(app, |this, ctx| {
            pick(&mut this.overlays).open(window, ctx);
            ctx.notify();
        });
    }
}

/// A listener that closes it, remembering `chosen` when it is a choice.
pub(crate) fn closes<E: 'static>(
    cx: &mut Context<Router>,
    pick: Pick,
    chosen: Option<&'static str>,
) -> impl Fn(&E, &mut Window, &mut App) + 'static + use<E> {
    let router = cx.entity();
    move |_, window, app| {
        router.update(app, |this, ctx| {
            pick(&mut this.overlays).close(window, ctx);
            if let Some(chosen) = chosen {
                this.overlays.chosen = chosen;
            }
            ctx.notify();
        });
    }
}

fn menu<'a>(state: &'a State, cx: &mut Context<Router>) -> Menu<'a> {
    let pick: Pick = |s| &mut s.menu;
    Menu::new(
        &state.menu,
        &state.menu_anchor,
        "Edit",
        closes(cx, pick, None),
    )
    .header("Selection")
    .item(
        MenuItem::new("menu-copy", "Copy")
            .trailing("Ctrl C")
            .on_click(closes(cx, pick, Some("Copy"))),
    )
    .item(
        MenuItem::new("menu-wrap", "Wrap lines")
            .checked(state.wrap_lines)
            .on_click(cx.listener(|this, _, _, cx| {
                this.overlays.wrap_lines = !this.overlays.wrap_lines;
                cx.notify();
            })),
    )
    .divider()
    .item(MenuItem::new("menu-paste", "Paste").disabled(true))
    .item(
        MenuItem::new("menu-delete", "Delete")
            .destructive()
            .on_click(closes(cx, pick, Some("Delete"))),
    )
    .submenu(
        Submenu::new("menu-export", "Export", "expanded", "collapsed")
            .expanded(state.export_open)
            .on_toggle(cx.listener(|this, _, _, cx| {
                this.overlays.export_open = !this.overlays.export_open;
                cx.notify();
            }))
            .item(MenuItem::new("menu-pdf", "As PDF").on_click(closes(cx, pick, Some("PDF"))))
            .item(MenuItem::new("menu-text", "As text").on_click(closes(cx, pick, Some("Text")))),
    )
}

fn card_menu<'a>(state: &'a State, cx: &mut Context<Router>) -> Menu<'a> {
    let pick: Pick = |s| &mut s.card_menu;
    Menu::new(
        &state.card_menu,
        &state.card_anchor,
        "Recipe",
        closes(cx, pick, None),
    )
    .item(MenuItem::new("card-share", "Share").on_click(closes(cx, pick, Some("Share"))))
    .item(MenuItem::new("card-delete", "Delete").on_click(closes(cx, pick, Some("Delete"))))
}

fn account<'a>(state: &'a State, cx: &mut Context<Router>) -> SimpleDialog<'a> {
    let pick: Pick = |s| &mut s.account;
    SimpleDialog::new(&state.account, "Account", closes(cx, pick, None))
        .item(
            DialogOption::new("account-work", "Work")
                .selected(state.chosen == "Work")
                .on_click(closes(cx, pick, Some("Work"))),
        )
        .item(
            DialogOption::new("account-home", "Home")
                .selected(state.chosen == "Home")
                .on_click(closes(cx, pick, Some("Home"))),
        )
}

fn event<'a>(state: &'a State, cx: &mut Context<Router>) -> FullScreenDialog<'a> {
    let pick: Pick = |s| &mut s.event;
    FullScreenDialog::new(
        &state.event,
        "New calendar event",
        "Close",
        closes(cx, pick, None),
    )
    .action("Save", closes(cx, pick, Some("Event saved")))
    .fill(|colors| colors.surface_container_lowest)
    .child(gpui::div().child("What the event needs goes here. ".repeat(40)))
}

fn share<'a>(state: &'a State, cx: &mut Context<Router>) -> BottomSheet<'a> {
    let pick: Pick = |s| &mut s.share;
    BottomSheet::new(&state.share, "Share", "Close", closes(cx, pick, None))
        .child(
            Button::new("share-link", "Copy the link")
                .variant(Variant::Text)
                .on_click(closes(cx, pick, Some("Link copied"))),
        )
        .child(
            Button::new("share-mail", "Send by mail")
                .variant(Variant::Text)
                .on_click(closes(cx, pick, Some("Mail chosen"))),
        )
}

fn places<'a>(state: &'a State, cx: &mut Context<Router>) -> BottomSheet<'a> {
    let pick: Pick = |s| &mut s.places;
    let sheet = BottomSheet::new(&state.places, "Places", "Close", closes(cx, pick, None))
        .expandable(
            state.places_expanded,
            "Show all places",
            "Show fewer places",
            cx.listener(|this, expanded, _, cx| {
                this.overlays.places_expanded = *expanded;
                cx.notify();
            }),
        );
    (1..=12).fold(sheet, |sheet, place| {
        sheet.child(gpui::div().py_3().child(format!("Place number {place}")))
    })
}

/// The destinations of both drawers; `id` keeps their ids apart.
pub(crate) fn destinations(
    id: &'static str,
    state: &State,
    cx: &mut Context<Router>,
) -> NavigationDrawer {
    let pick: Pick = |s| &mut s.drawer;
    let item = |key: &str, label: &'static str, router: &mut Context<Router>| {
        DrawerItem::new(gpui::SharedString::from(format!("{id}-{key}")), label)
            .selected(state.chosen == label)
            .on_click(closes(router, pick, Some(label)))
    };
    NavigationDrawer::new(id, "Mail")
        .headline("Mail")
        .item(item("inbox", "Inbox", cx).badge("24"))
        .item(item("sent", "Sent", cx))
        .divider()
        .item(item("bin", "Bin", cx))
}

fn tip<'a>(state: &'a State, cx: &mut Context<Router>) -> RichTooltip<'a> {
    let pick: Pick = |s| &mut s.tip;
    RichTooltip::new(
        &state.tip,
        &state.tip_anchor,
        "Auto-delete",
        "What stays in the bin for 30 days is deleted.",
        closes(cx, pick, None),
    )
    .action("Keep longer", closes(cx, pick, Some("Keep longer")))
}

fn search<'a>(state: &'a State, cx: &mut Context<Router>) -> SearchView<'a> {
    let pick: Pick = |s| &mut s.search;
    let found = |id: &'static str, label: &'static str, router: &mut Context<Router>| {
        SearchSuggestion::new(id, label)
            .icon(icon::SEARCH)
            .on_click(closes(router, pick, Some(label)))
    };
    SearchView::new(
        &state.search,
        "Search",
        "Back",
        &state.query,
        closes(cx, pick, None),
    )
    .child(found("found-invoices", "Invoices", cx))
    .child(found("found-travel", "Travel", cx))
}

/// A confirmation of something that cannot be undone.
fn remove<'a>(state: &'a State, cx: &mut Context<Router>) -> Dialog<'a> {
    let pick: Pick = |s| &mut s.remove;
    Dialog::new(&state.remove, "Delete the list?", closes(cx, pick, None))
        .body("Its words are deleted with it.")
        .destructive()
        .dismiss("Cancel", closes(cx, pick, None))
        .confirm("Delete", closes(cx, pick, Some("List deleted")))
}

/// A field under the title.
fn rename<'a>(state: &'a State, cx: &mut Context<Router>) -> Dialog<'a> {
    let pick: Pick = |s| &mut s.rename;
    Dialog::new(&state.rename, "Rename", closes(cx, pick, None))
        .child(state.name.clone())
        .dismiss("Cancel", closes(cx, pick, None))
        .confirm("Rename", closes(cx, pick, Some("Renamed")))
}

fn publish<'a>(state: &'a State, cx: &mut Context<Router>) -> Dialog<'a> {
    let pick: Pick = |s| &mut s.publish;
    Dialog::new(&state.publish, "Publish now?", closes(cx, pick, None))
        .body("Everyone with the link can read it.")
        .dismiss("Later", closes(cx, pick, None))
        .confirm("Publish", closes(cx, pick, Some("Published")))
        .confirm_variant(Variant::Filled)
        .dismiss_variant(Variant::Tonal)
}

/// Two long labels, for the setting that narrows the actions of a dialog.
fn update<'a>(state: &'a State, cx: &mut Context<Router>) -> Dialog<'a> {
    let pick: Pick = |s| &mut s.update;
    Dialog::new(&state.update, "Update", closes(cx, pick, None))
        .body("A new version is ready.")
        .dismiss("Plus tard", closes(cx, pick, None))
        .confirm("Télécharger", closes(cx, pick, Some("Downloading")))
        .confirm_variant(Variant::Filled)
        .dismiss_variant(Variant::Tonal)
}

/// Add every overlay of the gallery to `host`.
pub(crate) fn host(host: OverlayHost, state: &State, cx: &mut Context<Router>) -> OverlayHost {
    host.overlay(menu(state, cx))
        .overlay(card_menu(state, cx))
        .overlay(account(state, cx))
        .overlay(event(state, cx))
        .overlay(share(state, cx))
        .overlay(places(state, cx))
        .overlay(tip(state, cx))
        .overlay(search(state, cx))
        .overlay(remove(state, cx))
        .overlay(rename(state, cx))
        .overlay(publish(state, cx))
        .overlay(update(state, cx))
        .overlay(
            destinations("modal", state, cx)
                .fill(|colors| colors.surface_container_high)
                .modal(&state.drawer, closes(cx, |s| &mut s.drawer, None)),
        )
}
