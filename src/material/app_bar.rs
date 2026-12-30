// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 top app bar: where the app is, and the actions of the screen.
//!
//! ```rust,ignore
//! TopAppBar::new("bar", "Inbox")
//!     .leading(Button::icon("menu", Icon::new(MENU, "Open the menu")).on_click(open))
//!     .action(Button::icon("search", Icon::new(SEARCH, "Search")).on_click(search));
//! ```
//!
//! It does not collapse while the page scrolls. The app says when something scrolled under
//! it with [`TopAppBar::scrolled`].
//!
//! <https://m3.material.io/components/top-app-bar/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`AppBarTokens`], the token files of the small, medium and large bars beside it, and
//! [`AppBar.kt`].
//!
//! [`AppBarTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/AppBarTokens.kt
//! [`AppBar.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/AppBar.kt

use gpui::accesskit::Role;
use gpui::{App, Div, ElementId, Hsla, SharedString, Stateful, Window, div, prelude::*, px, rems};

use super::button::Button;
use crate::theme::{Colors, Theme};

/// Height of the row of buttons, which is the whole of a small bar.
const ROW: f32 = 64.0;
/// Room beside the row.
const SIDE: f32 = 4.0;
/// Where the title starts.
const TITLE_START: f32 = 16.0;

/// The kind of a top app bar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TopAppBarVariant {
    /// The title in the row, on the left.
    #[default]
    Small,
    /// The title in the row, centred between the buttons.
    CenterAligned,
    /// A larger title under the row.
    Medium,
    /// The largest title under the row.
    Large,
}

/// What a title under the row is drawn with. androidx keeps 24 and 28 dp under the
/// baseline; `bottom` is counted from the line, so it is that less the descent.
struct Headline {
    height: f32,
    /// Size and line, in rems so that they follow the text size.
    text: (f32, f32),
    bottom: f32,
}

impl TopAppBarVariant {
    fn headline(self) -> Option<Headline> {
        match self {
            TopAppBarVariant::Small | TopAppBarVariant::CenterAligned => None,
            TopAppBarVariant::Medium => Some(Headline {
                height: 112.0,
                text: (1.5, 2.0),
                bottom: 16.0,
            }),
            TopAppBarVariant::Large => Some(Headline {
                height: 152.0,
                text: (1.75, 2.25),
                bottom: 20.0,
            }),
        }
    }
}

/// Title size and line in the row.
const TITLE: (f32, f32) = (1.375, 1.75);

/// The bar at the top of a screen.
#[derive(IntoElement)]
pub struct TopAppBar {
    id: ElementId,
    title: SharedString,
    variant: TopAppBarVariant,
    leading: Option<Button>,
    actions: Vec<Button>,
    scrolled: bool,
    fill: Option<fn(&Colors) -> Hsla>,
}

impl TopAppBar {
    /// A small bar that shows `title`.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            variant: TopAppBarVariant::Small,
            leading: None,
            actions: Vec::new(),
            scrolled: false,
            fill: None,
        }
    }

    /// Its kind.
    pub fn variant(mut self, variant: TopAppBarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The button before the title, normally back or the menu.
    pub fn leading(mut self, button: Button) -> Self {
        self.leading = Some(button);
        self
    }

    /// Add a button at the end.
    pub fn action(mut self, button: Button) -> Self {
        self.actions.push(button);
        self
    }

    /// The role of the bar at rest, `surface` without it. A scrolled bar is
    /// `surface container` either way.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Whether the page has scrolled under the bar, which tints it.
    pub fn scrolled(mut self, scrolled: bool) -> Self {
        self.scrolled = scrolled;
        self
    }
}

fn heading(id: ElementId, title: SharedString, size: (f32, f32)) -> Stateful<Div> {
    let selector = format!("{id}-title");
    div()
        .id((id, "title"))
        .debug_selector(move || selector)
        .role(Role::Heading)
        .aria_label(title.clone())
        .min_w_0()
        .text_size(rems(size.0))
        .line_height(rems(size.1))
        .child(title)
}

impl RenderOnce for TopAppBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let fill = if self.scrolled {
            colors.surface_container
        } else {
            self.fill.map_or(colors.surface, |fill| fill(&colors))
        };
        let headline = self.variant.headline();
        let (in_row, under) = match headline {
            None => (Some(heading(self.id.clone(), self.title, TITLE)), None),
            Some(h) => {
                let title = heading(self.id.clone(), self.title, h.text);
                (None, Some((title, h)))
            }
        };
        let row = div()
            .flex()
            .items_center()
            .w_full()
            .min_h(px(ROW))
            .px(px(SIDE))
            .children(self.leading)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .px(px(SIDE))
                    .when(self.variant == TopAppBarVariant::CenterAligned, |middle| {
                        middle.justify_center().text_center()
                    })
                    .children(in_row),
            )
            .children(self.actions);
        let selector = self.id.clone();

        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .bg(fill)
            .text_color(colors.on_surface)
            .child(row)
            .children(under.map(|(title, h)| {
                div()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .min_h(px(h.height - ROW))
                    .px(px(TITLE_START))
                    .pb(px(h.bottom))
                    .child(title)
            }))
    }
}

#[cfg(test)]
mod tests;
