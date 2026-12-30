//! How the field is put together on screen, and what it tells a screen reader.

use gpui::accesskit::{self, Live, Role};
use gpui::{
    Context, Div, ElementId, Entity, Hsla, MouseButton, MouseDownEvent, SharedString, Stateful,
    Window, deferred, div, prelude::*, px, rems,
};

use super::layout::{FieldText, Ink};
use super::overlay::Overlay;
use super::{Kind, TextField, Variant};
use crate::a11y::{Flag, flag};
use crate::icon::glyph;
use crate::material::button::Button;
use crate::pressable::TARGET;
use crate::theme::{Colors, Roles, Theme};

/// Room beside the text (`TextFieldPadding`).
const PADDING: f32 = 16.0;
/// Height of one line of the input, which the room above and below is computed around.
const LINE: f32 = 24.0;
/// The least room above and below the text in a low box.
const LEAST_PADDING: f32 = 4.0;
/// Room between an icon's 48 dp box and the text: 16 dp less the 12 dp around a 24 dp icon.
const ICON_GAP: f32 = 4.0;
/// Room before an icon in the search bar, whose icons sit 16 dp from the edge.
const SEARCH_INSET: f32 = 4.0;
/// Room between the box and the label above it or the line below it.
const OUTSIDE_GAP: f32 = 4.0;
/// Room before the label and the supporting line.
const LABEL_INSET: f32 = 4.0;
/// Size and line of the label and of the supporting line (body small), in rems.
const SMALL_SIZE: f32 = 0.75;
const SMALL_LINE: f32 = 1.0;
/// Opacity of a disabled container, outline and content.
const DISABLED_CONTAINER: f32 = 0.04;
const DISABLED_OUTLINE: f32 = 0.12;
const DISABLED_CONTENT: f32 = 0.38;

/// What one field is drawn with.
#[derive(Debug, Clone, Copy)]
struct Paint {
    fill: Option<Hsla>,
    /// The line under a filled field, or the outline.
    line: Hsla,
    thick: bool,
    label: Hsla,
    supporting: Hsla,
    icon: Hsla,
    ink: Ink,
}

impl Paint {
    fn new(variant: Variant, focused: bool, error: bool, roles: Roles, c: &Colors) -> Self {
        let line = match variant {
            _ if error => c.error,
            Variant::Search if focused => c.secondary,
            Variant::Search => gpui::transparent_black(),
            _ if focused => c.primary,
            Variant::Filled => (roles.field_line)(c),
            Variant::Outlined => (roles.field_outline)(c),
        };
        let accent = if error { c.error } else { c.primary };
        Self {
            fill: match variant {
                Variant::Filled => Some(c.surface_container_highest),
                Variant::Outlined => None,
                Variant::Search => Some(c.surface_container_high),
            },
            line,
            thick: focused || variant == Variant::Search,
            label: if focused || error {
                accent
            } else {
                c.on_surface_variant
            },
            supporting: if error { c.error } else { c.on_surface_variant },
            icon: if variant == Variant::Search {
                c.on_surface
            } else {
                (roles.icon)(c)
            },
            ink: Ink {
                text: c.on_surface,
                placeholder: c.on_surface_variant,
                accent,
            },
        }
    }

    fn disabled(self, variant: Variant, c: &Colors) -> Self {
        let content = c.on_surface.opacity(DISABLED_CONTENT);
        Self {
            fill: self.fill.map(|_| c.on_surface.opacity(DISABLED_CONTAINER)),
            line: match variant {
                Variant::Filled => content,
                Variant::Outlined => c.on_surface.opacity(DISABLED_OUTLINE),
                Variant::Search => gpui::transparent_black(),
            },
            thick: false,
            label: content,
            supporting: content,
            icon: content,
            ink: Ink {
                text: content,
                placeholder: content,
                accent: content,
            },
        }
    }
}

/// The label above the box, or the line under it.
fn small(text: SharedString, color: Hsla) -> Div {
    div()
        .min_w_0()
        .px(px(LABEL_INSET))
        .text_size(rems(SMALL_SIZE))
        .line_height(rems(SMALL_LINE))
        .text_color(color)
        .child(text)
}

/// The line or outline, drawn over the box so that a thicker one moves nothing.
fn edge(variant: Variant, paint: Paint, radius: f32) -> Div {
    let edge = div().absolute().border_color(paint.line);
    match variant {
        Variant::Filled => {
            let edge = edge.left_0().right_0().bottom_0();
            if paint.thick {
                edge.border_b_2()
            } else {
                edge.border_b_1()
            }
        }
        Variant::Outlined => {
            let edge = edge.inset_0().rounded(px(radius));
            if paint.thick {
                edge.border_2()
            } else {
                edge.border_1()
            }
        }
        Variant::Search => edge.inset_0().rounded(px(radius)).border_2(),
    }
}

impl TextField {
    /// The node of the field: what has the focus, takes the keys and is read.
    fn input(&self, ink: Ink, cx: &mut Context<Self>) -> Stateful<Div> {
        let entity = cx.entity();
        let selector = self.id.clone();
        let role = match (self.variant, self.kind) {
            (Variant::Search, Kind::Line) => Role::SearchInput,
            (_, Kind::Line) => Role::TextInput,
            (_, Kind::Multiline) => Role::MultilineTextInput,
            (_, Kind::Secret) => Role::PasswordInput,
        };
        let name = match &self.error {
            Some(error) => format!("{}, {error}", self.label).into(),
            None => self.label.clone(),
        };
        let input = div()
            .id("input")
            .debug_selector(move || selector.to_string())
            .role(role)
            .aria_label(name)
            // What is drawn may be cut: the whole of it is here.
            .when_some(self.placeholder.clone(), |element, placeholder| {
                element.aria_placeholder(placeholder)
            })
            .when(!self.is_secret(), |element| {
                element.aria_value(self.editor.text().to_owned())
            })
            .flex_1()
            .min_w_0()
            .py(px(self.padding_y()))
            .child(FieldText {
                field: entity.clone(),
                ink,
            });
        if self.disabled {
            return flag(input, Flag::Disabled);
        }
        let read_only = self.read_only;
        let input = input
            .track_focus(&self.focus)
            .on_a11y_action(accesskit::Action::Click, move |_, window, app| {
                entity.update(app, |field, field_cx| field.focus(window, field_cx));
            })
            .when(read_only, |element| {
                element.a11y_synthetic_children(|tree| tree.parent_node().set_read_only())
            });
        Self::jump_keys(Self::arrow_keys(Self::edit_keys(input, cx), cx), cx)
    }

    /// The room above and below the text: 16 dp in a box of 56.
    fn padding_y(&self) -> f32 {
        ((self.height - LINE) / 2.0).max(LEAST_PADDING)
    }

    /// The box, with its icons; a touch anywhere in it but on the button reaches the text.
    fn boxed(&self, paint: Paint, input: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let search = self.variant == Variant::Search;
        let inset = if search { SEARCH_INSET } else { 0.0 };
        let shapes = Theme::shapes(cx);
        let radius = if search {
            shapes.search_bar
        } else {
            shapes.field
        };
        let selector = format!("{}-box", self.id);
        let boxed = div()
            .id("box")
            .debug_selector(move || selector)
            .relative()
            .w_full()
            .min_h(px(self.height))
            .flex()
            .items_center()
            .gap(px(ICON_GAP))
            .when_some(paint.fill, |element, fill| element.bg(fill))
            .child(edge(self.variant, paint, radius));
        let boxed = match self.variant {
            Variant::Filled => boxed.rounded_t(px(radius)),
            Variant::Outlined | Variant::Search => boxed.rounded(px(radius)),
        };
        let boxed = match &self.leading {
            Some(path) => boxed.pl(px(inset)).child(
                div()
                    .flex_none()
                    .w(px(TARGET))
                    .h(px(self.height.min(TARGET)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph(path.clone(), paint.icon, None)),
            ),
            None => boxed.pl(px(PADDING)),
        };
        let boxed = boxed.child(input);
        match self.trailing_button() {
            Some(button) => boxed.pr(px(inset)).child(button),
            None => boxed.pr(px(PADDING)),
        }
    }

    /// At least 48 dp high around the box, so that a touch just off a low box still
    /// reaches the text.
    fn touch_area(&self, boxed: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let selector = format!("{}-touch", self.id);
        let area = div()
            .id("touch")
            .debug_selector(move || selector)
            .w_full()
            .min_h(px(TARGET))
            .flex()
            .flex_col()
            .justify_center()
            .child(boxed);
        if self.disabled {
            return area;
        }
        Self::pointers(area, cx)
    }

    fn trailing_button(&self) -> Option<Div> {
        let trailing = self.trailing.as_ref()?;
        let id = ElementId::Name(format!("{}-trailing", self.id).into());
        let mut button = Button::icon(id, trailing.icon.clone()).disabled(self.disabled);
        button.set_on_click(trailing.on_click.clone());
        let pressed = div()
            // The button is not the text: no caret moves and no keyboard opens.
            .block_mouse_except_scroll()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(button);
        // In a box lower than the button's target, the target overflows it evenly.
        Some(
            div()
                .flex_none()
                .flex()
                .items_center()
                .when(self.height < TARGET, |element| element.h(px(self.height)))
                .child(pressed),
        )
    }

    fn pointers(boxed: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        boxed
            .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
            .on_mouse_move(cx.listener(Self::pointer_moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::release))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::release))
            .on_mouse_down_out(cx.listener(|field, event: &MouseDownEvent, _, cx| {
                let on_overlay = field
                    .handles_shown
                    .iter()
                    .map(|handle| handle.map(|handle| handle.bounds))
                    .chain([field.bar_bounds])
                    .any(|bounds| bounds.is_some_and(|b| b.contains(&event.position)));
                if !on_overlay && (field.bar || field.handles) {
                    field.close_overlay();
                    cx.notify();
                }
            }))
            .on_scroll(cx.listener(Self::scroll_by))
    }

    /// The error, else the line of help.
    fn below(&self, color: Hsla) -> Option<Stateful<Div>> {
        let error = self.error.is_some();
        let text = self.error.clone().or_else(|| self.supporting.clone())?;
        Some(
            div()
                .id("supporting")
                .role(Role::Label)
                .aria_label(text.clone())
                .when(error, |element| {
                    element.a11y_synthetic_children(|tree| {
                        tree.parent_node().set_live(Live::Polite);
                    })
                })
                .child(small(text, color)),
        )
    }

    /// Settle what the focus changed since the last frame.
    fn sync_focus(&mut self, focused: bool) {
        if !focused {
            // Left for something else: no bar, no handles, no composition to come back to.
            self.close_overlay();
            self.editor.unmark();
            self.configured = false;
        } else if !self.configured {
            // Focused by another route (tab, accessibility): this runs before the platform is
            // told that a text input has the focus.
            self.configure_keyboard();
        }
    }

    fn overlay(&self, entity: Entity<Self>) -> Option<gpui::Deferred> {
        (self.bar || self.handles).then(|| deferred(Overlay::new(entity)))
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let focused = !self.disabled && self.focus.is_focused(window);
        self.sync_focus(focused);
        let error = self.error.is_some();
        let roles = Theme::roles(cx);
        let mut paint = Paint::new(self.variant, focused, error, roles, &colors);
        if let Some(fill) = self.fill {
            paint.fill = Some(fill(&colors));
        }
        if self.disabled {
            paint = paint.disabled(self.variant, &colors);
        }
        let input = self.input(paint.ink, cx);
        let boxed = self.boxed(paint, input, cx);
        let drawn = self.variant != Variant::Search && !self.label_hidden;
        let label = drawn.then(|| small(self.label.clone(), paint.label));
        div()
            .id(self.id.clone())
            .w_full()
            .min_w_0()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(OUTSIDE_GAP))
            .children(label)
            .child(self.touch_area(boxed, cx))
            .children(self.below(paint.supporting))
            .children(self.overlay(cx.entity()))
    }
}

#[cfg(test)]
mod paint_tests {
    use super::*;

    #[test]
    fn a_leading_icon_takes_the_icon_role_but_not_in_a_search_bar() {
        let c = Colors::light();
        let roles = Roles {
            icon: |colors| colors.tertiary,
            ..Roles::default()
        };
        let icon = |variant| Paint::new(variant, false, false, roles, &c).icon;
        assert_eq!(icon(Variant::Filled), c.tertiary);
        assert_eq!(icon(Variant::Outlined), c.tertiary);
        assert_eq!(icon(Variant::Search), c.on_surface);
    }

    #[test]
    fn focus_and_error_keep_their_lines() {
        let c = Colors::light();
        let roles = Roles {
            field_outline: |colors| colors.tertiary,
            field_line: |colors| colors.tertiary,
            ..Roles::default()
        };
        for variant in [Variant::Filled, Variant::Outlined] {
            assert_eq!(Paint::new(variant, true, false, roles, &c).line, c.primary);
            assert_eq!(Paint::new(variant, false, true, roles, &c).line, c.error);
        }
    }
}
