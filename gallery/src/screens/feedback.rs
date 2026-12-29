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
        .child(LinearProgressIndicator::new("linear", "Upload").progress(0.6))
        .child(LinearProgressIndicator::new("linear-unknown", "Searching"))
        .child(section_label("Circular progress", theme))
        .child(CircularProgressIndicator::new("circular", "Download").progress(0.6))
        .child(CircularProgressIndicator::new(
            "circular-unknown",
            "Loading",
        ))
        .child(section_label("Snackbar", theme))
        .child(snackbar(dark))
}
