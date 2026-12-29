//! The shared components.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::MaterialTheme;
use gpui_pocket_ui::shared;

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme, dark: bool) -> Div {
    column()
        .child(section_label("Progress bars", theme))
        .child(shared::progress_bars(dark))
        .child(section_label("Avatars", theme))
        .child(shared::avatars(dark))
        .child(section_label("Badges", theme))
        .child(shared::badges(dark))
        .child(section_label("Stat cards", theme))
        .child(shared::stat_cards(dark))
        .child(section_label("Skeleton loaders", theme))
        .child(shared::skeleton_loaders(dark))
}
