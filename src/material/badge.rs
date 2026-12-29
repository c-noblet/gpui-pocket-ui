// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 badge: a dot, or a short text such as a count.
//!
//! ```rust,ignore
//! Badge::new("unread", "3");
//! Badge::new("state", "Draft").variant(BadgeVariant::Outlined);
//! Badge::dot("news", "New messages");
//! ```
//!
//! A badge is not pressed. One on a destination or a tab is given to it
//! ([`Destination::badge`](super::Destination::badge), [`Tab::badge`](super::Tab::badge)),
//! which speaks it with its own name.
//!
//! <https://m3.material.io/components/badges/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`BadgeTokens`] and [`Badge.kt`].
//!
//! [`BadgeTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/BadgeTokens.kt
//! [`Badge.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Badge.kt

use gpui::accesskit::Role;
use gpui::{
    App, Div, ElementId, FontWeight, Pixels, SharedString, Window, div, prelude::*, px, rems,
};

use super::words::widest_word;
use crate::theme::{Colors, Theme};

/// Diameter of a dot.
const DOT: f32 = 6.0;
/// Height and least width of a badge with text.
const SIZE: f32 = 16.0;
/// Padding beside the text.
const PADDING: f32 = 4.0;
/// Text size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.6875, 1.0);

/// How much a badge stands out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// Something that waits: the Material 3 badge.
    #[default]
    Alert,
    /// A category or a state.
    Tonal,
    /// The same, quieter.
    Outlined,
}

/// A small mark of a state or a count.
#[derive(IntoElement)]
pub struct Badge {
    id: ElementId,
    label: SharedString,
    dot: bool,
    variant: BadgeVariant,
}

impl Badge {
    /// A badge that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            dot: false,
            variant: BadgeVariant::Alert,
        }
    }

    /// A dot. `label` is what a screen reader says for it.
    pub fn dot(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        let mut badge = Self::new(id, label);
        badge.dot = true;
        badge
    }

    /// How much it stands out.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// The shape of a badge with `text`, without a node of its own: for a control that
/// speaks the text in its name.
pub(crate) fn mark(text: SharedString, variant: BadgeVariant, colors: &Colors) -> Div {
    let badge = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .min_w(px(SIZE))
        .min_h(px(SIZE))
        .px(px(PADDING))
        .rounded_full()
        .text_size(rems(TEXT.0))
        .line_height(rems(TEXT.1))
        .whitespace_nowrap()
        .child(text);
    paint(badge, variant, colors)
}

/// The width of [`mark`] with `text`.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
pub(super) fn width(text: &str, window: &Window) -> Pixels {
    let text = widest_word(text, TEXT.0, FontWeight::NORMAL, window);
    (text + px(2.0 * PADDING)).max(px(SIZE))
}

fn paint(badge: Div, variant: BadgeVariant, colors: &Colors) -> Div {
    match variant {
        BadgeVariant::Alert => badge.bg(colors.error).text_color(colors.on_error),
        BadgeVariant::Tonal => badge
            .bg(colors.secondary_container)
            .text_color(colors.on_secondary_container),
        BadgeVariant::Outlined => badge
            .border_1()
            .border_color(colors.outline)
            .text_color(colors.on_surface_variant),
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let drawn = if self.dot {
            paint(
                div().flex_none().size(px(DOT)).rounded_full(),
                self.variant,
                &colors,
            )
        } else {
            mark(self.label.clone(), self.variant, &colors)
        };
        let selector = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Label)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .child(drawn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::conformance::node;
    use crate::test_support::{open, tree};
    use gpui::{Context, Render, TestAppContext};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .items_start()
                .child(Badge::new("count", "99+"))
                .child(Badge::new("state", "Draft").variant(BadgeVariant::Outlined))
                .child(Badge::dot("news", "New messages"))
        }
    }

    #[gpui::test]
    fn each_is_spoken_and_grows_with_the_text(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);
        let small = cx.debug_bounds("count").unwrap();
        assert!(small.size.width >= px(SIZE) && small.size.height >= px(SIZE));
        assert_eq!(cx.debug_bounds("news").unwrap().size.width, px(DOT));

        let nodes = tree(cx);
        for label in ["99+", "Draft", "New messages"] {
            assert_eq!(node(&nodes, label)["role"], "Label", "{label}");
        }

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let large = cx.debug_bounds("count").unwrap();
        assert!(large.size.height > small.size.height, "{small:?} {large:?}");
        assert!(large.size.width > small.size.width, "{small:?} {large:?}");
    }
}
