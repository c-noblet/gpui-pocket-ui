//! A place of the app, as the navigation bar and the navigation rail show it: an icon on a
//! pill, the label under it.

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, Div, ElementId, Hsla, SharedString, Stateful, Window, div, prelude::*, px,
    rems, transparent_black,
};

use crate::icon::glyph;
use crate::pressable::{OnClick, pressable, state_layer};
use crate::theme::Colors;

/// The pill behind the icon.
const PILL: (f32, f32) = (56.0, 32.0);
/// Room between the pill and the label.
const GAP: f32 = 4.0;
/// Corner radius of the focus ring.
const RADIUS: f32 = 12.0;
/// What `pressable` keeps around what is drawn: its gap and its focus ring.
const INSET: f32 = 4.0;
/// Label size and line, in rems so that they follow the text size.
const LABEL: (f32, f32) = (0.75, 1.0);
/// A badge: its height and least width, and its text.
const BADGE: f32 = 16.0;
const BADGE_TEXT: (f32, f32) = (0.6875, 1.0);
/// Opacity of a disabled destination's content.
const DISABLED: f32 = 0.38;

/// One destination of a [`NavigationBar`](super::navigation_bar::NavigationBar) or a
/// [`NavigationRail`](super::navigation_rail::NavigationRail).
pub struct Destination {
    id: ElementId,
    label: SharedString,
    icon: SharedString,
    badge: Option<SharedString>,
    selected: bool,
    disabled: bool,
    on_click: Option<OnClick>,
}

impl Destination {
    /// A destination that shows the SVG `icon` over `label`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into(),
            badge: None,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    /// A count on the icon. It is spoken after the label.
    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(text.into());
        self
    }

    /// Whether it is where the app is.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

    /// The pressable destination, at least `height` high.
    pub(crate) fn draw(self, height: f32, colors: &Colors) -> Stateful<Div> {
        let spoken: SharedString = match &self.badge {
            Some(badge) => format!("{}, {badge}", self.label).into(),
            None => self.label.clone(),
        };
        let (icon, label, fill) = paint(self.disabled, self.selected, colors);
        let pill = pill(self.icon, icon, fill, self.disabled)
            .children(self.badge.map(|text| badge(text, colors)));
        let drawn = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(GAP))
            .w_full()
            .min_w_0()
            .min_h(px(height - 2.0 * INSET))
            .py(px(GAP))
            .child(pill)
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_size(rems(LABEL.0))
                    .line_height(rems(LABEL.1))
                    .text_color(label)
                    .child(self.label),
            );

        pressable(
            self.id,
            Role::Tab,
            spoken,
            self.disabled,
            colors.primary,
            self.on_click,
        )
        .aria_selected(self.selected)
        .rounded(px(RADIUS))
        .child(drawn)
    }
}

/// The colours of the icon, the label and the pill.
fn paint(disabled: bool, selected: bool, colors: &Colors) -> (Hsla, Hsla, Hsla) {
    if disabled {
        let grey = colors.on_surface.opacity(DISABLED);
        (grey, grey, transparent_black())
    } else if selected {
        (
            colors.on_secondary_container,
            colors.secondary,
            colors.secondary_container,
        )
    } else {
        let other = colors.on_surface_variant;
        (other, other, transparent_black())
    }
}

fn pill(path: SharedString, icon: Hsla, fill: Hsla, disabled: bool) -> Div {
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(PILL.0))
        .h(px(PILL.1))
        .rounded_full()
        .bg(fill)
        .when(!disabled, |pill| pill.child(state_layer(icon)))
        .child(glyph(path, icon, None))
}

fn badge(text: SharedString, colors: &Colors) -> Div {
    div()
        .absolute()
        .top_0()
        .left(px(PILL.0 / 2.0))
        .flex()
        .items_center()
        .justify_center()
        .h(px(BADGE))
        .min_w(px(BADGE))
        .px(px(GAP))
        .rounded_full()
        .bg(colors.error)
        .text_color(colors.on_error)
        .text_size(rems(BADGE_TEXT.0))
        .line_height(rems(BADGE_TEXT.1))
        .whitespace_nowrap()
        .child(text)
}
