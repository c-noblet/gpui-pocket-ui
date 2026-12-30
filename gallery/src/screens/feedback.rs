//! Progress indicators and snackbar.

use gpui::{Context, Div, prelude::*};
use gpui_pocket_ui::icon::{CLOSE, Icon};
use gpui_pocket_ui::material::{
    Button, CircularProgressIndicator, LinearProgressIndicator, Snackbar, SnackbarDuration, Variant,
};

use super::Router;
use crate::common::{column, section_label};

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    let show = |id: &'static str, label: &'static str, message: fn() -> Snackbar| {
        let bars = router.snackbars.clone();
        Button::new(id, label)
            .variant(Variant::Outlined)
            .on_click(move |_, _, app| {
                bars.update(app, |host, context| host.show(message(), context));
            })
    };

    column()
        .child(section_label("Linear progress"))
        .child(LinearProgressIndicator::new("linear", "Upload").progress(router.done))
        .child(LinearProgressIndicator::new("linear-unknown", "Searching"))
        .child(section_label("Circular progress"))
        .child(CircularProgressIndicator::new("circular", "Download").progress(router.done))
        .child(CircularProgressIndicator::new(
            "circular-unknown",
            "Loading",
        ))
        .child(
            Button::new("step", "Step forward").on_click(cx.listener(|this, _, _, cx| {
                this.done = if this.done >= 1.0 {
                    0.0
                } else {
                    this.done + 0.2
                };
                cx.notify();
            })),
        )
        .child(section_label("Snackbar"))
        .child(show("snack-short", "A short message", || {
            Snackbar::new("Draft saved")
        }))
        .child(show("snack-action", "With an action", || {
            Snackbar::new("Message deleted")
                .action("Undo", |_, _, _| log::info!("undone"))
                .close(Icon::new(CLOSE, "Dismiss"))
        }))
        .child(show("snack-stacked", "A message over its buttons", || {
            Snackbar::new("Import finished. This phone now holds 3 lists.")
                .action("View", |_, _, _| log::info!("viewed"))
                .close(Icon::new(CLOSE, "Dismiss"))
        }))
        .child(show("snack-long", "A long message", || {
            Snackbar::new("Connection lost. Changes will be sent when you are back online.")
                .duration(SnackbarDuration::Long)
        }))
}
