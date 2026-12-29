//! The Glass components.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::glass;

use crate::common::{column, section_label};

/// The page.
pub fn render(dark: bool) -> Div {
    column()
        .child(section_label("Hero card"))
        .child(glass::hero_card(dark))
        .child(section_label("Buttons"))
        .child(glass::buttons_row(dark))
        .child(section_label("Segmented control"))
        .child(glass::segmented_control(dark))
        .child(section_label("Settings list"))
        .child(glass::settings_list(dark))
        .child(section_label("Notification banners"))
        .child(glass::notification_banners(dark))
        .child(section_label("Search bar"))
        .child(glass::search_bar(dark))
        .child(section_label("Sliders"))
        .child(glass::sliders(dark))
        .child(section_label("Tab bar"))
        .child(glass::tab_bar(dark))
}
