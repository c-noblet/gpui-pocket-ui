// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The frame of a screen: a top bar, the body, a bottom bar, and what floats over the body.
//!
//! ```rust,ignore
//! Scaffold::new("inbox", "Inbox")
//!     .top_bar(TopAppBar::new("bar", "Inbox"))
//!     .body(mails)
//!     .floating(Button::icon("write", Icon::new(PEN, "Write")))
//!     .bottom_bar(places);
//! // Under an OverlayHost, at the root of the window:
//! OverlayHost::new(scaffold).overlay(dialog);
//! ```
//!
//! It keeps clear of the system bars, the cutouts and the keyboard by itself; on iOS
//! `gpui-pocket` gives `gpui` no insets, so there the app has to.
//!
//! <https://m3.material.io/foundations/layout/understanding-layout/overview>
//!
//! The numbers come from [`Scaffold.kt`] of androidx.compose.material3 (Apache-2.0).
//!
//! [`Scaffold.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Scaffold.kt

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, ElementId, Hsla, SharedString, Window, WindowInsets, div, prelude::*, px,
};

use crate::theme::{Colors, Theme};

/// Room around what floats, and between two such things.
const FLOAT: f32 = 16.0;

/// A whole screen. The app owns what is in it.
#[derive(IntoElement)]
pub struct Scaffold {
    id: ElementId,
    label: SharedString,
    top_bar: Option<AnyElement>,
    body: Option<AnyElement>,
    bottom_bar: Option<AnyElement>,
    floating: Option<AnyElement>,
    snackbar: Option<AnyElement>,
    scrolls: bool,
    embedded: bool,
    fill: Option<fn(&Colors) -> Hsla>,
    #[cfg(test)]
    insets: Option<WindowInsets>,
}

impl Scaffold {
    /// `label` names the body to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            top_bar: None,
            body: None,
            bottom_bar: None,
            floating: None,
            snackbar: None,
            scrolls: true,
            embedded: false,
            fill: None,
            #[cfg(test)]
            insets: None,
        }
    }

    /// The role behind the screen, `surface` without it. The bars have their own
    /// `fill`.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// The bar over the body.
    pub fn top_bar(mut self, element: impl IntoElement) -> Self {
        self.top_bar = Some(element.into_any_element());
        self
    }

    /// The content of the screen.
    pub fn body(mut self, element: impl IntoElement) -> Self {
        self.body = Some(element.into_any_element());
        self
    }

    /// The bar under the body.
    pub fn bottom_bar(mut self, element: impl IntoElement) -> Self {
        self.bottom_bar = Some(element.into_any_element());
        self
    }

    /// What floats at the bottom right of the body, such as a floating action button.
    pub fn floating(mut self, element: impl IntoElement) -> Self {
        self.floating = Some(element.into_any_element());
        self
    }

    /// What floats over the bottom of the body, above [`Scaffold::floating`].
    pub fn snackbar(mut self, element: impl IntoElement) -> Self {
        self.snackbar = Some(element.into_any_element());
        self
    }

    /// Whether the body scrolls; it does by default. Turn it off for a body that scrolls
    /// by itself, such as a list.
    pub fn scrolls(mut self, scrolls: bool) -> Self {
        self.scrolls = scrolls;
        self
    }

    /// For a scaffold that is not the whole window: it leaves the insets to its parent.
    pub fn embedded(mut self) -> Self {
        self.embedded = true;
        self
    }

    #[cfg(test)]
    fn insets(mut self, insets: WindowInsets) -> Self {
        self.insets = Some(insets);
        self
    }
}

impl RenderOnce for Scaffold {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let insets = window.insets();
        #[cfg(test)]
        let insets = self.insets.unwrap_or(insets);
        let insets = if self.embedded {
            WindowInsets::default()
        } else {
            insets
        };
        let clear = insets.safe_area;
        let body = div()
            .id((self.id.clone(), "body"))
            .debug_selector(|| "scaffold-body".into())
            .role(Role::Main)
            .aria_label(self.label)
            .size_full()
            .flex()
            .flex_col()
            .when(self.scrolls, |body| body.overflow_y_scroll())
            .children(self.body);
        let floating = div()
            .absolute()
            .left(px(FLOAT))
            .right(px(FLOAT))
            .bottom(px(FLOAT))
            .flex()
            .flex_col()
            .gap(px(FLOAT))
            .children(self.snackbar)
            .children(
                self.floating
                    .map(|floating| div().flex().justify_end().child(floating)),
            );
        let selector = self.id.clone();

        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .flex()
            .flex_col()
            .size_full()
            .bg(self.fill.map_or(colors.surface, |fill| fill(&colors)))
            .text_color(colors.on_surface)
            .pt(clear.top)
            .pl(clear.left)
            .pr(clear.right)
            .pb(clear.bottom.max(insets.ime.bottom))
            .children(self.top_bar)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(body)
                    .child(floating),
            )
            .children(self.bottom_bar)
    }
}

#[cfg(test)]
mod tests;
