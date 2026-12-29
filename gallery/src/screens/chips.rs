//! Chips and segmented buttons.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::icon;
use gpui_pocket_ui::material::{Chip, ChipKind, MaterialTheme, SegmentedButton};

use super::Router;

use crate::common::{column, section_label};

/// What the chips of the page hold.
pub(crate) struct State {
    near: bool,
    ada: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            near: true,
            ada: true,
        }
    }
}

fn chips(state: &State, cx: &mut Context<Router>) -> Div {
    let row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(Chip::new("chip-assist", "Assist").leading_icon(icon::SEARCH))
        .child(
            Chip::new("chip-filter", "Nearby")
                .kind(ChipKind::Filter)
                .selected(state.near)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.chips.near = !this.chips.near;
                    cx.notify();
                })),
        )
        .child(Chip::new("chip-suggestion", "Suggestion").kind(ChipKind::Suggestion))
        .child(Chip::new("chip-off", "Assist off").disabled(true))
        .child(
            Chip::new("chip-filter-off", "Filter off")
                .kind(ChipKind::Filter)
                .selected(true)
                .disabled(true),
        )
        .child(
            Chip::new("chip-restore", "Restore Ada").on_click(cx.listener(|this, _, _, cx| {
                this.chips.ada = true;
                cx.notify();
            })),
        );
    row.when(state.ada, |row| {
        row.child(
            Chip::new("chip-input", "Ada")
                .kind(ChipKind::Input)
                .on_remove(
                    "Remove Ada",
                    cx.listener(|this, _, _, cx| {
                        this.chips.ada = false;
                        cx.notify();
                    }),
                ),
        )
    })
}

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    column()
        .child(section_label("Chips", theme))
        .child(chips(&router.chips, cx))
        .child(section_label("Segmented button", theme))
        .child(
            SegmentedButton::new(theme)
                .segment("", "Day", true, |_, _, _| {})
                .segment("", "Week", false, |_, _, _| {})
                .segment("", "Month", false, |_, _, _| {}),
        )
}
