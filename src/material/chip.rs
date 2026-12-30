// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! Material 3 chips: assist, filter, input and suggestion.
//!
//! ```rust,ignore
//! Chip::new("near", "Nearby").kind(ChipKind::Filter).selected(self.near).on_click(toggle);
//! Chip::new("route", "Directions").elevated(true);
//! Chip::new("ada", "Ada").kind(ChipKind::Input).on_remove("Remove Ada", remove);
//! ```
//!
//! <https://m3.material.io/components/chips/specs>
//! Numbers from the `*ChipTokens` of androidx.compose.material3 (Apache-2.0):
//! <https://github.com/androidx/androidx/tree/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens>

use std::rc::Rc;

use gpui::accesskit::{Role, Toggled};
use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Hsla, SharedString, Window, div, prelude::*, px,
    rems,
};

use crate::icon::{CHECK, CLOSE, glyph};
use crate::pressable::{OnClick, TARGET, pressable, state_layer};
use crate::theme::{Colors, Theme};

const HEIGHT: f32 = 32.0;
const ICON: f32 = 18.0;
/// Beside a label, and beside an icon.
const PADDING: f32 = 16.0;
const ICON_PADDING: f32 = 8.0;
const GAP: f32 = 8.0;
/// Above and below a label that wraps.
const PADDING_Y: f32 = 4.0;
const LABEL_SIZE: f32 = 0.875;
const LABEL_LINE: f32 = 1.25;
/// Opacity of a disabled outline or fill, and of disabled content.
const DISABLED_FILL: f32 = 0.12;
const DISABLED_CONTENT: f32 = 0.38;

/// What a chip is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ChipKind {
    /// An action related to what is on screen.
    #[default]
    Assist,
    /// A filter, on or off.
    Filter,
    /// Something the user entered, often removable.
    Input,
    /// A proposed reply or search.
    Suggestion,
}

/// A small action, filter or entry.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    kind: ChipKind,
    selected: Option<bool>,
    icon: Option<SharedString>,
    elevated: bool,
    disabled: bool,
    on_click: Option<OnClick>,
    remove: Option<(SharedString, OnClick)>,
}

/// What one chip is drawn with.
#[derive(Clone, Copy)]
struct Paint {
    fill: Option<Hsla>,
    text: Hsla,
    icon: Hsla,
    outline: Option<Hsla>,
    raised: bool,
}

impl Chip {
    /// An assist chip that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ChipKind::Assist,
            selected: None,
            icon: None,
            elevated: false,
            disabled: false,
            on_click: None,
            remove: None,
        }
    }

    /// What it is for.
    pub fn kind(mut self, kind: ChipKind) -> Self {
        self.kind = kind;
        self
    }

    /// Make it a toggle, on or off. A selected filter chip shows a tick.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// An SVG drawn before the label. The label alone is spoken.
    pub fn leading_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// Filled and raised instead of outlined, for a chip over a picture or a map. An
    /// input chip has no elevated form and ignores it.
    pub fn elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs on release, by touch, enter, space or a screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    /// Add a cross that removes the chip; `label` is what a screen reader says
    /// for it. Its id is the chip's followed by `-remove`.
    pub fn on_remove(
        mut self,
        label: impl Into<SharedString>,
        on_remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.remove = Some((label.into(), Rc::new(on_remove)));
        self
    }

    fn paint(&self, c: &Colors) -> Paint {
        let on = self.selected == Some(true);
        let (text, icon) = match self.kind {
            _ if on => (c.on_secondary_container, c.on_secondary_container),
            ChipKind::Assist => (c.on_surface, c.primary),
            ChipKind::Filter | ChipKind::Suggestion => (c.on_surface_variant, c.primary),
            ChipKind::Input => (c.on_surface_variant, c.on_surface_variant),
        };
        let raised = self.elevated && self.kind != ChipKind::Input;
        let paint = Paint {
            fill: if on {
                Some(c.secondary_container)
            } else {
                raised.then_some(c.surface_container_low)
            },
            text,
            icon,
            outline: (!on && !raised).then_some(c.outline_variant),
            raised,
        };
        if !self.disabled {
            return paint;
        }
        Paint {
            fill: paint.fill.map(|_| c.on_surface.opacity(DISABLED_FILL)),
            text: c.on_surface.opacity(DISABLED_CONTENT),
            icon: c.on_surface.opacity(DISABLED_CONTENT),
            outline: paint.outline.map(|_| c.on_surface.opacity(DISABLED_FILL)),
            raised: false,
        }
    }
}

fn surface(element: Div, paint: Paint, radius: f32) -> Div {
    element
        .rounded(px(radius))
        .when_some(paint.fill, |element, fill| element.bg(fill))
        .when(paint.raised, |element| element.shadow_sm())
        .when_some(paint.outline, |element, outline| {
            element.border_1().border_color(outline)
        })
}

/// The label and its icon, drawn without the chip around them.
fn content(
    label: SharedString,
    icon: Option<SharedString>,
    removable: bool,
    disabled: bool,
    paint: Paint,
    radius: f32,
) -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .gap(px(GAP))
        .min_w_0()
        .min_h(px(HEIGHT))
        .pl(px(if icon.is_some() {
            ICON_PADDING
        } else {
            PADDING
        }))
        .pr(px(if removable { 0.0 } else { PADDING }))
        .py(px(PADDING_Y))
        .rounded(px(radius))
        .when(!disabled, |element| {
            element.child(state_layer(paint.text).rounded(px(radius)))
        })
        .children(icon.map(|path| glyph(path, paint.icon, Some(ICON))))
        .child(
            div()
                .min_w_0()
                .text_color(paint.text)
                .text_size(rems(LABEL_SIZE))
                .line_height(rems(LABEL_LINE))
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
}

/// The cross of a removable chip.
fn cross(
    id: SharedString,
    (label, on_remove): (SharedString, OnClick),
    disabled: bool,
    paint: Paint,
    ring: Hsla,
    radius: f32,
) -> impl IntoElement {
    pressable(id, Role::Button, label, disabled, ring, Some(on_remove))
        .flex_none()
        .rounded(px(radius))
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(px(HEIGHT))
                .rounded_full()
                .when(!disabled, |element| element.child(state_layer(paint.text)))
                .child(glyph(CLOSE.into(), paint.text, Some(ICON))),
        )
}

/// The two targets of a removable chip on one drawn chip, as high as its label.
fn joined(body: impl IntoElement, cross: impl IntoElement, paint: Paint, radius: f32) -> Div {
    let back = surface(div(), paint, radius)
        .absolute()
        .left_0()
        .right_0()
        .top(px((TARGET - HEIGHT) / 2.0))
        .bottom(px((TARGET - HEIGHT) / 2.0));
    div()
        .relative()
        .flex()
        .items_center()
        .max_w_full()
        .child(back)
        .child(body)
        .child(cross)
}

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let paint = self.paint(&colors);
        let radius = Theme::shapes(cx).chip;
        let removable = self.remove.is_some();
        let icon = if self.kind == ChipKind::Filter && self.selected == Some(true) {
            Some(CHECK.into())
        } else {
            self.icon
        };
        let mut drawn = content(
            self.label.clone(),
            icon,
            removable,
            self.disabled,
            paint,
            radius,
        );
        if !removable {
            drawn = surface(drawn, paint, radius);
        }
        let remove_id = SharedString::from(format!("{}-remove", self.id));
        let body = pressable(
            self.id,
            Role::Button,
            self.label,
            self.disabled,
            colors.primary,
            self.on_click,
        )
        .rounded(px(radius))
        .when_some(self.selected, |element, selected| {
            element.aria_toggled(if selected {
                Toggled::True
            } else {
                Toggled::False
            })
        })
        .child(drawn);

        match self.remove {
            None => body.into_any_element(),
            Some(remove) => {
                let ring = colors.primary;
                let cross = cross(remove_id, remove, self.disabled, paint, ring, radius);
                joined(body.min_w_0(), cross, paint, radius).into_any_element()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::material::conformance::{check, node};
    use crate::test_support::{Count, open, press, tap, tree};

    #[test]
    fn an_elevated_chip_is_filled_and_has_no_outline() {
        let c = Colors::light();
        let chip = Chip::new("c", "C").elevated(true);
        let paint = chip.paint(&c);
        assert_eq!(paint.fill, Some(c.surface_container_low));
        assert!(paint.outline.is_none() && paint.raised);
        let input = Chip::new("i", "I").kind(ChipKind::Input).elevated(true);
        assert!(!input.paint(&c).raised);
    }

    #[gpui::test]
    fn follows_the_press_rules(cx: &mut TestAppContext) {
        check(cx, "Button", std::convert::identity, |id, label, off, n| {
            Chip::new(id, label)
                .disabled(off)
                .on_click(move |_, _, _| n.add())
                .into_any_element()
        });
    }

    struct Entry {
        clicks: Count,
        removed: Count,
    }

    impl Render for Entry {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (clicks, removed) = (self.clicks.clone(), self.removed.clone());
            div().flex().child(
                Chip::new("ada", "Ada")
                    .kind(ChipKind::Input)
                    .selected(true)
                    .on_click(move |_, _, _| clicks.add())
                    .on_remove("Remove Ada", move |_, _, _| removed.add()),
            )
        }
    }

    #[gpui::test]
    fn the_cross_is_its_own_48_dp_control(cx: &mut TestAppContext) {
        let (clicks, removed) = (Count::default(), Count::default());
        let (_, cx) = open(cx, |_, _| Entry {
            clicks: clicks.clone(),
            removed: removed.clone(),
        });
        let cross = cx.debug_bounds("ada-remove").unwrap().size;
        assert!(cross.width >= px(48.0) && cross.height >= px(48.0));

        tap(cx, "ada-remove");
        assert_eq!((clicks.get(), removed.get()), (0, 1));
        press(cx, "tab");
        press(cx, "enter");
        press(cx, "tab");
        press(cx, "enter");
        assert_eq!((clicks.get(), removed.get()), (1, 2));

        let nodes = tree(cx);
        assert_eq!(node(&nodes, "Ada")["toggled"], "True");
        assert_eq!(node(&nodes, "Remove Ada")["role"], "Button");
    }
}
