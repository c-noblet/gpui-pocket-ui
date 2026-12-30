// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Suggestions under a text field while the user types.
//!
//! The field is the app's [`TextField`]. The app filters on
//! [`TextFieldEvent::Changed`](super::text_field::TextFieldEvent::Changed), passes what
//! matches, and writes the chosen one back with `set_text`:
//!
//! ```rust,ignore
//! Autocomplete::new("city", "3 cities", &self.field)
//!     .suggestion("Paris")
//!     .on_select(cx.listener(Self::choose));
//! ```
//!
//! The list is drawn in the flow of the page, under the field, not over it: an overlay takes
//! the focus, which would close the keyboard. Tab reaches the rows.
//!
//! <https://m3.material.io/components/menus/specs>
//!
//! The list takes the numbers of the menu, from [`MenuTokens`] of
//! androidx.compose.material3 (Apache-2.0).
//!
//! [`MenuTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/MenuTokens.kt

use std::rc::Rc;

use gpui::accesskit::{Live, Role};
use gpui::{App, ElementId, Entity, Hsla, SharedString, Window, div, prelude::*, px};

use super::row::{Look, Row};
use super::text_field::TextField;
use crate::pressable::border;
use crate::theme::{Colors, Theme};

/// Room above the first suggestion and below the last.
const PADDING_Y: f32 = 8.0;
/// The smallest height of a suggestion.
const ITEM: f32 = 48.0;
/// Padding beside a suggestion.
const ITEM_PADDING: f32 = 16.0;
/// Label size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (1.0, 1.5);
/// How many suggestions are shown unless the app says otherwise.
const LIMIT: usize = 5;

/// Runs with the index of the suggestion that was chosen.
type OnSelect = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A text field with the suggestions for what is typed in it.
#[derive(IntoElement)]
pub struct Autocomplete {
    id: SharedString,
    label: SharedString,
    field: Entity<TextField>,
    suggestions: Vec<SharedString>,
    limit: usize,
    on_select: Option<OnSelect>,
}

impl Autocomplete {
    /// `label` names the list to screen readers and is announced when it changes, so it
    /// should say how many there are. The row at index `i` has the id `{id}-{i}`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        field: &Entity<TextField>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            field: field.clone(),
            suggestions: Vec::new(),
            limit: LIMIT,
            on_select: None,
        }
    }

    /// Add a suggestion. With none, only the field is drawn.
    pub fn suggestion(mut self, text: impl Into<SharedString>) -> Self {
        self.suggestions.push(text.into());
        self
    }

    /// How many are shown at most; 5 by default. The list does not scroll on its own, so
    /// that a swipe over it scrolls the page.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// Runs on release with the index of the suggestion.
    pub fn on_select(
        mut self,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }

    fn list(
        &self,
        radius: f32,
        outline: Option<fn(&Colors) -> Hsla>,
        colors: &Colors,
    ) -> impl IntoElement {
        let look = Look {
            radius: 0.0,
            height: ITEM,
            start: ITEM_PADDING,
            end: ITEM_PADDING,
            gap: ITEM_PADDING,
            text: TEXT,
            label: colors.on_surface,
            icons: colors.on_surface_variant,
            trailing: colors.on_surface_variant,
            fill: None,
            ring: colors.primary,
        };
        let shown = self.suggestions.iter().take(self.limit).enumerate();
        let rows: Vec<_> = shown
            .map(|(index, text)| {
                let mut row = Row::new(text.clone());
                row.on_click = self.on_select.clone().map(|select| {
                    Rc::new(move |_: &_, w: &mut Window, cx: &mut App| select(&index, w, cx)) as _
                });
                let id = ElementId::Name(format!("{}-{index}", self.id).into());
                row.draw(id, Role::ListBoxOption, &look)
            })
            .collect();
        let selector = self.id.clone();
        div()
            .id(ElementId::Name(self.id.clone()))
            .debug_selector(move || selector.to_string())
            .role(Role::ListBox)
            .aria_label(self.label.clone())
            .a11y_synthetic_children(|tree| tree.parent_node().set_live(Live::Polite))
            .relative()
            .flex()
            .flex_col()
            .py(px(PADDING_Y))
            .rounded(px(radius))
            .bg(colors.surface_container)
            .shadow_md()
            .children(rows)
            .children(border(outline, radius, colors))
    }
}

impl RenderOnce for Autocomplete {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let outline = Theme::get(cx).borders.menu;
        let list = (!self.suggestions.is_empty())
            .then(|| self.list(Theme::shapes(cx).menu, outline, &colors));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .child(self.field)
            .children(list)
    }
}

#[cfg(test)]
mod tests;
