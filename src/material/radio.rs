// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 radio button, alone or in a group.
//!
//! ```rust,ignore
//! RadioGroup::new("plan", "Plan")
//!     .option("Personal")
//!     .option("Business")
//!     .selected(Some(self.plan))
//!     .on_select(cx.listener(|this, index, _, cx| this.set_plan(*index, cx)));
//! ```
//!
//! <https://m3.material.io/components/radio-button/specs>
//! Numbers from `RadioButtonTokens` of androidx.compose.material3 (Apache-2.0):
//! <https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/RadioButtonTokens.kt>

use std::rc::Rc;

use gpui::accesskit::{Role, Toggled};
use gpui::{App, ElementId, SharedString, Window, div, prelude::*, px};

use super::toggle::{DISABLED_CONTENT, Toggle, toggle_methods};
use crate::pressable::{CONTAINER, state_layer};
use crate::theme::Theme;

const CIRCLE: f32 = 20.0;
const OUTLINE: f32 = 2.0;
const DOT: f32 = 10.0;

/// Runs with the index of the option that was chosen. `cx.listener` makes one.
type OnSelect = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// One choice among several, with its label.
#[derive(IntoElement)]
pub struct Radio {
    toggle: Toggle,
    selected: bool,
}

impl Radio {
    /// A choice that is not the selected one.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            toggle: Toggle::new(id.into(), label.into()),
            selected: false,
        }
    }

    /// Whether it is the choice.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    toggle_methods!();
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let disabled = self.toggle.disabled;
        let color = if disabled {
            colors.on_surface.opacity(DISABLED_CONTENT)
        } else if self.selected {
            colors.primary
        } else {
            colors.on_surface_variant
        };
        let circle = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(CIRCLE))
            .rounded_full()
            .border(px(OUTLINE))
            .border_color(color)
            .when(self.selected, |circle| {
                circle.child(div().size(px(DOT)).rounded_full().bg(color))
            });
        let indicator = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(CONTAINER))
            .when(!disabled, |area| area.child(state_layer(colors.on_surface)))
            .child(circle);
        let state = if self.selected {
            Toggled::True
        } else {
            Toggled::False
        };
        self.toggle
            .draw(Role::RadioButton, state, indicator, &colors)
    }
}

/// Radio buttons of which at most one is chosen.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: SharedString,
    label: SharedString,
    options: Vec<SharedString>,
    selected: Option<usize>,
    disabled: bool,
    on_select: Option<OnSelect>,
}

impl RadioGroup {
    /// `label` names the group for screen readers. The option at index `i` has
    /// the id `{id}-{i}`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: Vec::new(),
            selected: None,
            disabled: false,
            on_select: None,
        }
    }

    /// Add a choice.
    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(label.into());
        self
    }

    /// The index of the choice.
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// Every choice greyed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs on release with the index. The app changes what is selected.
    pub fn on_select(
        mut self,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let options = self.options.into_iter().enumerate().map(|(index, label)| {
            let id = ElementId::Name(format!("{}-{index}", self.id).into());
            let radio = Radio::new(id, label)
                .selected(self.selected == Some(index))
                .disabled(self.disabled);
            match self.on_select.clone() {
                Some(select) => radio.on_click(move |_, window, cx| select(&index, window, cx)),
                None => radio,
            }
        });
        div()
            .id(ElementId::Name(self.id.clone()))
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .items_start()
            .children(options.collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::material::conformance::{check, node};
    use crate::test_support::{open, tap, tree};

    #[gpui::test]
    fn follows_the_press_rules(cx: &mut TestAppContext) {
        let node = check(
            cx,
            "RadioButton",
            std::convert::identity,
            |id, label, off, n| {
                Radio::new(id, label)
                    .selected(true)
                    .disabled(off)
                    .on_click(move |_, _, _| n.add())
                    .into_any_element()
            },
        );
        assert_eq!(node["toggled"], "True");
    }

    struct Group(Option<usize>);

    impl Render for Group {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            RadioGroup::new("plan", "Plan")
                .option("Personal")
                .option("Business")
                .selected(self.0)
                .on_select(cx.listener(|this, index, _, cx| {
                    this.0 = Some(*index);
                    cx.notify();
                }))
        }
    }

    #[gpui::test]
    fn the_group_reports_the_choice(cx: &mut TestAppContext) {
        let (group, cx) = open(cx, |_, _| Group(None));

        tap(cx, "plan-1");

        group.read_with(cx, |group, _| assert_eq!(group.0, Some(1)));
        let nodes = tree(cx);
        assert_eq!(node(&nodes, "Plan")["role"], "RadioGroup");
        assert_eq!(node(&nodes, "Personal")["toggled"], "False");
        assert_eq!(node(&nodes, "Business")["toggled"], "True");
    }
}
