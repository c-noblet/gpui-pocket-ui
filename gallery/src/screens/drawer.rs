//! Navigation drawer, standing and modal.

use gpui::{Context, Div, div, prelude::*, px};
use gpui_pocket_ui::material::{Button, MaterialTheme};

use super::{Router, overlays};
use crate::common::{column, section_label};

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    column()
        .child(section_label("Modal drawer", theme))
        .child(
            div().flex().child(
                Button::new("open-drawer", "Open drawer")
                    .on_click(overlays::opens(cx, |s| &mut s.drawer)),
            ),
        )
        .child(router.overlays.chosen)
        .child(section_label("Standing drawer", theme))
        .child(div().flex().h(px(320.0)).child(overlays::destinations(
            "standing",
            &router.overlays,
            cx,
        )))
}
