//! What every control that can be pressed shares.

use std::rc::Rc;

use crate::theme::Colors;
use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, Div, ElementId, Hsla, MouseButton, SharedString, Stateful, Window, div,
    prelude::*, px, transparent_black,
};

use crate::a11y::{Flag, flag};

/// The smallest side of a touch target.
pub const TARGET: f32 = 48.0;
/// Width of the focus ring.
const RING: f32 = 2.0;
/// Room between the focus ring and what is drawn.
const GAP: f32 = 2.0;
/// What [`pressable`] keeps around what is drawn.
pub(crate) const INSET: f32 = RING + GAP;
/// The smallest height of what a control draws inside its target.
pub const CONTAINER: f32 = TARGET - 2.0 * INSET;
/// The group a control styles its pressed state with.
const GROUP: &str = "pressable";
/// Opacity of the layer drawn over a pressed control.
const PRESSED: f32 = 0.10;

/// The radius of a focus ring concentric with a drawn corner of `radius`.
pub(crate) fn ring_radius(radius: f32) -> f32 {
    radius + INSET
}

/// A click handler. `cx.listener(..)` makes one.
pub type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The target of a control: role, label, 48 dp, focus ring, keyboard and disabled.
///
/// `on_click` runs on release, by touch, enter, space or a screen reader. A scroll
/// that starts here does not run it. Add what the control draws as a child, and
/// `aria_toggled` or `aria_selected` when it has a state.
pub fn pressable(
    id: impl Into<ElementId>,
    role: Role,
    label: impl Into<SharedString>,
    disabled: bool,
    ring: Hsla,
    on_click: Option<OnClick>,
) -> Stateful<Div> {
    let id = id.into();
    let selector = id.clone();
    let base = div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .role(role)
        .aria_label(label)
        .group(GROUP)
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(TARGET))
        .min_h(px(TARGET))
        .max_w_full()
        .p(px(GAP))
        .border(px(RING))
        .border_color(transparent_black())
        .rounded_full()
        // A tap on a control leaves the focus, and the keyboard, where they are.
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default());

    if disabled {
        return flag(base, Flag::Disabled);
    }

    base.tab_index(0)
        .focus_visible(move |style| style.border_color(ring))
        .when_some(on_click, |element, on_click| {
            element.on_click(move |event, window, cx| on_click(event, window, cx))
        })
}

/// The layer that shows a press. Put it first in what the control draws, which
/// must be `relative()`; `content` is the colour of the text or icon on it.
pub fn state_layer(content: Hsla) -> Stateful<Div> {
    div()
        .id("state-layer")
        .absolute()
        .inset_0()
        .rounded_full()
        .group_active(GROUP, move |style| style.bg(content.opacity(PRESSED)))
}

/// A line of 1 dp around a container, which must be `relative` and take it as its last
/// child: it is then drawn over the press layers and moves nothing.
pub(crate) fn border(
    role: Option<fn(&Colors) -> Hsla>,
    radius: f32,
    colors: &Colors,
) -> Option<Div> {
    let color = role?(colors);
    let edge = div().absolute().inset_0().rounded(px(radius));
    Some(edge.border_1().border_color(color))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Shapes;

    #[test]
    fn the_ring_is_concentric() {
        assert_eq!(ring_radius(12.0), 16.0);
        assert_eq!(ring_radius(0.0), 4.0);
        assert!(ring_radius(Shapes::FULL) >= Shapes::FULL);
    }
}
