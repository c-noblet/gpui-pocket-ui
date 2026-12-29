// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 switch.
//!
//! ```rust,ignore
//! Switch::new("sync", "Sync").on(self.sync).on_click(toggle);
//! ```
//!
//! <https://m3.material.io/components/switch/specs>
//! Numbers from `SwitchTokens` of androidx.compose.material3 (Apache-2.0):
//! <https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SwitchTokens.kt>

use gpui::accesskit::{Role, Toggled};
use gpui::{App, ElementId, Hsla, SharedString, Window, div, prelude::*, px};

use super::toggle::{DISABLED_CONTENT, DISABLED_FILL, Toggle, toggle_methods};
use crate::icon::glyph;
use crate::pressable::state_layer;
use crate::theme::{Colors, Theme};

const TRACK_WIDTH: f32 = 52.0;
const TRACK_HEIGHT: f32 = 32.0;
const OUTLINE: f32 = 2.0;
const HANDLE_ON: f32 = 24.0;
const HANDLE_OFF: f32 = 16.0;
const ICON: f32 = 16.0;

/// A setting that is on or off, with its label.
#[derive(IntoElement)]
pub struct Switch {
    toggle: Toggle,
    on: bool,
    on_icon: Option<SharedString>,
    off_icon: Option<SharedString>,
}

impl Switch {
    /// A switch that is off.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            toggle: Toggle::new(id.into(), label.into()),
            on: false,
            on_icon: None,
            off_icon: None,
        }
    }

    /// Whether it is on.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// An SVG drawn in the handle while it is on. The state is spoken, not the icon.
    pub fn on_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.on_icon = Some(path.into());
        self
    }

    /// An SVG drawn in the handle while it is off, which makes that handle as large as
    /// the other.
    pub fn off_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.off_icon = Some(path.into());
        self
    }

    toggle_methods!();
}

/// Fill and outline of the track, and the colour of the handle.
fn paint(on: bool, disabled: bool, c: &Colors) -> (Hsla, Hsla, Hsla) {
    match (on, disabled) {
        (true, false) => (c.primary, c.primary, c.on_primary),
        (false, false) => (c.surface_container_highest, c.outline, c.outline),
        (true, true) => {
            let track = c.on_surface.opacity(DISABLED_FILL);
            (track, track, c.surface)
        }
        (false, true) => (
            c.surface_container_highest.opacity(DISABLED_FILL),
            c.on_surface.opacity(DISABLED_FILL),
            c.on_surface.opacity(DISABLED_CONTENT),
        ),
    }
}

/// The colour of the icon in the handle.
fn icon_paint(on: bool, disabled: bool, c: &Colors) -> Hsla {
    match (on, disabled) {
        (true, false) => c.on_primary_container,
        (false, false) => c.surface_container_highest,
        (true, true) => c.on_surface.opacity(DISABLED_CONTENT),
        (false, true) => c.surface_container_highest.opacity(DISABLED_CONTENT),
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let disabled = self.toggle.disabled;
        let (track, outline, handle) = paint(self.on, disabled, &colors);
        let icon = if self.on { self.on_icon } else { self.off_icon };
        let side = if self.on || icon.is_some() {
            HANDLE_ON
        } else {
            HANDLE_OFF
        };
        let ink = icon_paint(self.on, disabled, &colors);
        let indicator = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .when(self.on, |element| element.justify_end())
            .w(px(TRACK_WIDTH))
            .h(px(TRACK_HEIGHT))
            // The handle keeps the same distance to the edge on both sides.
            .px(px((TRACK_HEIGHT - side) / 2.0 - OUTLINE))
            .rounded_full()
            .bg(track)
            .border(px(OUTLINE))
            .border_color(outline)
            .when(!disabled, |track| {
                track.child(state_layer(colors.on_surface))
            })
            .child(
                div()
                    .debug_selector(|| "switch-handle".into())
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(side))
                    .rounded_full()
                    .bg(handle)
                    .children(icon.map(|path| glyph(path, ink, Some(ICON)))),
            );
        let state = if self.on {
            Toggled::True
        } else {
            Toggled::False
        };
        self.toggle.draw(Role::Switch, state, indicator, &colors)
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::material::conformance::check;

    #[gpui::test]
    fn follows_the_press_rules(cx: &mut TestAppContext) {
        let node = check(cx, "Switch", std::convert::identity, |id, label, off, n| {
            Switch::new(id, label)
                .on(true)
                .disabled(off)
                .on_click(move |_, _, _| n.add())
                .into_any_element()
        });
        assert_eq!(node["toggled"], "True");
    }

    struct Iconed;

    impl gpui::Render for Iconed {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            Switch::new("wifi", "Wi-Fi").off_icon(crate::icon::CLOSE)
        }
    }

    #[gpui::test]
    fn a_handle_with_an_icon_is_the_large_one(cx: &mut TestAppContext) {
        let (_, cx) = crate::test_support::open(cx, |_, _| Iconed);
        let handle = cx.debug_bounds("switch-handle").unwrap();
        assert_eq!(handle.size.width, px(HANDLE_ON));
    }
}
