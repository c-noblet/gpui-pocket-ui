//! A full width row that is pressed: a menu item, a choice of a dialog, a destination of a
//! drawer, a suggestion of a search.

use gpui::accesskit::Role;
use gpui::{
    Div, ElementId, Hsla, SharedString, Stateful, div, prelude::*, px, rems, transparent_black,
};

use crate::icon::glyph;
use crate::pressable::{OnClick, pressable, state_layer};

/// What `pressable` keeps around what is drawn: its gap and its focus ring.
const INSET: f32 = 4.0;
/// Room above and below a label that wraps.
const PADDING_Y: f32 = 8.0;
/// Side of an icon.
const ICON: f32 = 24.0;

/// The measures and colours of one kind of row, in dp unless said otherwise.
pub(crate) struct Look {
    pub(crate) radius: f32,
    pub(crate) height: f32,
    pub(crate) start: f32,
    pub(crate) end: f32,
    pub(crate) gap: f32,
    /// Size and line of the label, in rems.
    pub(crate) text: (f32, f32),
    pub(crate) label: Hsla,
    pub(crate) icons: Hsla,
    /// The text at the end.
    pub(crate) trailing: Hsla,
    pub(crate) fill: Option<Hsla>,
    pub(crate) ring: Hsla,
}

/// What one row shows.
#[derive(Default)]
pub(crate) struct Row {
    pub(crate) label: SharedString,
    pub(crate) icon: Option<SharedString>,
    /// Text at the end, spoken after the label.
    pub(crate) trailing: Option<SharedString>,
    /// A badge at the end and its text, spoken after the label.
    pub(crate) badge: Option<(SharedString, Box<Div>)>,
    /// An icon at the end, not spoken.
    pub(crate) end_icon: Option<SharedString>,
    /// Said after the label and shown nowhere, such as "expanded".
    pub(crate) state: Option<SharedString>,
    pub(crate) disabled: bool,
    pub(crate) on_click: Option<OnClick>,
}

impl Row {
    /// A row that shows `label`.
    pub(crate) fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    /// The pressable row. The caller adds its state.
    pub(crate) fn draw(self, id: ElementId, role: Role, look: &Look) -> Stateful<Div> {
        let spoken: SharedString = match self
            .trailing
            .as_ref()
            .or(self.badge.as_ref().map(|(text, _)| text))
        {
            Some(end) => format!("{}, {end}", self.label).into(),
            None => self.label.clone(),
        };
        let spoken: SharedString = match &self.state {
            Some(state) => format!("{spoken}, {state}").into(),
            None => spoken,
        };
        // An empty path keeps the room of an icon, so that labels stay aligned.
        let icon = |path: SharedString| {
            if path.is_empty() {
                div().flex_none().size(px(ICON)).into_any_element()
            } else {
                glyph(path, look.icons, Some(ICON)).into_any_element()
            }
        };
        let drawn = div()
            .relative()
            .flex()
            .items_center()
            .gap(px(look.gap))
            .w_full()
            .min_h(px(look.height - 2.0 * INSET))
            .pl(px(look.start - INSET))
            .pr(px(look.end - INSET))
            .py(px(PADDING_Y))
            .rounded(px(look.radius))
            .bg(look.fill.unwrap_or_else(transparent_black))
            .text_size(rems(look.text.0))
            .line_height(rems(look.text.1))
            .text_color(look.label)
            .when(!self.disabled, |element| {
                element.child(state_layer(look.label).rounded(px(look.radius)))
            })
            .children(self.icon.map(icon))
            .child(div().flex_1().min_w_0().child(self.label))
            .children(
                self.trailing
                    .map(|text| div().flex_none().text_color(look.trailing).child(text)),
            )
            .children(self.badge.map(|(_, badge)| *badge))
            .children(self.end_icon.map(icon));

        pressable(id, role, spoken, self.disabled, look.ring, self.on_click)
            .flex_none()
            .w_full()
            .rounded(px(look.radius))
            .child(drawn)
    }
}
