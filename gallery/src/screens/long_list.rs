//! A long list: more items at its end, pull to refresh.

use std::time::Duration;

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::material::{ListTile, LongList, LongListState};

use super::Router;

/// Items added at a time.
const BATCH: usize = 50;
/// The list stops growing here.
const MOST: usize = 1000;
/// How long the pretended reload takes.
const RELOAD: Duration = Duration::from_secs(2);

/// What the page changes.
pub(crate) struct State {
    list: LongListState,
    refreshing: bool,
    refreshed: usize,
}

impl State {
    pub(crate) fn new() -> Self {
        Self {
            list: LongListState::new(BATCH),
            refreshing: false,
            refreshed: 0,
        }
    }
}

fn refresh(router: &mut Router, cx: &mut Context<Router>) {
    router.long_list.refreshing = true;
    cx.notify();
    cx.spawn(async move |page, app| {
        app.background_executor().timer(RELOAD).await;
        page.update(app, |loaded, context| {
            loaded.long_list.refreshing = false;
            loaded.long_list.refreshed = loaded.long_list.refreshed.saturating_add(1);
            context.notify();
        })
        .ok();
    })
    .detach();
}

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.long_list;
    let (list, refreshed) = (state.list.clone(), state.refreshed);
    let (grow, reload) = (cx.weak_entity(), cx.weak_entity());
    let more = list.clone();

    div().flex().flex_col().size_full().child(
        LongList::new("long-list", "Messages", &list, move |index, _, _| {
            ListTile::new(("message", index), format!("Message {index}"))
                .supporting(format!("Reloaded {refreshed} times"))
                .on_click(|_, _, _| {})
        })
        .on_end_reached(move |_, app| {
            more.set_count(more.count().saturating_add(BATCH).min(MOST));
            grow.update(app, |_, context| context.notify()).ok();
        })
        .on_refresh("Refresh", state.refreshing, move |_, app| {
            reload.update(app, refresh).ok();
        }),
    )
}
