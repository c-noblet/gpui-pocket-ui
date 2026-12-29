//! What the check box, the radio button and the switch share: a drawn indicator
//! and its label, pressed as one.

use gpui::accesskit::{Role, Toggled};
use gpui::{ElementId, Hsla, SharedString, Stateful, div, prelude::*, px, rems};

use crate::pressable::{OnClick, pressable};
use crate::theme::Colors;

const GAP: f32 = 8.0;
const RADIUS: f32 = 8.0;
const LABEL_SIZE: f32 = 1.0;
const LABEL_LINE: f32 = 1.5;
/// Opacity of disabled content.
pub(super) const DISABLED_CONTENT: f32 = 0.38;
/// Opacity of a disabled fill or outline.
pub(super) const DISABLED_FILL: f32 = 0.12;

/// One toggle, as far as its indicator does not differ.
pub(super) struct Toggle {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) label_hidden: bool,
    /// What is wrong with it, added to what a screen reader is given.
    pub(super) error: Option<SharedString>,
    pub(super) disabled: bool,
    pub(super) on_click: Option<OnClick>,
}

impl Toggle {
    pub(super) fn new(id: ElementId, label: SharedString) -> Self {
        Self {
            id,
            label,
            label_hidden: false,
            error: None,
            disabled: false,
            on_click: None,
        }
    }

    pub(super) fn draw(
        self,
        role: Role,
        state: Toggled,
        indicator: impl IntoElement,
        colors: &Colors,
    ) -> Stateful<gpui::Div> {
        let text: Hsla = if self.disabled {
            colors.on_surface.opacity(DISABLED_CONTENT)
        } else {
            colors.on_surface
        };
        let label = (!self.label_hidden).then(|| {
            div()
                .min_w_0()
                .text_color(text)
                .text_size(rems(LABEL_SIZE))
                .line_height(rems(LABEL_LINE))
                .child(self.label.clone())
        });
        let has_label = label.is_some();
        let spoken = match &self.error {
            Some(error) => format!("{}, {error}", self.label).into(),
            None => self.label,
        };
        pressable(
            self.id,
            role,
            spoken,
            self.disabled,
            colors.primary,
            self.on_click,
        )
        // In a column that stretches it, the indicators line up on the left.
        .when(has_label, |toggle| toggle.justify_start())
        .rounded(px(RADIUS))
        .aria_toggled(state)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(GAP))
                .min_w_0()
                .child(indicator)
                .children(label),
        )
    }
}

/// The builders the three share.
macro_rules! toggle_methods {
    () => {
        /// Keep the label for screen readers only, when the row around it
        /// already shows it.
        pub fn label_hidden(mut self) -> Self {
            self.toggle.label_hidden = true;
            self
        }

        /// Shown greyed, and neither pressed nor focused.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.toggle.disabled = disabled;
            self
        }

        /// Runs on release, by touch, enter, space or a screen reader. The app
        /// changes the state.
        pub fn on_click(
            mut self,
            on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
        ) -> Self {
            self.toggle.on_click = Some(std::rc::Rc::new(on_click));
            self
        }
    };
}
pub(super) use toggle_methods;
