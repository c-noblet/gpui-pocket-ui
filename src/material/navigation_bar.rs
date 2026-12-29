// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 navigation bar: three to five places of the app, at the bottom.
//!
//! ```rust,ignore
//! NavigationBar::new("places", "Places")
//!     .destination(Destination::new("inbox", "Inbox", INBOX).selected(true).on_click(inbox))
//!     .destination(Destination::new("sent", "Sent", SENT).on_click(sent));
//! ```
//!
//! <https://m3.material.io/components/navigation-bar/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`NavigationBarTokens`], [`NavigationBarVerticalItemTokens`] and [`NavigationBar.kt`].
//!
//! [`NavigationBarTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationBarTokens.kt
//! [`NavigationBarVerticalItemTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationBarVerticalItemTokens.kt
//! [`NavigationBar.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/NavigationBar.kt

use gpui::accesskit::Role;
use gpui::{App, ElementId, SharedString, Window, div, prelude::*, px};

use super::destination::Destination;
use crate::theme::Theme;

/// Height of the bar.
const HEIGHT: f32 = 80.0;
/// Room between two destinations.
const GAP: f32 = 8.0;

/// The places of the app. The app owns which one is selected.
#[derive(IntoElement)]
pub struct NavigationBar {
    id: ElementId,
    label: SharedString,
    destinations: Vec<Destination>,
}

impl NavigationBar {
    /// `label` names the bar to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            destinations: Vec::new(),
        }
    }

    /// Add a destination.
    pub fn destination(mut self, destination: Destination) -> Self {
        self.destinations.push(destination);
        self
    }
}

impl RenderOnce for NavigationBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let selector = self.id.clone();
        let destinations = self
            .destinations
            .into_iter()
            .map(|destination| destination.draw(HEIGHT, &colors).flex_1());

        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Navigation)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .w_full()
            .gap(px(GAP))
            .bg(colors.surface_container)
            .children(destinations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon::{CHECK, SEARCH};
    use crate::material::conformance;
    use crate::test_support::{open, tree};
    use gpui::{Context, Render, TestAppContext};

    fn bar_of(id: &'static str) -> &'static str {
        match id {
            "one" => "bar-one",
            "off" => "bar-off",
            "two" => "bar-two",
            _ => "bar-long",
        }
    }

    #[gpui::test]
    fn a_destination_follows_the_control_rules(cx: &mut TestAppContext) {
        conformance::check(
            cx,
            "Tab",
            |id| id,
            |id, label, disabled, clicks| {
                NavigationBar::new(bar_of(id), "Places")
                    .destination(
                        Destination::new(id, label, CHECK)
                            .disabled(disabled)
                            .on_click(move |_, _, _| clicks.add()),
                    )
                    .into_any_element()
            },
        );
    }

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(360.0)).child(
                NavigationBar::new("bar", "Places")
                    .destination(
                        Destination::new("inbox", "Inbox", CHECK)
                            .selected(true)
                            .badge("3"),
                    )
                    .destination(Destination::new("find", "Find", SEARCH)),
            )
        }
    }

    #[gpui::test]
    fn destinations_share_the_width_and_say_where_the_app_is(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);

        assert_eq!(cx.debug_bounds("bar").unwrap().size.height, px(80.0));
        let inbox = cx.debug_bounds("inbox").unwrap().size.width;
        assert_eq!(inbox, cx.debug_bounds("find").unwrap().size.width);
        let nodes = tree(cx);
        assert_eq!(conformance::node(&nodes, "Places")["role"], "Navigation");
        assert_eq!(conformance::node(&nodes, "Inbox, 3")["selected"], true);
        assert_eq!(conformance::node(&nodes, "Find")["selected"], false);
    }
}
