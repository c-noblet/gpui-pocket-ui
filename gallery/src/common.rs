// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
//! What the gallery pages are laid out with.

use gpui::{App, Div, Window, div, prelude::*};
use gpui_pocket_ui::theme::Theme;

/// A page or a row of a page.
pub fn column() -> Div {
    div().flex().flex_col().gap_3().p_4()
}

/// The label above a group of components.
pub fn section_label(title: &str) -> impl IntoElement {
    SectionLabel(title.to_uppercase())
}

#[derive(IntoElement)]
struct SectionLabel(String);

impl RenderOnce for SectionLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_xs()
            .text_color(Theme::colors(window, cx).on_surface_variant)
            .px_1()
            .child(self.0)
    }
}
