// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The Material 3 exposed dropdown menu: one choice in a list.
//!
//! It is two parts, the field that shows the choice and the [`Menu`] it opens, so that the
//! app places the menu in its `OverlayHost`:
//!
//! ```rust,ignore
//! let sizes = Select::new("size", "Size").option("Small").option("Large").selected(self.size);
//! let field = self.anchor.wrap(sizes.clone().on_open(cx.listener(Self::open)));
//! OverlayHost::new(page).overlay(sizes.menu(&self.menu, &self.anchor, choose, close))
//! ```
//!
//! The app closes the menu from `on_select` and `on_dismiss`.
//!
//! <https://m3.material.io/components/menus/specs>
//!
//! The box takes the numbers of the outlined text field, from
//! [`OutlinedTextFieldTokens`] of androidx.compose.material3 (Apache-2.0).
//!
//! [`OutlinedTextFieldTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/OutlinedTextFieldTokens.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, DismissEvent, ElementId, SharedString, Window, div, prelude::*, px, rems,
};

use super::menu::{Menu, MenuAnchor, MenuItem};
use crate::icon::{ARROW_DROP_DOWN, glyph};
use crate::overlay::OverlayState;
use crate::pressable::{OnClick, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Smallest height of the box.
const HEIGHT: f32 = 56.0;
/// Corner of the box.
const RADIUS: f32 = 4.0;
/// Room beside and above the choice.
const PADDING: f32 = 16.0;
/// Room before the arrow.
const GAP: f32 = 8.0;
/// Room between the box and the label above it or the line below it.
const OUTSIDE_GAP: f32 = 4.0;
/// Size and line of the choice, in rems.
const TEXT: (f32, f32) = (1.0, 1.5);
/// Size and line of the label and the line below.
const SMALL: (f32, f32) = (0.75, 1.0);
/// Opacity of a disabled outline and of disabled content.
const DISABLED_OUTLINE: f32 = 0.12;
const DISABLED_CONTENT: f32 = 0.38;

/// Runs with the index of the option that was chosen.
type OnSelect = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A field that shows one choice of a list, and opens the list.
#[derive(IntoElement, Clone)]
pub struct Select {
    id: SharedString,
    label: SharedString,
    options: Vec<SharedString>,
    selected: Option<usize>,
    supporting: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    on_open: Option<OnClick>,
}

impl Select {
    /// `label` names the field and its list. The option at index `i` has the id `{id}-{i}`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: Vec::new(),
            selected: None,
            supporting: None,
            error: None,
            disabled: false,
            on_open: None,
        }
    }

    /// Add a choice.
    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(label.into());
        self
    }

    /// The index of the choice, if one is made.
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// A line of help under the field.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// What is wrong, shown in place of the help and added to what names the field.
    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs when the field is pressed; the app opens the menu.
    pub fn on_open(
        mut self,
        on_open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open = Some(Rc::new(on_open));
        self
    }

    /// The list of choices, over the page, next to `anchor`.
    pub fn menu<'a>(
        &self,
        state: &'a OverlayState,
        anchor: &'a MenuAnchor,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Menu<'a> {
        let on_select: OnSelect = Rc::new(on_select);
        let mut menu = Menu::new(state, anchor, self.label.clone(), on_dismiss);
        for (index, option) in self.options.iter().enumerate() {
            let id = ElementId::Name(format!("{}-{index}", self.id).into());
            let chosen = on_select.clone();
            menu = menu.item(
                MenuItem::new(id, option.clone())
                    .choice(self.selected == Some(index))
                    .on_click(move |_, window, cx| chosen(&index, window, cx)),
            );
        }
        menu
    }

    fn colors(&self, c: &Colors) -> (gpui::Hsla, gpui::Hsla, gpui::Hsla) {
        if self.disabled {
            let content = c.on_surface.opacity(DISABLED_CONTENT);
            (c.on_surface.opacity(DISABLED_OUTLINE), content, content)
        } else if self.error.is_some() {
            (c.error, c.error, c.on_surface)
        } else {
            (c.outline, c.on_surface_variant, c.on_surface)
        }
    }
}

fn small(text: SharedString, color: gpui::Hsla) -> gpui::Div {
    div()
        .min_w_0()
        .px(px(OUTSIDE_GAP))
        .text_size(rems(SMALL.0))
        .line_height(rems(SMALL.1))
        .text_color(color)
        .child(text)
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let (outline, quiet, ink) = self.colors(&colors);
        let chosen = self.selected.and_then(|i| self.options.get(i)).cloned();
        let boxed = div()
            .relative()
            .flex()
            .items_center()
            .gap(px(GAP))
            .w_full()
            .min_h(px(HEIGHT))
            .px(px(PADDING))
            .py(px(GAP))
            .rounded(px(RADIUS))
            .border_1()
            .border_color(outline)
            .when(!self.disabled, |element| {
                element.child(state_layer(ink).rounded(px(RADIUS)))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(rems(TEXT.0))
                    .line_height(rems(TEXT.1))
                    .text_color(ink)
                    .children(chosen.clone()),
            )
            .child(glyph(ARROW_DROP_DOWN.into(), quiet, None));
        let name = match &self.error {
            Some(error) => format!("{}, {error}", self.label).into(),
            None => self.label.clone(),
        };
        let below = self.error.clone().or(self.supporting.clone());

        pressable(
            ElementId::Name(self.id.clone()),
            Role::ComboBox,
            name,
            self.disabled,
            colors.primary,
            self.on_open,
        )
        .when_some(chosen, |element, value| element.aria_value(value))
        .w_full()
        .rounded(px(RADIUS))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(OUTSIDE_GAP))
                .w_full()
                .min_w_0()
                .child(small(self.label, quiet))
                .child(boxed)
                .children(below.map(|text| small(text, quiet))),
        )
    }
}

#[cfg(test)]
mod tests;
