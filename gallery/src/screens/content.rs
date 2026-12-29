//! A table, a banner, empty states, images, a carousel and a pager.

use std::sync::Arc;

use gpui::{App, Context, Div, Image, ImageFormat, ImageSource, Window, div, prelude::*};
use gpui_pocket_ui::icon::{CLOSE, SEARCH};
use gpui_pocket_ui::material::{
    Button, Card, Carousel, CarouselItem, Column, DataTable, EmptyState, Pager, Picture, SortOrder,
    Variant,
};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
#[derive(Default)]
pub(crate) struct State {
    /// The page of the pager.
    page: usize,
    /// Whether the banner was dismissed.
    dismissed: bool,
    /// The column the table is sorted by, and whether from the largest.
    sort: (usize, bool),
}

/// A drawing that stands for a photo.
const HARBOUR: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 90" width="640" height="360"><rect width="160" height="90" fill="#9ecbff"/><circle cx="120" cy="28" r="12" fill="#ffd166"/><rect y="56" width="160" height="34" fill="#1d5b79"/></svg>"##;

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
        .child(images(column().p_0()))
        .child(section_label("Carousel"))
        .child(carousel())
        .child(section_label("Pager"))
        .child(pager(router, cx))
}

fn pager(router: &Router, cx: &mut Context<Router>) -> Pager {
    ["Plan a trip", "Share it", "Keep it offline"]
        .into_iter()
        .fold(
            Pager::new("welcome", "Welcome").current(router.content.page),
            |pager, title| {
                pager.page(
                    title,
                    EmptyState::new(title, title).body("Swipe, or press a dot."),
                )
            },
        )
        .on_change(cx.listener(|this, &page, _, cx| {
            this.content.page = page;
            cx.notify();
        }))
}

fn carousel() -> Carousel {
    ["Lyon", "Brest", "Nantes", "Lille", "Nice"]
        .into_iter()
        .fold(Carousel::new("places", "Places"), |carousel, place| {
            carousel.item(CarouselItem::new(place).child(div().p_4().child(place)))
        })
}

/// A picture that loads, one that never does and one that cannot.
fn images(page: Div) -> Div {
    let drawn = Arc::new(Image::from_bytes(ImageFormat::Svg, HARBOUR.to_vec()));
    page.child(section_label("Image"))
        .child(Picture::new("picture", drawn, "A sun over the sea"))
        .child(
            Picture::new(
                "picture-loading",
                ImageSource::from(|_: &mut Window, _: &mut App| None),
                "A photo that is on its way",
            )
            .loading_label("Loading the photo"),
        )
        .child(
            Picture::new("picture-failed", "absent.png", "A photo that is not there")
                .error_label("The photo could not be loaded"),
        )
}
