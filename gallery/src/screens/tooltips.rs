//! Tooltips, plain and rich.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::icon::{self, Icon};
use gpui_pocket_ui::material::{Button, MaterialTheme, Tooltip};

use super::{Router, overlays};
use crate::common::{column, section_label};

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    column()
        .child(section_label("Plain: hold, hover or tab", theme))
        .child(div().flex().child(Tooltip::new(
            "tip-search",
            "Search the mail",
            Button::icon("tip-target", Icon::new(icon::SEARCH, "Search the mail")),
        )))
        .child(section_label("Rich", theme))
        .child(div().flex().child(router.overlays.tip_anchor.wrap(
            Button::new("open-tip", "About the bin").on_click(overlays::opens(cx, |s| &mut s.tip)),
        )))
        .child(router.overlays.chosen)
}
