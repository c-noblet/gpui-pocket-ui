// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The Material 3 segmented button: one choice, or several, in a row.
//!
//! ```rust,ignore
//! SegmentedButton::new("period", "Period")
//!     .segment("Day")
//!     .segment("Week")
//!     .selected([self.period])
//!     .on_select(cx.listener(|this, index, _, cx| this.set_period(*index, cx)));
//! ```
//!
//! <https://m3.material.io/components/segmented-buttons/specs>
//! Numbers from `OutlinedSegmentedButtonTokens` of androidx.compose.material3 (Apache-2.0):
//! <https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/OutlinedSegmentedButtonTokens.kt>

use std::rc::Rc;

use gpui::accesskit::{Role, Toggled};
use gpui::{
    App, Div, ElementId, SharedString, Window, div, prelude::*, px, rems, transparent_black,
};

use super::pan::hold;
use super::words::widest_word;
use crate::icon::{CHECK, glyph};
use crate::pressable::{CONTAINER, OnClick, TARGET, pressable, state_layer};
use crate::theme::{ButtonText, Colors, Theme};

/// Width of the focus ring of a pressable, which neighbours share.
const RING: f32 = 2.0;
/// Width of the line around a segment.
const BORDER: f32 = 1.0;
const PADDING: f32 = 12.0;
const GAP: f32 = 8.0;
const DISABLED_OUTLINE: f32 = 0.12;
const DISABLED_CONTENT: f32 = 0.38;

/// Runs with the index of the segment that was chosen. `cx.listener` makes one.
type OnSelect = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Two to five choices joined in a row.
#[derive(IntoElement)]
pub struct SegmentedButton {
    id: SharedString,
    label: SharedString,
    segments: Vec<SharedString>,
    selected: Vec<usize>,
    multiple: bool,
    disabled: bool,
    on_select: Option<OnSelect>,
}

impl SegmentedButton {
    /// `label` names the group for screen readers. The segment at index `i` has
    /// the id `{id}-{i}`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            segments: Vec::new(),
            selected: Vec::new(),
            multiple: false,
            disabled: false,
            on_select: None,
        }
    }

    /// Add a choice.
    pub fn segment(mut self, label: impl Into<SharedString>) -> Self {
        self.segments.push(label.into());
        self
    }

    /// The indices that are on.
    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = selected.into_iter().collect();
        self
    }

    /// Several may be on at once; they read as check boxes.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs on release with the index. The app changes what is selected.
    pub fn on_select(
        mut self,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }

    #[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
    fn one(
        &self,
        index: usize,
        label: SharedString,
        window: &Window,
        colors: &Colors,
        radius: f32,
        text: ButtonText,
    ) -> impl IntoElement {
        let on = self.selected.contains(&index);
        let tick = if on { text.icon + GAP } else { 0.0 };
        let least = widest_word(&label, text.size(), text.weight, window)
            + px(tick + 2.0 * (PADDING + RING + BORDER));
        let ends = (index == 0, index.saturating_add(1) == self.segments.len());
        let drawn = drawn(label.clone(), on, self.disabled, ends, radius, text, colors);

        let on_click: Option<OnClick> = self
            .on_select
            .clone()
            .map(|f| Rc::new(move |_: &_, w: &mut Window, cx: &mut App| f(&index, w, cx)) as _);
        let role = if self.multiple {
            Role::CheckBox
        } else {
            Role::RadioButton
        };
        pressable(
            ElementId::Name(format!("{}-{index}", self.id).into()),
            role,
            label,
            self.disabled,
            colors.primary,
            on_click,
        )
        .flex_1()
        .items_stretch()
        .min_w(least.max(px(TARGET)))
        .px_0()
        .mx(px(-RING))
        .rounded_none()
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .child(drawn)
    }
}

/// What one segment shows; `(first, last)` rounds the ends of the row by `radius`.
fn drawn(
    label: SharedString,
    on: bool,
    disabled: bool,
    (first, last): (bool, bool),
    radius: f32,
    text: ButtonText,
    colors: &Colors,
) -> Div {
    let (content, outline) = if disabled {
        (
            colors.on_surface.opacity(DISABLED_CONTENT),
            colors.on_surface.opacity(DISABLED_OUTLINE),
        )
    } else if on {
        (colors.on_secondary_container, colors.outline)
    } else {
        (colors.on_surface, colors.outline)
    };
    let layer = state_layer(content)
        .rounded_none()
        .when(first, |layer| layer.rounded_l(px(radius)))
        .when(last, |layer| layer.rounded_r(px(radius)));
    div()
        .relative()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(GAP))
        .min_w_0()
        .min_h(px(CONTAINER))
        .px(px(PADDING))
        .py(px(text.padding_y(CONTAINER, 2.0 * BORDER)))
        .border_1()
        .border_color(outline)
        // Neighbours share one line.
        .when(!first, |element| element.border_l_0())
        .when(first, |element| element.rounded_l(px(radius)))
        .when(last, |element| element.rounded_r(px(radius)))
        .bg(if on && !disabled {
            colors.secondary_container
        } else {
            transparent_black()
        })
        .when(!disabled, |element| element.child(layer))
        .when(on, |element| {
            element.child(glyph(CHECK.into(), content, Some(text.icon)))
        })
        .child(
            div()
                .min_w_0()
                .text_color(content)
                .text_size(rems(text.size()))
                .line_height(rems(text.line()))
                .font_weight(text.weight)
                .child(label),
        )
}

impl RenderOnce for SegmentedButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let radius = Theme::shapes(cx).button.min(CONTAINER / 2.0);
        let text = Theme::text(cx).button;
        let segments: Vec<_> = self
            .segments
            .iter()
            .enumerate()
            .map(|(i, label)| self.one(i, label.clone(), window, &colors, radius, text))
            .collect();
        let row = div()
            .id(ElementId::Name(self.id.clone()))
            .role(if self.multiple {
                Role::Group
            } else {
                Role::RadioGroup
            })
            .aria_label(self.label)
            .flex()
            .w_full()
            .px(px(RING))
            // Only once a large text no longer fits.
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .children(segments);
        hold(div().w_full().child(row))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use gpui::FontWeight;

    const LABEL_SIZE: f32 = 0.875;
    use crate::material::conformance::node;
    use crate::test_support::{open, press, swipe, touch_tap, tree};

    struct Page {
        chosen: usize,
        narrow: bool,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(if self.narrow { 240.0 } else { 400.0 })).child(
                SegmentedButton::new("period", "Period")
                    .segment("Day")
                    .segment("Semaine entière")
                    .selected([self.chosen])
                    .on_select(cx.listener(|this, index, _, cx| {
                        this.chosen = *index;
                        cx.notify();
                    })),
            )
        }
    }

    #[gpui::test]
    fn chooses_by_touch_and_keyboard(cx: &mut TestAppContext) {
        let (page, cx) = open(cx, |_, _| Page {
            chosen: 0,
            narrow: false,
        });
        for id in ["period-0", "period-1"] {
            let size = cx.debug_bounds(id).unwrap().size;
            assert!(size.width >= px(48.0) && size.height >= px(48.0), "{id}");
        }
        touch_tap(cx, "period-1");
        page.read_with(cx, |page, _| assert_eq!(page.chosen, 1));
        let first = cx.debug_bounds("period-0").unwrap().center();
        swipe(cx, first, px(100.0));
        page.read_with(cx, |page, _| assert_eq!(page.chosen, 1));
        press(cx, "tab");
        press(cx, "enter");
        page.read_with(cx, |page, _| assert_eq!(page.chosen, 0));

        let nodes = tree(cx);
        assert_eq!(node(&nodes, "Period")["role"], "RadioGroup");
        assert_eq!(node(&nodes, "Day")["role"], "RadioButton");
        assert_eq!(node(&nodes, "Day")["toggled"], "True");
        assert_eq!(node(&nodes, "Semaine entière")["toggled"], "False");
    }

    #[gpui::test]
    fn a_large_text_grows_the_row_and_cuts_no_word(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page {
            chosen: 0,
            narrow: true,
        });
        let small = cx.debug_bounds("period-1").unwrap();
        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let large = cx.debug_bounds("period-1").unwrap();
        // It scrolls sideways past the 240 dp.
        let word =
            cx.update(|window, _| widest_word("Semaine", LABEL_SIZE, FontWeight::MEDIUM, window));
        assert!(large.size.width > word, "{large:?}");
        assert!(large.size.height > small.size.height);
    }
}
