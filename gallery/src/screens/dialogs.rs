//! Dialogs and bottom sheet.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::material::Button;

use super::{Router, overlays};
use crate::common::{column, section_label};

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    let answer = router.answer.unwrap_or("Not asked yet");
    column()
        .child(section_label("Basic dialog"))
        .child(div().flex().child(
            Button::new("open-dialog", "Open dialog").on_click(cx.listener(
                |this, _, window, cx| {
                    this.dialog.open(window, cx);
                    cx.notify();
                },
            )),
        ))
        .child(answer)
        .child(section_label(
            "Destructive, with a field, with a filled confirm",
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("open-remove", "Delete")
                        .on_click(overlays::opens(cx, |s| &mut s.remove)),
                )
                .child(
                    Button::new("open-rename", "Rename")
                        .on_click(overlays::opens(cx, |s| &mut s.rename)),
                )
                .child(
                    Button::new("open-publish", "Publish")
                        .on_click(overlays::opens(cx, |s| &mut s.publish)),
                )
                .child(
                    Button::new("open-update", "Update")
                        .on_click(overlays::opens(cx, |s| &mut s.update)),
                ),
        )
        .child(router.overlays.chosen)
        .child(section_label("Simple dialog"))
        .child(
            div().flex().child(
                Button::new("open-account", "Choose an account")
                    .on_click(overlays::opens(cx, |s| &mut s.account)),
            ),
        )
        .child(router.overlays.chosen)
        .child(section_label("Full screen dialog"))
        .child(div().flex().child(
            Button::new("open-event", "New event").on_click(overlays::opens(cx, |s| &mut s.event)),
        ))
        .child(section_label("Bottom sheet"))
        .child(div().flex().child(
            Button::new("open-share", "Share").on_click(overlays::opens(cx, |s| &mut s.share)),
        ))
        .child(section_label("Bottom sheet that opens partly"))
        .child(div().flex().child(
            Button::new("open-places", "Places").on_click(overlays::opens(cx, |s| &mut s.places)),
        ))
}
