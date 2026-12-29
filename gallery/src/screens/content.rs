//! A table, a banner, empty states, images, a carousel and a pager.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::icon::{CLOSE, SEARCH};
use gpui_pocket_ui::material::{Button, Card, Column, DataTable, EmptyState, SortOrder, Variant};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
#[derive(Default)]
pub(crate) struct State {
    /// Whether the banner was dismissed.
    dismissed: bool,
    /// The column the table is sorted by, and whether from the largest.
    sort: (usize, bool),
}

/// City, nights and price.
const TRIPS: [(&str, u32, u32); 3] = [("Lyon", 2, 180), ("Nantes", 5, 340), ("Brest", 3, 210)];

fn table(router: &Router, cx: &mut Context<Router>) -> DataTable {
    let (by, descending) = router.content.sort;
    let mut trips = TRIPS;
    match by {
        0 => trips.sort_by_key(|trip| trip.0),
        1 => trips.sort_by_key(|trip| trip.1),
        _ => trips.sort_by_key(|trip| trip.2),
    }
    if descending {
        trips.reverse();
    }
    let (order, spoken) = if descending {
        (SortOrder::Descending, "sorted descending")
    } else {
        (SortOrder::Ascending, "sorted ascending")
    };
    let table = DataTable::new("trips", "Trips")
        .column(Column::new("City", 140.0).sortable())
        .column(Column::new("Nights", 110.0).numeric().sortable())
        .column(Column::new("Price", 110.0).numeric().sortable())
        .column(Column::new("Note", 180.0))
        .sorted(by, order, spoken)
        .on_sort(cx.listener(|this, &column, _, cx| {
            let largest_first = this.content.sort == (column, false);
            this.content.sort = (column, largest_first);
            cx.notify();
        }));
    trips
        .into_iter()
        .fold(table, |table, (city, nights, price)| {
            table.row([
                city.to_owned(),
                nights.to_string(),
                format!("{price} EUR"),
                "Refundable until the day before".to_owned(),
            ])
        })
}

fn banner(router: &Router, page: Div, cx: &mut Context<Router>) -> Div {
    let page = page.child(section_label("Banner"));
    if router.content.dismissed {
        return page.child(
            Button::new("banner-again", "Show the banner").on_click(cx.listener(
                |this, _, _, cx| {
                    this.content.dismissed = false;
                    cx.notify();
                },
            )),
        );
    }
    let dismiss = cx.listener(|this, _, _, cx| {
        this.content.dismissed = true;
        cx.notify();
    });
    page.child(
        Card::new("banner", "No connection")
            .body("No connection. Changes are kept on this phone and sent later.")
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("banner-dismiss", "Dismiss")
                            .variant(Variant::Text)
                            .on_click(dismiss),
                    )
                    .child(Button::new("banner-retry", "Retry").variant(Variant::Text)),
            ),
    )
}

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    banner(router, column(), cx)
        .child(section_label("Data table"))
        .child(table(router, cx))
        .child(section_label("Empty and error state"))
        .child(
            EmptyState::new("empty", "No messages")
                .icon(SEARCH)
                .body("New messages show up here."),
        )
        .child(
            EmptyState::new("failed", "Could not load the trips")
                .error()
                .icon(CLOSE)
                .body("Check the connection.")
                .action(Button::new("reload", "Retry")),
        )
}
