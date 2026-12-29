//! The pages of the input Components.

use gpui::{App, Context, Div, Entity, prelude::*};
use gpui_pocket_ui::material::menu::MenuAnchor;
use gpui_pocket_ui::material::text_field::{TextField, TextFieldEvent};
use gpui_pocket_ui::material::{Autocomplete, Select};
use gpui_pocket_ui::overlay::{OverlayHost, OverlayState};

use super::Router;
use crate::common::{column, section_label};

/// What the input pages hold.
pub(crate) struct State {
    size: Option<usize>,
    size_menu: OverlayState,
    size_anchor: MenuAnchor,
    city: Entity<TextField>,
    city_typed: bool,
}

impl State {
    pub(crate) fn new(cx: &mut Context<Router>) -> Self {
        let city = cx.new(|cx| TextField::new("city", "City", cx));
        cx.subscribe(&city, |this: &mut Router, _, event, cx| {
            if *event == TextFieldEvent::Changed {
                this.inputs.city_typed = true;
                cx.notify();
            }
        })
        .detach();
        Self {
            size: None,
            size_menu: OverlayState::new(cx),
            size_anchor: MenuAnchor::new(),
            city,
            city_typed: false,
        }
    }
}

fn size(state: &State) -> Select {
    Select::new("size", "Size")
        .option("Small")
        .option("Medium")
        .option("Large")
        .selected(state.size)
}

/// The select page.
pub(crate) fn select(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let field = size(state)
        .supporting("Used for new orders")
        .on_open(cx.listener(|this, _, window, cx| {
            this.inputs.size_menu.open(window, cx);
            cx.notify();
        }));
    column()
        .child(section_label("Select"))
        .child(state.size_anchor.wrap(field))
        .child(section_label("Error"))
        .child(
            Select::new("size-error", "Colour")
                .option("Red")
                .error(Some("Pick a colour".into())),
        )
        .child(section_label("Disabled"))
        .child(
            Select::new("size-off", "Country")
                .option("France")
                .selected(Some(0))
                .disabled(true),
        )
}

/// The overlays of the input pages.
pub(crate) fn host(host: OverlayHost, state: &State, cx: &mut Context<Router>) -> OverlayHost {
    host.overlay(size(state).menu(
        &state.size_menu,
        &state.size_anchor,
        cx.listener(|this: &mut Router, index: &usize, window, cx| {
            this.inputs.size = Some(*index);
            this.inputs.size_menu.close(window, cx);
            cx.notify();
        }),
        cx.listener(|this: &mut Router, _, window, cx| {
            this.inputs.size_menu.close(window, cx);
            cx.notify();
        }),
    ))
}

const CITIES: [&str; 6] = ["Lille", "Lyon", "Marseille", "Nantes", "Paris", "Pau"];

fn matching(state: &State, cx: &App) -> Vec<&'static str> {
    let typed = state.city.read(cx).text().to_lowercase();
    let open = state.city_typed && !typed.is_empty();
    CITIES
        .into_iter()
        .filter(|city| open && city.to_lowercase().starts_with(&typed))
        .collect()
}

/// The autocomplete page.
pub(crate) fn autocomplete(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let found = matching(state, cx);
    let count = format!("{} cities", found.len());
    let mut list = Autocomplete::new("cities", count, &state.city).on_select(cx.listener(
        |this: &mut Router, index: &usize, window, cx| {
            let Some(city) = matching(&this.inputs, cx).get(*index).copied() else {
                return;
            };
            this.inputs.city_typed = false;
            this.inputs
                .city
                .update(cx, |field, cx| field.set_text(city, window, cx));
            cx.notify();
        },
    ));
    for city in found {
        list = list.suggestion(city);
    }
    column()
        .child(section_label("Type a French city, such as \"pa\""))
        .child(list)
}
