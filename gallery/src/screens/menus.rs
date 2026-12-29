//! Menu and search view.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::material::{Button, MaterialTheme};

use super::{Router, overlays};
use crate::common::{column, section_label};

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    let state = &router.overlays;
    let open = overlays::opens(cx, |s| &mut s.menu);
    column()
        .child(section_label("Menu", theme))
        .child(
            div().flex().child(
                state
                    .menu_anchor
                    .wrap(Button::new("open-menu", "Edit").on_click(open)),
            ),
        )
        .child(state.chosen)
        .child(section_label("Search view", theme))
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
