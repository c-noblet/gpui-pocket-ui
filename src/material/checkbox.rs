// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 check box: unchecked, checked or mixed.
//!
//! ```rust,ignore
//! Checkbox::new("terms", "I agree").checked(self.agreed).on_click(toggle);
//! ```
//!
//! <https://m3.material.io/components/checkbox/specs>
//! Numbers from `CheckboxTokens` of androidx.compose.material3 (Apache-2.0):
//! <https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/CheckboxTokens.kt>

use gpui::accesskit::{Role, Toggled};
use gpui::{App, ElementId, SharedString, Window, div, prelude::*, px, transparent_black};

use super::toggle::{DISABLED_CONTENT, Toggle, toggle_methods};
use crate::icon::{CHECK, glyph};
use crate::pressable::{CONTAINER, state_layer};
use crate::theme::Theme;

const BOX: f32 = 18.0;
const BOX_RADIUS: f32 = 2.0;
const OUTLINE: f32 = 2.0;
const TICK: f32 = 16.0;
const DASH_WIDTH: f32 = 10.0;
const DASH_HEIGHT: f32 = 2.0;

/// What a check box shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CheckState {
    /// Empty.
    #[default]
    Unchecked,
    /// Ticked.
    Checked,
    /// A dash: some of what it stands for is checked.
    Mixed,
}

/// A box that is ticked or not, with its label.
#[derive(IntoElement)]
pub struct Checkbox {
    toggle: Toggle,
    state: CheckState,
}

impl Checkbox {
    /// An unchecked box.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            toggle: Toggle::new(id.into(), label.into()),
            state: CheckState::Unchecked,
        }
    }

    /// Ticked or empty.
    pub fn checked(self, checked: bool) -> Self {
        self.state(if checked {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        })
    }

    /// What it shows, mixed included.
    pub fn state(mut self, state: CheckState) -> Self {
        self.state = state;
        self
    }

    /// Draw it in the error colours. `message` says what is wrong: a screen reader hears
    /// it after the label, and the app shows it where it shows its other errors.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.toggle.error = Some(message.into());
        self
    }

    toggle_methods!();
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let disabled = self.toggle.disabled;
        let off = self.state == CheckState::Unchecked;
        let failed = self.toggle.error.is_some();
        let (fill, mark) = if disabled {
            (colors.on_surface.opacity(DISABLED_CONTENT), colors.surface)
        } else if failed {
            (colors.error, colors.on_error)
        } else {
            (colors.primary, colors.on_primary)
        };
        let outline = if disabled || failed {
            fill
        } else {
            colors.on_surface_variant
        };
        let layer = if failed {
            colors.error
        } else {
            colors.on_surface
        };
        let square = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(BOX))
            .rounded(px(BOX_RADIUS))
            .when(off, |square| {
                square.border(px(OUTLINE)).border_color(outline)
            })
            .bg(if off { transparent_black() } else { fill })
            .when(self.state == CheckState::Checked, |square| {
                square.child(glyph(CHECK.into(), mark, Some(TICK)))
            })
            .when(self.state == CheckState::Mixed, |square| {
                square.child(div().w(px(DASH_WIDTH)).h(px(DASH_HEIGHT)).bg(mark))
            });
        let indicator = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(CONTAINER))
            .when(!disabled, |area| area.child(state_layer(layer)))
            .child(square);
        let state = match self.state {
            CheckState::Unchecked => Toggled::False,
            CheckState::Checked => Toggled::True,
            CheckState::Mixed => Toggled::Mixed,
        };
        self.toggle.draw(Role::CheckBox, state, indicator, &colors)
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::material::conformance::check;
    use crate::test_support::{open, tree};

    #[gpui::test]
    fn follows_the_press_rules(cx: &mut TestAppContext) {
        let node = check(
            cx,
            "CheckBox",
            std::convert::identity,
            |id, label, off, n| {
                Checkbox::new(id, label)
                    .state(CheckState::Mixed)
                    .disabled(off)
                    .on_click(move |_, _, _| n.add())
                    .into_any_element()
            },
        );
        assert_eq!(node["toggled"], "Mixed");
    }

    #[gpui::test]
    fn an_error_is_spoken_after_the_label(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Refused);
        crate::material::conformance::node(&tree(cx), "I agree, required");
    }

    struct Refused;

    impl gpui::Render for Refused {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            Checkbox::new("terms", "I agree").error("required")
        }
    }
}
