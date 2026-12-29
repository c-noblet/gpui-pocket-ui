//! Progress indicators and snackbar.

use gpui::{Div, prelude::*};
use gpui_pocket_ui::material::{
    CircularProgressIndicator, LinearProgressIndicator, MaterialTheme, snackbar,
};

use crate::common::{column, section_label};

/// The page.
pub fn render(theme: MaterialTheme, dark: bool) -> Div {
    column()
        .child(section_label("Linear progress", theme))
        .child(LinearProgressIndicator::new(theme).progress(0.6))
        .child(section_label("Circular progress", theme))
        .child(CircularProgressIndicator::new(theme).progress(0.6))
        .child(section_label("Snackbar", theme))
        .child(snackbar(dark))
}
