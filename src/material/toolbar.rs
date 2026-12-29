// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The Material 3 toolbar: actions on what is on screen, floating or docked.
//!
//! ```rust,ignore
//! Toolbar::new("edit", "Edit")
//!     .child(Button::icon("add", Icon::new(icon::ADD, "Add")))
//!     .child(Button::icon("close", Icon::new(icon::CLOSE, "Close")));
//! ```
//!
//! For the actions of a screen under it, with a FAB at the end, there is
//! [`BottomAppBar`](super::bottom_app_bar::BottomAppBar).
//!
//! <https://m3.material.io/components/toolbars/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`FloatingToolbarTokens`] and [`DockedToolbarTokens`].
//!
//! [`FloatingToolbarTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/FloatingToolbarTokens.kt
//! [`DockedToolbarTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/DockedToolbarTokens.kt

use gpui::accesskit::{Orientation, Role};
use gpui::{AnyElement, App, ElementId, SharedString, Window, div, prelude::*, px};

use crate::theme::Theme;

/// Height of a horizontal toolbar, width of a vertical one.
const SIZE: f32 = 64.0;
/// Room at the ends of a floating one, and between its actions.
const PADDING: f32 = 8.0;
const BETWEEN: f32 = 4.0;
/// Room at the ends of a docked one.
const DOCKED_PADDING: f32 = 16.0;

/// Where a toolbar is and which way it runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToolbarVariant {
    /// A pill over the page, in a row.
    #[default]
    Floating,
    /// A pill over the page, in a column.
    Vertical,
    /// Across the whole width, against an edge.
    Docked,
}

/// A few actions, normally icon buttons.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    label: SharedString,
    variant: ToolbarVariant,
    children: Vec<AnyElement>,
}

impl Toolbar {
    /// `label` names it to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ToolbarVariant::Floating,
            children: Vec::new(),
        }
    }

    /// Floating by default.
    pub fn variant(mut self, variant: ToolbarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Add an action. A row that does not fit goes on to the next line.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let selector = self.id.clone();
        let bar = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Toolbar)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .items_center()
            .max_w_full()
            .bg(colors.surface_container)
            .text_color(colors.on_surface);
        let bar = match self.variant {
            ToolbarVariant::Floating => bar
                .aria_orientation(Orientation::Horizontal)
                .flex_wrap()
                .justify_center()
                .min_h(px(SIZE))
                .px(px(PADDING))
                .gap_x(px(BETWEEN))
                .rounded(px(SIZE / 2.0))
                .shadow_md(),
            ToolbarVariant::Vertical => bar
                .aria_orientation(Orientation::Vertical)
                .flex_col()
                .min_w(px(SIZE))
                .py(px(PADDING))
                .gap_y(px(BETWEEN))
                .rounded(px(SIZE / 2.0))
                .shadow_md(),
            ToolbarVariant::Docked => bar
                .aria_orientation(Orientation::Horizontal)
                .flex_wrap()
                .justify_between()
                .w_full()
                .min_h(px(SIZE))
                .px(px(DOCKED_PADDING)),
        };
        bar.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::icon::{ADD, CLOSE, Icon};
    use crate::material::button::Button;
    use crate::material::conformance::node;
    use crate::test_support::{open, tree};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let bar = |id: &'static str, label: &'static str, variant| {
                Toolbar::new(id, label)
                    .variant(variant)
                    .child(Button::icon(
                        ElementId::Name(format!("{id}-add").into()),
                        Icon::new(ADD, "Add"),
                    ))
                    .child(Button::icon(
                        ElementId::Name(format!("{id}-close").into()),
                        Icon::new(CLOSE, "Close"),
                    ))
            };
            div()
                .w(px(320.0))
                .flex()
                .flex_col()
                .items_start()
                .child(bar("row", "Row", ToolbarVariant::Floating))
                .child(bar("column", "Column", ToolbarVariant::Vertical))
                .child(bar("docked", "Docked", ToolbarVariant::Docked))
        }
    }

    #[gpui::test]
    fn each_kind_runs_its_own_way_and_is_named(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);
        let mut at = |id: &'static str| cx.debug_bounds(id).unwrap();

        assert_eq!(at("row").size.height, px(64.0));
        assert!(at("row-close").left() > at("row-add").left());
        assert_eq!(at("column").size.width, px(64.0));
        assert!(at("column-close").top() > at("column-add").top());
        assert_eq!(at("docked").size.width, px(320.0));
        assert!(at("docked-close").right() > px(280.0));

        let nodes = tree(cx);
        for label in ["Row", "Column", "Docked"] {
            assert_eq!(node(&nodes, label)["role"], "Toolbar", "{label}");
        }
    }
}
