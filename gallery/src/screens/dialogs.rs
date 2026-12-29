//! Dialogs and bottom sheet.

use gpui::{Context, Div, div, prelude::*, px};
use gpui_pocket_ui::material::{Button, FullScreenDialog, MaterialTheme, bottom_sheet};

use super::{Router, overlays};
use crate::common::{column, section_label};

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    let answer = router.answer.unwrap_or("Not asked yet");
    column()
        .child(section_label("Basic dialog", theme))
        .child(div().flex().child(
            Button::new("open-dialog", "Open dialog").on_click(cx.listener(
                |this, _, window, cx| {
                    this.dialog.open(window, cx);
                    cx.notify();
                },
            )),
        ))
        .child(answer)
        .child(section_label("Simple dialog", theme))
        .child(
            div().flex().child(
                Button::new("open-account", "Choose an account")
                    .on_click(overlays::opens(cx, |s| &mut s.account)),
            ),
        )
        .child(router.overlays.chosen)
        .child(section_label("Full screen dialog", theme))
        .child(
            div().h(px(240.0)).child(
                FullScreenDialog::new(theme)
                    .title("New event")
                    .close_button(|_, _, _| {})
                    .save_button("Save", |_, _, _| {}),
            ),
        )
        .child(section_label("Bottom sheet", theme))
        .child(bottom_sheet(router.dark_mode))
}
