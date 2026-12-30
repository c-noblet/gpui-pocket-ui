//! Menu and search view.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::material::{Button, Card, Variant};

use super::{Router, overlays};
use crate::common::{column, section_label};

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.overlays;
    let open = overlays::opens(cx, |s| &mut s.menu);
    column()
        .child(section_label("Menu"))
        .child(
            div().flex().child(
                state
                    .menu_anchor
                    .wrap(Button::new("open-menu", "Edit").on_click(open)),
            ),
        )
        .child(state.chosen)
        .child(section_label("Menu over a card"))
        .child(
            Card::new("menu-card", "Recipe")
                .fill(|colors| colors.surface_container_lowest)
                .child(
                    div().flex().child(
                        state.card_anchor.wrap(
                            Button::new("open-card-menu", "Edit the recipe")
                                .variant(Variant::Text)
                                .on_click(overlays::opens(cx, |s| &mut s.card_menu)),
                        ),
                    ),
                ),
        )
        .child(section_label("Search view"))
        .child(
            div()
                .flex()
                .child(
                    Button::new("open-search", "Search the mail").on_click(cx.listener(
                        |this, _, window, cx| {
                            this.overlays.open_search(window, cx);
                            cx.notify();
                        },
                    )),
                ),
        )
}
