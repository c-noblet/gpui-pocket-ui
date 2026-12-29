//! A table, a banner, empty states, images, a carousel and a pager.

use gpui::{Context, Div, prelude::*};
use gpui_pocket_ui::material::{Column, DataTable, SortOrder};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
#[derive(Default)]
pub(crate) struct State {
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

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    column()
        .child(section_label("Data table"))
        .child(table(router, cx))
}
