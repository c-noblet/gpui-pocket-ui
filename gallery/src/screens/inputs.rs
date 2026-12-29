//! The pages of the input Components.

use gpui::{Context, Div, prelude::*};
use gpui_pocket_ui::material::Select;
use gpui_pocket_ui::material::menu::MenuAnchor;
use gpui_pocket_ui::overlay::{OverlayHost, OverlayState};

use super::Router;
use crate::common::{column, section_label};

/// What the input pages hold.
pub(crate) struct State {
    size: Option<usize>,
    size_menu: OverlayState,
    size_anchor: MenuAnchor,
}

impl State {
    pub(crate) fn new(cx: &mut Context<Router>) -> Self {
        Self {
            size: None,
            size_menu: OverlayState::new(cx),
            size_anchor: MenuAnchor::new(),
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
