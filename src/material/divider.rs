// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 divider: a line between two groups.
//!
//! It says nothing: it takes no id and no label, and a screen reader does not see it.
//!
//! ```rust,ignore
//! Divider::new().inset_start(16.0);
//! ```
//!
//! <https://m3.material.io/components/divider/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`DividerTokens`].
//!
//! [`DividerTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/DividerTokens.kt

use gpui::{App, Window, div, prelude::*, px};

use crate::theme::Theme;

/// Thickness of the line.
const THICKNESS: f32 = 1.0;

/// A thin line, across by default.
#[derive(IntoElement, Default)]
pub struct Divider {
    vertical: bool,
    start: f32,
    end: f32,
}

impl Divider {
    /// A line over the whole width.
    pub fn new() -> Self {
        Self::default()
    }

    /// A line over the whole height of its row.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Room before the line, in dp: on the left, or above a vertical one.
    pub fn inset_start(mut self, inset: f32) -> Self {
        self.start = inset;
        self
    }

    /// Room after the line, in dp: on the right, or below a vertical one.
    pub fn inset_end(mut self, inset: f32) -> Self {
        self.end = inset;
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = div()
            .flex_none()
            .bg(Theme::colors(window, cx).outline_variant);
        let line = if self.vertical {
            line.w(px(THICKNESS))
                .self_stretch()
                .mt(px(self.start))
                .mb(px(self.end))
        } else {
            line.h(px(THICKNESS))
                .self_stretch()
                .ml(px(self.start))
                .mr(px(self.end))
        };
        line.debug_selector(|| "divider".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{open, tree};
    use gpui::{Context, Render, TestAppContext};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(240.0))
                .flex()
                .flex_col()
                .child(Divider::new().inset_start(16.0))
        }
    }

    #[gpui::test]
    fn it_is_a_thin_inset_line_that_says_nothing(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);

        let line = cx.debug_bounds("divider").unwrap();

        assert_eq!(line.size.height, px(1.0));
        assert_eq!(line.size.width, px(224.0));
        assert!(tree(cx).iter().all(|node| node["label"].is_null()));
    }
}
