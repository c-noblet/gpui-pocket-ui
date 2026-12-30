// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! A code of a few digits, such as one received by text message.
//!
//! One hidden [`TextField`] takes the keyboard, the paste and the screen reader; the boxes
//! only draw what it holds. It is an entity, because the field is.
//!
//! ```rust,ignore
//! let code = cx.new(|cx| CodeInput::new("sms", "Code", 6, window, cx));
//! cx.subscribe(&code, |this, _, event: &CodeInputEvent, cx| {
//!     if let CodeInputEvent::Completed(code) = event { this.check(code, cx) }
//! })
//! .detach();
//! ```
//!
//! `CodeInput::fill(|colors| colors.surface_container_lowest)` gives the boxes a background,
//! as `TextField::fill` does.
//!
//! Material 3 has no specification for it: a box takes the outline, the corner and the
//! height of the outlined text field.

use gpui::{
    Context, Div, ElementId, Entity, EventEmitter, Focusable, Hsla, SharedString, Window, div,
    prelude::*, px, rems,
};

use super::text_field::{KeyboardType, TextField, TextFieldEvent, Variant};
use crate::theme::{Colors, Roles, Theme};

/// Size of a box, at least.
const WIDTH: f32 = 48.0;
const HEIGHT: f32 = 56.0;
/// Room between two boxes.
const GAP: f32 = 8.0;
/// Room between the label and the boxes.
const OUTSIDE_GAP: f32 = 4.0;
/// Size and line of a digit, and of the label.
const DIGIT: (f32, f32) = (1.5, 2.0);
const SMALL: (f32, f32) = (0.75, 1.0);

/// What the app hears.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeInputEvent {
    /// The digits typed so far.
    Changed(SharedString),
    /// The last digit was typed.
    Completed(SharedString),
}

/// Boxes for a code. Make one with `cx.new`.
pub struct CodeInput {
    id: SharedString,
    label: SharedString,
    length: usize,
    field: Entity<TextField>,
    error: Option<SharedString>,
    fill: Option<fn(&Colors) -> Hsla>,
    /// The digits last told to the app.
    code: SharedString,
}

impl EventEmitter<CodeInputEvent> for CodeInput {}

impl CodeInput {
    /// `length` digits. `label` names the field on screen and to screen readers; the field
    /// has the id `{id}`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        length: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (id, label) = (id.into(), label.into());
        let (name, field_label) = (ElementId::Name(id.clone()), label.clone());
        let field = cx.new(|cx| {
            TextField::new(name, field_label, cx)
                .variant(Variant::Outlined)
                .keyboard(KeyboardType::NumberPad)
        });
        cx.subscribe_in(&field, window, |input, _, event, window, cx| {
            if *event == TextFieldEvent::Changed {
                input.typed(window, cx);
            }
        })
        .detach();
        Self {
            id,
            label,
            length: length.max(1),
            field,
            error: None,
            fill: None,
            code: SharedString::default(),
        }
    }

    /// What the boxes are filled with; transparent without it. Take a surface role: the
    /// digits keep their colour.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// The digits typed.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Say what is wrong under the boxes and in the name of the field.
    pub fn set_error(&mut self, error: Option<SharedString>, cx: &mut Context<Self>) {
        self.error.clone_from(&error);
        self.field
            .update(cx, |field, cx| field.set_error(error, cx));
        cx.notify();
    }

    /// Empty the boxes.
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.code = SharedString::default();
        self.field
            .update(cx, |field, cx| field.set_text("", window, cx));
        cx.notify();
    }

    /// Keep the digits that fit, and tell the app when they changed.
    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.field.read(cx).text();
        let code: String = typed
            .chars()
            .filter(char::is_ascii_digit)
            .take(self.length)
            .collect();
        if code != typed {
            self.field
                .update(cx, |field, cx| field.set_text(&code, window, cx));
        }
        if code == *self.code {
            return;
        }
        self.code = code.into();
        cx.emit(CodeInputEvent::Changed(self.code.clone()));
        if self.code.len() == self.length {
            cx.emit(CodeInputEvent::Completed(self.code.clone()));
        }
        cx.notify();
    }

    fn boxes(&self, focused: bool, radius: f32, roles: Roles, colors: &Colors) -> Div {
        let next = self.code.len().min(self.length.saturating_sub(1));
        let digits = self.code.chars().map(Some).chain(std::iter::repeat(None));
        div()
            .flex()
            .gap(px(GAP))
            .children(digits.take(self.length).enumerate().map(|(index, digit)| {
                let outline = if self.error.is_some() {
                    colors.error
                } else if focused && index == next {
                    colors.primary
                } else {
                    (roles.field_outline)(colors)
                };
                let drawn = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_1()
                    .min_w_0()
                    .max_w(px(WIDTH))
                    .min_h(px(HEIGHT))
                    .rounded(px(radius))
                    .when_some(self.fill, |element, fill| element.bg(fill(colors)))
                    .border_color(outline)
                    .text_size(rems(DIGIT.0))
                    .line_height(rems(DIGIT.1))
                    .text_color(colors.on_surface)
                    .children(digit.map(|digit| digit.to_string()));
                if focused && index == next {
                    drawn.border_2()
                } else {
                    drawn.border_1()
                }
            }))
    }
}

impl Render for CodeInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let focused = self.field.read(cx).focus_handle(cx).is_focused(window);
        let selector = format!("{}-boxes", self.id);
        let label_color = if self.error.is_some() {
            colors.error
        } else {
            colors.on_surface_variant
        };
        let small = |text: SharedString| {
            div()
                .text_size(rems(SMALL.0))
                .line_height(rems(SMALL.1))
                .text_color(label_color)
                .child(text)
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .gap(px(OUTSIDE_GAP))
            .child(
                div()
                    .debug_selector(move || selector)
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(OUTSIDE_GAP))
                    .child(small(self.label.clone()))
                    .child(self.boxes(focused, Theme::shapes(cx).field, Theme::roles(cx), &colors))
                    // Over the boxes, so that a touch on them reaches it.
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .opacity(0.0)
                            .child(self.field.clone()),
                    ),
            )
            .children(self.error.clone().map(small))
    }
}

#[cfg(test)]
mod tests;
