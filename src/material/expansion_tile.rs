// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! A list tile that opens and closes what is under it.
//!
//! ```rust,ignore
//! ExpansionTile::new("documents", "Documents", "expanded", "collapsed")
//!     .expanded(self.open)
//!     .on_toggle(cx.listener(Self::toggle))
//!     .child(ListTile::new("report", "Report.pdf"));
//! ```
//!
//! Material 3 has no such component: the header is a [`ListTile`] and takes its numbers.
//! A screen reader cannot be told "expanded", so the header's name says it, in the words
//! the app gives.
//!
//! A long headline wraps. [`ExpansionTile::single_line`] cuts it with "…" instead; to show
//! all of it once open, add it with `.when(!self.open, |tile| tile.single_line())`.
//!
//! <https://m3.material.io/components/lists/specs>

use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, ElementId, SharedString, Window, div, prelude::*, px};

use super::list_tile::ListTile;
use crate::icon::{ARROW_DROP_DOWN, CHEVRON};
use crate::pressable::OnClick;

/// Room before the content, under the header.
const INDENT: f32 = 16.0;

/// A header and, when open, what belongs to it. The app owns whether it is open.
#[derive(IntoElement)]
pub struct ExpansionTile {
    header: ListTile,
    expanded: bool,
    states: (SharedString, SharedString),
    on_toggle: Option<OnClick>,
    children: Vec<AnyElement>,
}

impl ExpansionTile {
    /// A closed tile that shows `headline`; `id` is the header's. A screen reader adds
    /// `open` to the headline while the content is shown, and `closed` otherwise.
    pub fn new(
        id: impl Into<ElementId>,
        headline: impl Into<SharedString>,
        open: impl Into<SharedString>,
        closed: impl Into<SharedString>,
    ) -> Self {
        Self {
            header: ListTile::new(id, headline),
            expanded: false,
            states: (open.into(), closed.into()),
            on_toggle: None,
            children: Vec::new(),
        }
    }

    /// Text under the headline.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.header = self.header.supporting(text);
        self
    }

    /// An SVG before the headline.
    pub fn leading_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.header = self.header.leading_icon(path);
        self
    }

    /// Keep the headline on one line, ending in "…" when it is too long, instead of
    /// wrapping it. A screen reader still says all of it.
    pub fn single_line(mut self) -> Self {
        self.header = self.header.single_line();
        self
    }

    /// Whether the content is shown.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.header = self.header.disabled(disabled);
        self
    }

    /// Runs when the header is pressed. The app changes [`ExpansionTile::expanded`].
    pub fn on_toggle(
        mut self,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(on_toggle));
        self
    }

    /// Add a part of the content.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for ExpansionTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (state, chevron) = if self.expanded {
            (self.states.0, ARROW_DROP_DOWN)
        } else {
            (self.states.1, CHEVRON)
        };
        let mut header = self.header.state(state).trailing_icon(chevron);
        if let Some(on_toggle) = self.on_toggle {
            header.set_on_click(on_toggle);
        }

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .child(header)
            .when(self.expanded, |tile| {
                tile.child(
                    div()
                        .flex()
                        .flex_col()
                        .pl(px(INDENT))
                        .children(self.children),
                )
            })
    }
}

#[cfg(test)]
mod tests;
