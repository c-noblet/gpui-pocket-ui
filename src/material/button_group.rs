// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The Material 3 button groups: the standard one, and the split button.
//!
//! The connected group, where one or several are chosen, is
//! [`SegmentedButton`](super::segmented::SegmentedButton).
//!
//! ```rust,ignore
//! ButtonGroup::new("format", "Format").button(bold).button(italic);
//!
//! SplitButton::new("send", "Send", "More ways to send")
//!     .on_click(cx.listener(Self::send))
//!     .on_more(cx.listener(Self::open_menu));
//! ```
//!
//! The second half of a split button opens what the app gives it, normally a
//! [`Menu`](super::menu::Menu) anchored to the whole button.
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`StandardButtonGroupSmallTokens`] and [`SplitButtonSmallTokens`]. The pressed button
//! of a group does not widen.
//!
//! [`StandardButtonGroupSmallTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/StandardButtonGroupSmallTokens.kt
//! [`SplitButtonSmallTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SplitButtonSmallTokens.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px, rems,
};

use super::button::{self, Button, Variant};
use crate::icon::{ARROW_DROP_DOWN, glyph};
use crate::pressable::{CONTAINER, INSET, OnClick, pressable, ring_radius, state_layer};
use crate::theme::Theme;

/// Room between two buttons of a group.
const BETWEEN: f32 = 12.0;
/// Room between the halves of a split button: what is drawn, less what the two
/// pressables keep around it.
const SPLIT: f32 = 2.0;
/// The largest corners where the halves meet.
const INNER: f32 = 4.0;
/// Padding of the first half, and of the second.
const LEADING: (f32, f32) = (16.0, 12.0);
const TRAILING: f32 = 13.0;
const TRAILING_ICON: f32 = 22.0;
const ICON_GAP: f32 = 8.0;

/// Buttons that belong together, side by side.
#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    label: SharedString,
    buttons: Vec<Button>,
}

impl ButtonGroup {
    /// `label` names the group to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            buttons: Vec::new(),
        }
    }

    /// Add a button. They wrap onto the next line when they do not fit.
    pub fn button(mut self, button: Button) -> Self {
        self.buttons.push(button);
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(BETWEEN - 2.0 * INSET))
            .children(self.buttons)
    }
}

/// An action, and next to it a button for the other ways to do it.
#[derive(IntoElement)]
pub struct SplitButton {
    id: SharedString,
    label: SharedString,
    more: SharedString,
    icon: Option<SharedString>,
    variant: Variant,
    disabled: bool,
    destructive: bool,
    on_click: Option<OnClick>,
    on_more: Option<OnClick>,
}

impl SplitButton {
    /// `label` is shown on the first half; `more` names the second, an arrow, to screen
    /// readers. The halves have the ids `{id}` and `{id}-more`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        more: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            more: more.into(),
            icon: None,
            variant: Variant::Filled,
            disabled: false,
            destructive: false,
            on_click: None,
            on_more: None,
        }
    }

    /// An SVG drawn before the label.
    pub fn leading_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// How much it stands out, as for a [`Button`].
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Both halves greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Both halves in the error colours: what it does cannot be undone.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Runs on release of the first half.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    /// Runs on release of the arrow.
    pub fn on_more(
        mut self,
        on_more: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_more = Some(Rc::new(on_more));
        self
    }
}

/// The outer and inner radius of the halves, from the theme's `button` shape.
fn corners(shape: f32) -> (f32, f32) {
    let outer = shape.min(CONTAINER / 2.0);
    (outer, outer.min(INNER))
}

/// What one half draws: its end on the outside, small corners where they meet.
fn half(
    paint: button::Paint,
    elevated: bool,
    disabled: bool,
    first: bool,
    (outer, inner): (f32, f32),
) -> Div {
    let (outer, inner) = (px(outer), px(inner));
    let (left, right) = if first {
        (outer, inner)
    } else {
        (inner, outer)
    };
    let drawn = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(ICON_GAP))
        .min_w_0()
        .min_h(px(CONTAINER))
        .rounded_tl(left)
        .rounded_bl(left)
        .rounded_tr(right)
        .rounded_br(right)
        .when_some(paint.fill, |element, fill| element.bg(fill))
        .when_some(paint.outline, |element, outline| {
            element.border_1().border_color(outline)
        })
        .when(elevated, |element| element.shadow_sm());
    if disabled {
        return drawn;
    }
    drawn.child(
        state_layer(paint.content)
            .rounded_tl(left)
            .rounded_bl(left)
            .rounded_tr(right)
            .rounded_br(right),
    )
}

/// The pressable around a half, with the corners of what it holds.
fn around(pressed: Stateful<Div>, first: bool, (outer, inner): (f32, f32)) -> Stateful<Div> {
    let outer = px(ring_radius(outer));
    let inner = px(ring_radius(inner));
    let (left, right) = if first {
        (outer, inner)
    } else {
        (inner, outer)
    };
    let side = px(SPLIT / 2.0 - INSET);
    pressed
        .items_stretch()
        .rounded_tl(left)
        .rounded_bl(left)
        .rounded_tr(right)
        .rounded_br(right)
        .map(|element| {
            if first {
                element.mr(side)
            } else {
                element.ml(side)
            }
        })
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let mut paint = button::paint(self.variant, false, None, self.destructive, &colors);
        if self.disabled {
            paint = paint.disabled(&colors);
        }
        let elevated = self.variant == Variant::Elevated && !self.disabled;
        let corners = corners(Theme::shapes(cx).button);
        let text = Theme::text(cx).button;
        let border = paint.outline.map_or(0.0, |_| 2.0);

        let first = half(paint, elevated, self.disabled, true, corners)
            .w_full()
            .pl(px(LEADING.0))
            .pr(px(LEADING.1))
            .py(px(text.padding_y(CONTAINER, border)))
            .children(
                self.icon
                    .map(|path| glyph(path, paint.content, Some(text.icon))),
            )
            .child(
                div()
                    .min_w_0()
                    .text_size(rems(text.size()))
                    .line_height(rems(text.line()))
                    .font_weight(text.weight)
                    .text_color(paint.content)
                    .child(self.label.clone()),
            );
        let second = half(paint, elevated, self.disabled, false, corners)
            .flex_none()
            .px(px(TRAILING))
            .child(glyph(
                ARROW_DROP_DOWN.into(),
                paint.content,
                Some(TRAILING_ICON),
            ));

        let main = pressable(
            ElementId::Name(self.id.clone()),
            Role::Button,
            self.label,
            self.disabled,
            colors.primary,
            self.on_click,
        );
        let arrow = pressable(
            ElementId::Name(format!("{}-more", self.id).into()),
            Role::Button,
            self.more,
            self.disabled,
            colors.primary,
            self.on_more,
        );
        div()
            .flex()
            .flex_none()
            .items_stretch()
            .max_w_full()
            .child(around(main, true, corners).min_w_0().child(first))
            .child(around(arrow, false, corners).flex_none().child(second))
    }
}

#[cfg(test)]
mod tests;
