//! The Glass components.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::glass;
use gpui_pocket_ui::material::MaterialTheme;

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme, dark: bool) -> Div {
    column()
        .child(section_label("Hero card", theme))
        .child(glass::hero_card(dark))
        .child(section_label("Buttons", theme))
        .child(glass::buttons_row(dark))
        .child(section_label("Segmented control", theme))
        .child(glass::segmented_control(dark))
        .child(section_label("Settings list", theme))
        .child(glass::settings_list(dark))
        .child(section_label("Notification banners", theme))
        .child(glass::notification_banners(dark))
        .child(section_label("Search bar", theme))
        .child(glass::search_bar(dark))
        .child(section_label("Sliders", theme))
        .child(glass::sliders(dark))
        .child(section_label("Tab bar", theme))
        .child(glass::tab_bar(dark))
}
