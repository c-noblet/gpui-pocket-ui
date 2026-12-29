//! Chips and segmented buttons.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::icon;
use gpui_pocket_ui::material::{Chip, ChipKind, SegmentedButton};

use super::Router;

use crate::common::{column, section_label};

/// What the chips of the page hold.
pub(crate) struct State {
    near: bool,
    ada: bool,
    period: usize,
    days: [bool; 3],
}

impl Default for State {
    fn default() -> Self {
        Self {
            near: true,
            ada: true,
            period: 0,
            days: [true, false, false],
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

fn elevated(state: &State, cx: &mut Context<Router>) -> Div {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(
            Chip::new("raised-assist", "Directions")
                .leading_icon(icon::SEARCH)
                .elevated(true),
        )
        .child(
            Chip::new("raised-filter", "Open now")
                .kind(ChipKind::Filter)
                .elevated(true)
                .selected(state.near)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.chips.near = !this.chips.near;
                    cx.notify();
                })),
        )
        .child(
            Chip::new("raised-suggestion", "Thanks")
                .kind(ChipKind::Suggestion)
                .elevated(true),
        )
        .child(
            Chip::new("raised-off", "Elevated off")
                .elevated(true)
                .disabled(true),
        )
}

fn period(state: &State, cx: &mut Context<Router>) -> SegmentedButton {
    SegmentedButton::new("period", "Period")
        .segment("Day")
        .segment("Week")
        .segment("Month")
        .selected([state.period])
        .on_select(cx.listener(|this, index, _, cx| {
            this.chips.period = *index;
            cx.notify();
        }))
}

fn days(state: &State, cx: &mut Context<Router>) -> SegmentedButton {
    SegmentedButton::new("days", "Days")
        .segment("Sat")
        .segment("Sun")
        .segment("Holidays")
        .multiple(true)
        .selected((0..3).filter(|i| state.days[*i]))
        .on_select(cx.listener(|this, index, _, cx| {
            if let Some(day) = this.chips.days.get_mut(*index) {
                *day = !*day;
                cx.notify();
            }
        }))
}

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    column()
        .child(section_label("Chips"))
        .child(chips(&router.chips, cx))
        .child(section_label("Elevated chips"))
        .child(elevated(&router.chips, cx))
        .child(section_label("Segmented button"))
        .child(period(&router.chips, cx))
        .child(days(&router.chips, cx))
        .child(
            SegmentedButton::new("off", "Unavailable")
                .segment("On off")
                .segment("Other off")
                .selected([0])
                .disabled(true),
        )
}
