// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! Material 3 buttons: five kinds with text, and the icon button.
//!
//! The corners are the theme's [`Shapes`](crate::theme::Shapes): `button`, or
//! `icon_button` for an icon button.
//!
//! ```rust,ignore
//! Button::new("save", "Save").on_click(cx.listener(|this, _, _, cx| this.save(cx)));
//! Button::new("cancel", "Cancel").variant(Variant::Text);
//! Button::icon("close", Icon::new(icon::CLOSE, "Close")).variant(Variant::Tonal);
//! ```
//!
//! <https://m3.material.io/components/buttons/specs>
//! <https://m3.material.io/components/icon-buttons/specs>

use std::rc::Rc;

use gpui::accesskit::{Role, Toggled};
use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, SharedString, Window, div, prelude::*, px, rems,
};

use crate::icon::{Icon, glyph};
use crate::pressable::{CONTAINER, OnClick, pressable, ring_radius, state_layer};
use crate::theme::{Colors, Theme};

/// Padding beside the label of a filled, tonal, elevated or outlined button.
const PADDING: f32 = 24.0;
/// The same for a text button.
const TEXT_PADDING: f32 = 12.0;
/// Padding on the side of a leading icon.
const ICON_PADDING: f32 = 16.0;
/// Padding above and below a label that wraps.
const PADDING_Y: f32 = 8.0;
/// Room between the icon and the label.
const ICON_GAP: f32 = 8.0;
/// Side of a leading icon.
const LEADING_ICON: f32 = 18.0;
/// Label size and line, in rems so that they follow the text size.
const LABEL_SIZE: f32 = 0.875;
const LABEL_LINE: f32 = 1.25;
/// Opacity of a disabled fill or outline, and of disabled content.
const DISABLED_FILL: f32 = 0.12;
const DISABLED_CONTENT: f32 = 0.38;

/// How much a button stands out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    /// The main action.
    #[default]
    Filled,
    /// Secondary, filled with a quieter colour.
    Tonal,
    /// On a low surface, with a shadow.
    Elevated,
    /// Secondary, with an outline.
    Outlined,
    /// The least: the label only. For an icon button, the icon only.
    Text,
}

/// What one button is drawn with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Paint {
    pub(super) fill: Option<Hsla>,
    pub(super) content: Hsla,
    pub(super) outline: Option<Hsla>,
}

/// A button with a label, or with an icon that has one.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    icon_only: bool,
    variant: Variant,
    selected: Option<bool>,
    disabled: bool,
    on_click: Option<OnClick>,
}

impl Button {
    /// A button that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            icon_only: false,
            variant: Variant::Filled,
            selected: None,
            disabled: false,
            on_click: None,
        }
    }

    /// A button that shows `icon` alone; it starts as [`Variant::Text`].
    pub fn icon(id: impl Into<ElementId>, icon: Icon) -> Self {
        let mut button = Self::new(id, icon.label().clone()).variant(Variant::Text);
        button.icon = Some(icon.path().clone());
        button.icon_only = true;
        button
    }

    /// An SVG drawn before the label. The label alone is spoken.
    pub fn leading_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// How much it stands out.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Make it a toggle, on or off. The app changes it from `on_click`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn set_on_click(&mut self, on_click: OnClick) {
        self.on_click = Some(on_click);
    }

    /// Runs on release, by touch, enter, space or a screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }
}

pub(super) fn paint(
    variant: Variant,
    icon_only: bool,
    selected: Option<bool>,
    c: &Colors,
) -> Paint {
    let off = selected == Some(false);
    let on = selected == Some(true);
    let (fill, content, outline) = match variant {
        Variant::Filled if off => (Some(c.surface_container_highest), c.primary, None),
        Variant::Filled => (Some(c.primary), c.on_primary, None),
        Variant::Tonal if off => (
            Some(c.surface_container_highest),
            c.on_surface_variant,
            None,
        ),
        Variant::Tonal => (Some(c.secondary_container), c.on_secondary_container, None),
        Variant::Elevated => (Some(c.surface_container_low), c.primary, None),
        Variant::Outlined if on => (Some(c.inverse_surface), c.inverse_on_surface, None),
        Variant::Outlined if icon_only => (None, c.on_surface_variant, Some(c.outline)),
        Variant::Outlined => (None, c.primary, Some(c.outline)),
        Variant::Text if icon_only && !on => (None, c.on_surface_variant, None),
        Variant::Text => (None, c.primary, None),
    };
    Paint {
        fill,
        content,
        outline,
    }
}

impl Paint {
    pub(super) fn disabled(self, c: &Colors) -> Self {
        Self {
            fill: self.fill.map(|_| c.on_surface.opacity(DISABLED_FILL)),
            content: c.on_surface.opacity(DISABLED_CONTENT),
            outline: self.outline.map(|_| c.on_surface.opacity(DISABLED_FILL)),
        }
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let mut paint = paint(self.variant, self.icon_only, self.selected, &colors);
        if self.disabled {
            paint = paint.disabled(&colors);
        }

        let shapes = Theme::shapes(cx);
        let radius = if self.icon_only {
            shapes.icon_button
        } else {
            shapes.button
        };
        let elevated = self.variant == Variant::Elevated && !self.disabled;
        let drawn = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(ICON_GAP))
            .min_w_0()
            .min_h(px(CONTAINER))
            .rounded(px(radius))
            .when_some(paint.fill, |element, fill| element.bg(fill))
            .when_some(paint.outline, |element, outline| {
                element.border_1().border_color(outline)
            })
            .when(elevated, |element| element.shadow_sm())
            .when(!self.disabled, |element| {
                element.child(state_layer(paint.content).rounded(px(radius)))
            });

        let drawn = if self.icon_only {
            drawn
                .w(px(CONTAINER))
                .flex_none()
                .children(self.icon.map(|path| glyph(path, paint.content, None)))
        } else {
            labelled(drawn, self.variant, self.icon, &self.label, paint.content)
        };

        pressable(
            self.id,
            Role::Button,
            self.label,
            self.disabled,
            colors.primary,
            self.on_click,
        )
        .rounded(px(ring_radius(radius)))
        .when_some(self.selected, |element, selected| {
            element.aria_toggled(if selected {
                Toggled::True
            } else {
                Toggled::False
            })
        })
        .child(drawn)
    }
}

fn labelled(
    drawn: gpui::Div,
    variant: Variant,
    icon: Option<SharedString>,
    label: &SharedString,
    content: Hsla,
) -> gpui::Div {
    let side = if variant == Variant::Text {
        TEXT_PADDING
    } else {
        PADDING
    };
    let start = if icon.is_some() {
        side.min(ICON_PADDING)
    } else {
        side
    };
    drawn
        .pl(px(start))
        .pr(px(side))
        .py(px(PADDING_Y))
        .children(icon.map(|path| glyph(path, content, Some(LEADING_ICON))))
        .child(
            div()
                .min_w_0()
                .text_center()
                .text_size(rems(LABEL_SIZE))
                .line_height(rems(LABEL_LINE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(content)
                .child(label.clone()),
        )
}

#[cfg(test)]
#[expect(clippy::arithmetic_side_effects, reason = "test sizes")]
mod tests {
    use super::*;
    use crate::a11y::probe;
    use crate::icon::CLOSE;
    use crate::test_support::{Count, open, press, swipe, tap, touch_tap};
    use gpui::{Context, Modifiers, MouseButton, TestAppContext, TouchPhase};

    struct Page {
        clicks: Count,
        on: bool,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.clicks.clone();
            let count = move |_: &ClickEvent, _: &mut Window, _: &mut App| clicks.add();
            div()
                .id("scroll")
                .size_full()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .items_start()
                .child(Button::new("save", "Save").on_click(count.clone()))
                .child(
                    Button::new("off", "Off")
                        .disabled(true)
                        .on_click(count.clone()),
                )
                .child(
                    Button::icon("close", Icon::new(CLOSE, "Close"))
                        .selected(self.on)
                        .on_click(count),
                )
                .child(div().flex_none().h(px(2000.0)))
        }
    }

    fn page(cx: &mut TestAppContext) -> (Count, &mut gpui::VisualTestContext) {
        let clicks = Count::default();
        let seen = clicks.clone();
        let (_, cx) = open(cx, |_, _| Page { clicks, on: true });
        (seen, cx)
    }

    #[gpui::test]
    fn clicks_on_release(cx: &mut TestAppContext) {
        let (clicks, cx) = page(cx);
        let center = cx.debug_bounds("save").unwrap().center();

        cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::none());
        assert_eq!(clicks.get(), 0);
        cx.simulate_mouse_up(center, MouseButton::Left, Modifiers::none());
        assert_eq!(clicks.get(), 1);

        touch_tap(cx, "save");
        assert_eq!(clicks.get(), 2);
    }

    #[gpui::test]
    fn a_scroll_that_starts_on_it_does_not_click(cx: &mut TestAppContext) {
        let (clicks, cx) = page(cx);
        let before = cx.debug_bounds("save").unwrap();

        swipe(cx, before.center(), px(-200.0));

        assert!(cx.debug_bounds("save").unwrap().top() < before.top());
        assert_eq!(clicks.get(), 0);
    }

    #[gpui::test]
    fn a_cancelled_touch_does_not_click(cx: &mut TestAppContext) {
        let (clicks, cx) = page(cx);
        let center = cx.debug_bounds("save").unwrap().center();

        crate::test_support::touch(cx, TouchPhase::Started, center);
        crate::test_support::touch(cx, TouchPhase::Cancelled, center);

        assert_eq!(clicks.get(), 0);
    }

    #[gpui::test]
    fn every_target_is_48_dp(cx: &mut TestAppContext) {
        let (_, cx) = page(cx);
        for id in ["save", "off", "close"] {
            let size = cx.debug_bounds(id).unwrap().size;
            assert!(
                size.width >= px(48.0) && size.height >= px(48.0),
                "{id}: {size:?}"
            );
        }
    }

    #[gpui::test]
    fn keyboard_focuses_and_clicks_but_skips_the_disabled(cx: &mut TestAppContext) {
        let (clicks, cx) = page(cx);

        press(cx, "tab");
        press(cx, "enter");
        assert_eq!(clicks.get(), 1);
        // The next stop is the icon button, not the disabled one.
        press(cx, "tab");
        press(cx, "space");
        assert_eq!(clicks.get(), 2);
        press(cx, "shift-tab");
        press(cx, "enter");
        assert_eq!(clicks.get(), 3);
    }

    #[gpui::test]
    fn a_tap_leaves_the_focus(cx: &mut TestAppContext) {
        let (_, cx) = page(cx);

        tap(cx, "save");

        assert!(cx.update(|window, cx| window.focused(cx)).is_none());
    }

    #[gpui::test]
    fn screen_readers_get_role_label_and_state(cx: &mut TestAppContext) {
        let (_, cx) = page(cx);
        probe::take();

        let nodes = crate::test_support::tree(cx);

        let node = |label: &str| nodes.iter().find(|n| n["label"] == label).cloned().unwrap();
        for label in ["Save", "Off", "Close"] {
            assert_eq!(node(label)["role"], "Button", "{label}");
        }
        assert_eq!(node("Close")["toggled"], "True");
        let actions = |label: &str| node(label)["on_action"].to_string();
        assert!(actions("Save").contains("Click"));
        assert!(!actions("Off").contains("Click"));

        let off = probe::take();
        assert!(
            off.iter()
                .any(|n| n.disabled && n.label.as_deref() == Some("Off"))
        );
        assert!(off.iter().all(|n| n.label.as_deref() == Some("Off")));
    }

    struct Narrow(SharedString);

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(240.0))
                .flex()
                .flex_col()
                .items_start()
                .child(Button::new("long", self.0.clone()).leading_icon(CLOSE))
        }
    }

    #[gpui::test]
    fn a_long_label_wraps_and_grows_with_the_text_size(cx: &mut TestAppContext) {
        let label = "Enregistrer les modifications et fermer la fenêtre";
        let (_, cx) = open(cx, |_, _| Narrow(label.into()));
        let small = cx.debug_bounds("long").unwrap();

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let large = cx.debug_bounds("long").unwrap();

        assert!(large.right() <= px(240.0), "{large:?}");
        let grown = large.size.height - small.size.height;
        assert!(grown >= px(20.0), "{small:?} {large:?}");
    }

    #[test]
    fn toggles_change_colours_and_disabled_greys_them() {
        let c = Colors::light();
        for variant in [
            Variant::Filled,
            Variant::Tonal,
            Variant::Outlined,
            Variant::Text,
        ] {
            assert_ne!(
                paint(variant, true, Some(true), &c),
                paint(variant, true, Some(false), &c),
                "{variant:?}"
            );
        }
        let grey = paint(Variant::Filled, false, None, &c).disabled(&c);
        assert_eq!(grey.content, c.on_surface.opacity(DISABLED_CONTENT));
    }
}
