// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 search view: a search over the whole window, with suggestions and
//! results under the field.
//!
//! The field is the app's [`TextField`], which reports what is typed. Open the state, then
//! focus the field:
//!
//! ```rust,ignore
//! self.search.open(window, cx);
//! self.field.update(cx, |field, cx| field.focus(window, cx));
//! // In render:
//! OverlayHost::new(page).overlay(
//!     SearchView::new(&self.search, "Search mail", "Back", &self.field, close)
//!         .child(SearchSuggestion::new("recent", "Invoices").on_click(invoices)),
//! )
//! ```
//!
//! <https://m3.material.io/components/search/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`SearchViewTokens`], and [`ListTokens`] for the suggestions.
//!
//! [`SearchViewTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SearchViewTokens.kt
//! [`ListTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ListTokens.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, ClickEvent, DismissEvent, ElementId, Entity, SharedString, Window, div,
    prelude::*, px,
};

use super::row::{Look, Row};
use crate::icon::{self, Icon};
use crate::material::button::Button;
use crate::material::text_field::TextField;
use crate::overlay::{OnDismiss, Overlay, OverlayState, Placement};
use crate::theme::Theme;

/// The smallest height of the header.
const HEADER: f32 = 72.0;
/// Room at the ends of the header.
const HEADER_PADDING: f32 = 4.0;
/// The smallest height of a suggestion.
const SUGGESTION: f32 = 56.0;
/// Padding beside a suggestion, and between its icon and its label.
const SPACE: f32 = 16.0;
/// Label size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (1.0, 1.5);

/// Something to search for, or something found.
#[derive(IntoElement)]
pub struct SearchSuggestion {
    id: ElementId,
    row: Row,
}

impl SearchSuggestion {
    /// A row that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            row: Row::new(label),
        }
    }

    /// An SVG drawn before the label.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.row.icon = Some(path.into());
        self
    }

    /// Runs on release, by touch, enter, space or a screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.row.on_click = Some(Rc::new(on_click));
        self
    }
}

impl RenderOnce for SearchSuggestion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let look = Look {
            radius: 0.0,
            height: SUGGESTION,
            start: SPACE,
            end: SPACE,
            gap: SPACE,
            text: TEXT,
            label: colors.on_surface,
            icons: colors.on_surface_variant,
            trailing: colors.on_surface_variant,
            fill: None,
            ring: colors.primary,
        };
        self.row.draw(self.id, Role::Button, &look)
    }
}

/// A search over the whole window. Give it to an `OverlayHost`.
pub struct SearchView<'a> {
    state: &'a OverlayState,
    label: SharedString,
    content: Content,
}

#[derive(IntoElement)]
struct Content {
    back: SharedString,
    field: Entity<TextField>,
    on_dismiss: OnDismiss,
    children: Vec<AnyElement>,
}

impl<'a> SearchView<'a> {
    /// `label` names the view and `back` its arrow, to screen readers. `field` is where the
    /// search is typed. `on_dismiss` runs for the arrow, Back and escape, and closes `state`.
    pub fn new(
        state: &'a OverlayState,
        label: impl Into<SharedString>,
        back: impl Into<SharedString>,
        field: &Entity<TextField>,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            label: label.into(),
            content: Content {
                back: back.into(),
                field: field.clone(),
                on_dismiss: Rc::new(on_dismiss),
                children: Vec::new(),
            },
        }
    }

    /// Add a suggestion or a result under the field. They scroll.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content.children.push(child.into_any_element());
        self
    }
}

impl From<SearchView<'_>> for Overlay {
    fn from(view: SearchView<'_>) -> Self {
        let on_dismiss = view.content.on_dismiss.clone();
        Overlay::new(view.state, view.label, view.content, on_dismiss)
            .placement(Placement::Full)
            .scrim_dismisses(false)
            .backdrop(|colors| colors.surface_container_high)
    }
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let on_dismiss = self.on_dismiss;
        let back = Button::icon("search-back", Icon::new(icon::ARROW_BACK, self.back))
            .on_click(move |_, over, app| on_dismiss(&DismissEvent, over, app));

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .bg(colors.surface_container_high)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .min_h(px(HEADER))
                    .gap(px(HEADER_PADDING))
                    .px(px(HEADER_PADDING))
                    .child(back)
                    .child(div().flex_1().min_w_0().child(self.field)),
            )
            .child(div().flex_none().h(px(1.0)).bg(colors.outline))
            .child(
                div()
                    .id("search-results")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .text_color(colors.on_surface)
                    .children(self.children),
            )
    }
}

#[cfg(test)]
mod tests;
