// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
//! What the gallery pages are laid out with.

use gpui::{Div, div, prelude::*, rgb};
use gpui_pocket_ui::material::MaterialTheme;

/// A page or a row of a page.
pub fn column() -> Div {
    div().flex().flex_col().gap_3().p_4()
}

/// The label above a group of components.
pub fn section_label(title: &str, theme: MaterialTheme) -> impl IntoElement {
    div()
        .text_xs()
        .text_color(rgb(theme.on_surface_variant))
        .px_1()
        .child(title.to_uppercase())
}
