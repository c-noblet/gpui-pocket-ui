// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! Material 3 buttons: five kinds with text, and the icon button.
//!
//! The corners are the theme's [`Shapes`](crate::theme::Shapes): `button`, or
//! `icon_button` for an icon button. The label and the leading icon are its
//! [`ButtonText`](crate::theme::ButtonText).
//!
//! ```rust,ignore
//! Button::new("save", "Save").on_click(cx.listener(|this, _, _, cx| this.save(cx)));
//! Button::new("cancel", "Cancel").variant(Variant::Text);
//! Button::icon("close", Icon::new(icon::CLOSE, "Close")).variant(Variant::Tonal);
//! Button::new("delete", "Delete").destructive().full_width().height(56.0);
//! Button::new("skip", "Skip")
//!     .variant(Variant::Outlined)
//!     .fill(|colors| colors.surface_container_high);
//! Button::new("play", "Play")
//!     .on_click(cx.listener(Self::play))
//!     .on_long_press("Play from the start", cx.listener(Self::restart));
//! ```
//!
//! **Long press.** A hold of a finger, or of a mouse held still, runs the handler; lifting
//! then does not click, and a finger that moves scrolls and runs nothing. On Android it is
//! the long press of the button's own node: TalkBack says "double-tap and hold to " and the
//! label, so name it by what it does ("delete the message"). On iOS a screen reader finds it
//! as a second button with that label. A keyboard runs it with shift+enter or the `menu`
//! key. A button inside a [`Tooltip`](super::tooltip::Tooltip)
//! gets no long press from a finger: the tooltip takes it.
//!
//! <https://m3.material.io/components/buttons/specs>
//! <https://m3.material.io/components/icon-buttons/specs>

use std::rc::Rc;

use gpui::accesskit::{Role, Toggled};
use gpui::{
    App, ClickEvent, Div, ElementId, Hsla, SharedString, Stateful, Window, div, prelude::*, px,
    rems,
};

use crate::a11y::{actions_on_node, declare, spoken_action};
use crate::icon::{Icon, glyph};
use crate::long_press;
use crate::pressable::{CONTAINER, OnClick, pressable, ring_radius, state_layer};
use crate::theme::{ButtonText, Colors, Theme};

/// Padding beside the label of a filled, tonal, elevated or outlined button.
const PADDING: f32 = 24.0;
/// The same for a text button.
const TEXT_PADDING: f32 = 12.0;
/// Padding on the side of a leading icon.
const ICON_PADDING: f32 = 16.0;
/// Room between the icon and the label.
const ICON_GAP: f32 = 8.0;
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
    destructive: bool,
    full_width: bool,
    fill: Option<fn(&Colors) -> Hsla>,
    content: Option<fn(&Colors) -> Hsla>,
    height: f32,
    /// The padding beside the label, when a dialog names it.
    side: Option<f32>,
    on_click: Option<OnClick>,
    long_press: Option<(SharedString, OnClick)>,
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
            destructive: false,
            full_width: false,
            fill: None,
            content: None,
            height: CONTAINER,
            side: None,
            on_click: None,
            long_press: None,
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

    /// Drawn in the error colours: what it does cannot be undone.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// What is drawn takes the width of the parent. An icon button stays square.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// What an [`Variant::Outlined`] button is filled with. The other variants, and an
    /// outlined toggle that is on, ignore it. Take a surface role: the label keeps its
    /// colour.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// The colour of the label and the icon, and of the layer that shows a press. A
    /// disabled button, a destructive one and a toggle that is on keep their own. Take a
    /// role that reaches 4.5:1 on what is behind it.
    pub fn content(mut self, content: fn(&Colors) -> Hsla) -> Self {
        self.content = Some(content);
        self
    }

    /// The height of what is drawn, in dp; 40 by default. An icon button is as wide. The
    /// target stays at least 48 dp, and a long or large label still makes it taller.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(0.0);
        self
    }

    /// Runs when the button is held, instead of `on_click`. `label` names the action to
    /// screen readers (see the [module](self)). The event says it is secondary (`ClickEvent::is_secondary`) after a
    /// hold, and is a keyboard one from the keyboard or a screen reader.
    pub fn on_long_press(
        mut self,
        label: impl Into<SharedString>,
        on_long_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.long_press = Some((label.into(), Rc::new(on_long_press)));
        self
    }

    pub(crate) fn set_side_padding(&mut self, side: f32) {
        self.side = Some(side.max(0.0));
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
    destructive: bool,
    c: &Colors,
) -> Paint {
    if destructive {
        return error_paint(variant, selected, c);
    }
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

/// [`paint`] in the error colours.
fn error_paint(variant: Variant, selected: Option<bool>, c: &Colors) -> Paint {
    let off = selected == Some(false);
    let on = selected == Some(true);
    let (fill, content, outline) = match variant {
        Variant::Filled | Variant::Tonal if off => {
            (Some(c.surface_container_highest), c.error, None)
        }
        Variant::Filled => (Some(c.error), c.on_error, None),
        Variant::Tonal => (Some(c.error_container), c.on_error_container, None),
        Variant::Elevated => (Some(c.surface_container_low), c.error, None),
        Variant::Outlined if on => (Some(c.error), c.on_error, None),
        Variant::Outlined => (None, c.error, Some(c.error)),
        Variant::Text => (None, c.error, None),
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

impl Button {
    fn paint(&self, colors: &Colors) -> Paint {
        let mut paint = paint(
            self.variant,
            self.icon_only,
            self.selected,
            self.destructive,
            colors,
        );
        let outlined = self.variant == Variant::Outlined && self.selected != Some(true);
        if let Some(fill) = self.fill.filter(|_| outlined) {
            paint.fill = Some(fill(colors));
        }
        if self.disabled {
            paint = paint.disabled(colors);
        }
        paint
    }

    /// [`Button::paint`], with the theme's role for the icon of a quiet icon button.
    fn themed(&self, icon: fn(&Colors) -> Hsla, colors: &Colors) -> Paint {
        let mut paint = self.paint(colors);
        let quiet = matches!(self.variant, Variant::Text | Variant::Outlined);
        let off = self.selected != Some(true) && !self.disabled && !self.destructive;
        if self.icon_only && quiet && off {
            paint.content = icon(colors);
        }
        if let Some(content) = self.content.filter(|_| off) {
            paint.content = content(colors);
        }
        paint
    }

    /// What is drawn inside the target, with corners of `radius`.
    fn drawn(&self, radius: f32, theme: &Theme, colors: &Colors) -> Div {
        let paint = self.themed(theme.roles.icon, colors);
        let text = theme.text.button.cleaned();
        let elevated = self.variant == Variant::Elevated && !self.disabled;
        let drawn = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(ICON_GAP))
            .min_w_0()
            .min_h(px(self.height))
            .rounded(px(radius))
            .when_some(paint.fill, |element, fill| element.bg(fill))
            .when_some(paint.outline, |element, outline| {
                element.border_1().border_color(outline)
            })
            .when(elevated, |element| element.shadow_sm())
            .when(!self.disabled, |element| {
                element.child(state_layer(paint.content).rounded(px(radius)))
            });

        if self.icon_only {
            let path = self.icon.clone();
            return drawn
                .w(px(self.height))
                .flex_none()
                .children(path.map(|path| glyph(path, paint.content, None)));
        }
        labelled(drawn, self, paint, text).when(self.full_width, |drawn| drawn.flex_1())
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let shapes = Theme::shapes(cx);
        let radius = if self.icon_only {
            shapes.icon_button
        } else {
            shapes.button
        };
        let drawn = self.drawn(radius, &Theme::get(cx), &colors);
        let held = self.long_press.filter(|_| !self.disabled);
        let (on_click, hold) = match held {
            None => (self.on_click, None),
            Some((label, run)) => {
                let (click, listeners) =
                    long_press::click_after(&self.id, self.on_click, run.clone(), window, cx);
                (Some(click), Some((label, run, listeners)))
            }
        };

        let name = self.label.clone();
        pressable(
            self.id,
            Role::Button,
            self.label,
            self.disabled,
            colors.primary,
            on_click,
        )
        .rounded(px(ring_radius(radius)))
        .when(self.full_width && !self.icon_only, |element| {
            element.w_full()
        })
        .when_some(self.selected, |element, selected| {
            element.aria_toggled(if selected {
                Toggled::True
            } else {
                Toggled::False
            })
        })
        .child(drawn)
        .when_some(hold, |element, (label, run, listeners)| {
            held_action(element, &name, label, run).child(listeners)
        })
    }
}

/// The other ways to a long press: a screen reader's, and the keyboard.
fn held_action(
    element: Stateful<Div>,
    button: &SharedString,
    label: SharedString,
    run: OnClick,
) -> Stateful<Div> {
    let spoken = run.clone();
    let element = element.on_key_down(move |event, window, cx| {
        let stroke = &event.keystroke;
        let shift_enter = stroke.key == "enter" && stroke.modifiers.shift;
        if stroke.key == "menu" || shift_enter {
            cx.stop_propagation();
            run(&ClickEvent::default(), window, cx);
        }
    });
    if actions_on_node() {
        return declare(element, button, Some((label, spoken)), Vec::new());
    }
    element.child(spoken_action(
        "long-press-action",
        label,
        move |window, cx| {
            spoken(&ClickEvent::default(), window, cx);
        },
    ))
}

fn labelled(drawn: Div, button: &Button, paint: Paint, text: ButtonText) -> Div {
    let side = button.side.unwrap_or(if button.variant == Variant::Text {
        TEXT_PADDING
    } else {
        PADDING
    });
    let start = if button.icon.is_some() {
        side.min(ICON_PADDING)
    } else {
        side
    };
    // A low button keeps its height with less room above and below its line.
    let border = paint.outline.map_or(0.0, |_| 2.0);
    let padding_y = text.padding_y(button.height, border);
    let content = paint.content;
    let icon = button.icon.clone();
    drawn
        .pl(px(start))
        .pr(px(side))
        .py(px(padding_y))
        .children(icon.map(|path| glyph(path, content, Some(text.icon))))
        .child(
            div()
                .min_w_0()
                .text_center()
                .text_size(rems(text.size()))
                .line_height(rems(text.line()))
                .font_weight(text.weight)
                .text_color(content)
                .child(button.label.clone()),
        )
}

#[cfg(test)]
mod option_tests;

#[cfg(test)]
#[expect(clippy::arithmetic_side_effects, reason = "test sizes")]
mod tests {
    use super::*;
    use crate::a11y::probe;
    use crate::icon::CLOSE;
    use crate::test_support::{Count, open, press, swipe, tap, touch_tap};
    use gpui::{Context, Modifiers, MouseButton, TestAppContext, TouchPhase};

    #[test]
    fn only_quiet_icon_buttons_take_the_icon_role() {
        let c = Colors::light();
        let role: fn(&Colors) -> Hsla = |colors| colors.tertiary;
        let content = |button: Button| button.themed(role, &c).content;
        let icon = || Button::icon("close", Icon::new(CLOSE, "Close"));
        for variant in [Variant::Text, Variant::Outlined] {
            assert_eq!(content(icon().variant(variant)), c.tertiary);
            assert_eq!(content(icon().variant(variant).selected(false)), c.tertiary);
        }
        for button in [
            icon().selected(true),
            icon().disabled(true),
            icon().destructive(),
            icon().variant(Variant::Tonal),
            Button::new("save", "Save").variant(Variant::Text),
        ] {
            assert_ne!(content(button), c.tertiary);
        }
    }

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
                paint(variant, true, Some(true), false, &c),
                paint(variant, true, Some(false), false, &c),
                "{variant:?}"
            );
        }
        let grey = paint(Variant::Filled, false, None, false, &c).disabled(&c);
        assert_eq!(grey.content, c.on_surface.opacity(DISABLED_CONTENT));
    }
}
