// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 navigation rail: the places of the app, down the side of a wide screen.
//!
//! ```rust,ignore
//! NavigationRail::new("places", "Places")
//!     .header(Button::icon("menu", Icon::new(MENU, "Menu")))
//!     .destination(Destination::new("inbox", "Inbox", INBOX).selected(true));
//! // In a row beside the page:
//! div().flex().size_full().child(rail).child(page);
//! ```
//!
//! It takes the height of its parent and scrolls when the destinations do not fit.
//!
//! <https://m3.material.io/components/navigation-rail/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`NavigationRailCollapsedTokens`], [`NavigationRailVerticalItemTokens`] and
//! [`NavigationRail.kt`].
//!
//! [`NavigationRailCollapsedTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationRailCollapsedTokens.kt
//! [`NavigationRailVerticalItemTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationRailVerticalItemTokens.kt
//! [`NavigationRail.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/NavigationRail.kt

use gpui::accesskit::Role;
use gpui::{AnyElement, App, ElementId, Hsla, SharedString, Window, div, prelude::*, px};

use super::destination::Destination;
use crate::theme::{Colors, Theme};

/// Width of the rail, and the most it grows to for long labels.
const WIDTH: f32 = 80.0;
const MAX_WIDTH: f32 = 128.0;
/// The least height of a destination.
const ITEM: f32 = 56.0;
/// Room between two destinations, and above and below them.
const GAP: f32 = 4.0;
/// Room under the header.
const HEADER_GAP: f32 = 8.0;

/// The places of the app. The app owns which one is selected.
#[derive(IntoElement)]
pub struct NavigationRail {
    id: ElementId,
    label: SharedString,
    header: Option<AnyElement>,
    destinations: Vec<Destination>,
    fill: Option<fn(&Colors) -> Hsla>,
}

impl NavigationRail {
    /// `label` names the rail to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            header: None,
            destinations: Vec::new(),
            fill: None,
        }
    }

    /// What stands over the destinations, such as a menu button or a floating action
    /// button.
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header = Some(element.into_any_element());
        self
    }

    /// The role behind the destinations, `surface` without it.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Add a destination.
    pub fn destination(mut self, destination: Destination) -> Self {
        self.destinations.push(destination);
        self
    }
}

impl RenderOnce for NavigationRail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let selector = self.id.clone();
        let destinations = self
            .destinations
            .into_iter()
            .map(|destination| destination.draw(ITEM, &colors).flex_none().w_full());

        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Navigation)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .h_full()
            .min_h_0()
            .min_w(px(WIDTH))
            .max_w(px(MAX_WIDTH))
            .gap(px(GAP))
            .py(px(GAP))
            .overflow_y_scroll()
            .bg(self.fill.map_or(colors.surface, |fill| fill(&colors)))
            .children(
                self.header
                    .map(|header| div().flex_none().pb(px(HEADER_GAP)).child(header)),
            )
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

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().w(px(360.0)).h(px(400.0)).child(
                NavigationRail::new("rail", "Places")
                    .destination(Destination::new("inbox", "Inbox", CHECK).selected(true))
                    .destination(Destination::new("find", "Find", SEARCH)),
            )
        }
    }

    #[gpui::test]
    fn destinations_stack_down_the_side(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);

        let rail = cx.debug_bounds("rail").unwrap();
        assert_eq!(rail.size.width, px(80.0));
        assert_eq!(rail.size.height, px(400.0));
        let inbox = cx.debug_bounds("inbox").unwrap();
        assert!(inbox.size.height >= px(48.0));
        assert!(cx.debug_bounds("find").unwrap().top() >= inbox.bottom());
        let nodes = tree(cx);
        assert_eq!(conformance::node(&nodes, "Places")["role"], "Navigation");
        assert_eq!(conformance::node(&nodes, "Inbox")["role"], "Tab");
        assert_eq!(conformance::node(&nodes, "Inbox")["selected"], true);
    }
}
