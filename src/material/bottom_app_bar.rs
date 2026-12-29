// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 bottom app bar: the actions of a screen, under it.
//!
//! ```rust,ignore
//! BottomAppBar::new("note-actions", "Note actions")
//!     .action(Button::icon("search", Icon::new(SEARCH, "Search")).on_click(search))
//!     .end(Button::icon("add", Icon::new(PLUS, "New note")).variant(Variant::Tonal));
//! ```
//!
//! <https://m3.material.io/components/bottom-app-bar/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`BottomAppBarTokens`] and [`AppBar.kt`].
//!
//! [`BottomAppBarTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/BottomAppBarTokens.kt
//! [`AppBar.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/AppBar.kt

use gpui::accesskit::Role;
use gpui::{AnyElement, App, ElementId, SharedString, Window, div, prelude::*, px};

use super::button::Button;
use crate::theme::Theme;

/// Height of the bar.
const HEIGHT: f32 = 80.0;
/// Room beside the actions, and above and below them.
const PADDING: f32 = 4.0;
/// Room before what stands at the end.
const END: f32 = 12.0;

/// Icon buttons at the start, and one element at the end.
#[derive(IntoElement)]
pub struct BottomAppBar {
    id: ElementId,
    label: SharedString,
    actions: Vec<Button>,
    end: Option<AnyElement>,
}

impl BottomAppBar {
    /// `label` names the bar to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            actions: Vec::new(),
            end: None,
        }
    }

    /// Add an action, normally a [`Button::icon`].
    pub fn action(mut self, action: Button) -> Self {
        self.actions.push(action);
        self
    }

    /// What stands at the end, such as a floating action button.
    pub fn end(mut self, element: impl IntoElement) -> Self {
        self.end = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for BottomAppBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let selector = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Toolbar)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .min_h(px(HEIGHT))
            .p(px(PADDING))
            .bg(colors.surface_container)
            .text_color(colors.on_surface)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_wrap()
                    .min_w_0()
                    .children(self.actions),
            )
            .children(
                self.end
                    .map(|end| div().flex().flex_none().pl(px(END)).pr(px(END)).child(end)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon::{CLOSE, Icon, SEARCH};
    use crate::material::conformance;
    use crate::test_support::{Count, open, tap, tree};
    use gpui::{Context, Render, TestAppContext};

    struct Page(Count);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.0.clone();
            div().w(px(320.0)).child(
                BottomAppBar::new("bar", "Note actions")
                    .action(
                        Button::icon("search", Icon::new(SEARCH, "Search"))
                            .on_click(move |_, _, _| clicks.add()),
                    )
                    .end(Button::icon("close", Icon::new(CLOSE, "Close"))),
            )
        }
    }

    #[gpui::test]
    fn it_is_a_named_toolbar_of_buttons(cx: &mut TestAppContext) {
        let clicks = Count::default();
        let (_, cx) = open(cx, |_, _| Page(clicks.clone()));

        let bar = cx.debug_bounds("bar").unwrap();
        assert_eq!(bar.size.height, px(80.0));
        // The end element is at the end, after the actions.
        let end = cx.debug_bounds("close").unwrap();
        assert!(end.left() > cx.debug_bounds("search").unwrap().right());
        assert!(end.right() <= bar.right());
        tap(cx, "search");
        assert_eq!(clicks.get(), 1);
        let nodes = tree(cx);
        assert_eq!(conformance::node(&nodes, "Note actions")["role"], "Toolbar");
        assert_eq!(conformance::node(&nodes, "Search")["role"], "Button");
    }
}
