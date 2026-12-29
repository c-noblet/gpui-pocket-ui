// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! A skeleton: grey shapes where content is still loading.
//!
//! ```rust,ignore
//! Skeleton::new("mails", "Loading the mails")
//!     .row(Bone::Circle(40.0), [0.6, 0.4])
//!     .bone(Bone::Line(1.0))
//!     .bone(Bone::Block(80.0));
//! ```
//!
//! A screen reader is given one node, the label; the shapes say nothing. Nothing moves.
//!
//! Material 3 has no such component: the shapes take `surface container highest`.
//!
//! <https://m3.material.io/styles/color/roles>

use gpui::accesskit::Role;
use gpui::{App, Div, ElementId, Hsla, SharedString, Window, div, prelude::*, px, relative, rems};

use crate::theme::Theme;

/// Room between two shapes.
const GAP: f32 = 8.0;
/// Room between the shape of a row and its lines.
const ROW_GAP: f32 = 12.0;
/// Height of a line, in rems so that it follows the text size.
const LINE: f32 = 0.75;
/// Corner radius of lines and blocks.
const RADIUS: f32 = 4.0;

/// One grey shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bone {
    /// Where a picture of this diameter goes, in dp.
    Circle(f32),
    /// Where something of this height goes, in dp, as wide as the skeleton.
    Block(f32),
    /// Where a line of text goes, this part of the width, from 0 to 1.
    Line(f32),
}

enum Part {
    One(Bone),
    Row(Bone, Vec<f32>),
}

/// What is shown while content loads. It takes the width of its parent.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    label: SharedString,
    parts: Vec<Part>,
}

impl Skeleton {
    /// `label` says what is loading.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            parts: Vec::new(),
        }
    }

    /// Add a shape on a line of its own.
    pub fn bone(mut self, bone: Bone) -> Self {
        self.parts.push(Part::One(bone));
        self
    }

    /// Add a shape with lines beside it, each this part of the room left.
    pub fn row(mut self, lead: Bone, lines: impl IntoIterator<Item = f32>) -> Self {
        self.parts
            .push(Part::Row(lead, lines.into_iter().collect()));
        self
    }
}

fn shape(bone: Bone, color: Hsla) -> Div {
    let shape = div().flex_none().bg(color).rounded(px(RADIUS));
    match bone {
        Bone::Circle(diameter) => shape.size(px(diameter)).rounded_full(),
        Bone::Block(height) => shape.w_full().h(px(height)),
        Bone::Line(part) => shape.w(relative(part)).h(rems(LINE)),
    }
}

fn part(part: Part, color: Hsla) -> Div {
    match part {
        Part::One(bone) => shape(bone, color),
        Part::Row(lead, lines) => div()
            .flex()
            .items_center()
            .gap(px(ROW_GAP))
            .child(shape(lead, color))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(GAP))
                    .children(lines.into_iter().map(|w| shape(Bone::Line(w), color))),
            ),
    }
}

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = Theme::colors(window, cx).surface_container_highest;
        let selector = self.id.clone();

        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .gap(px(GAP))
            .children(self.parts.into_iter().map(|p| part(p, color)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::conformance::node;
    use crate::test_support::{open, tree};
    use gpui::{Context, Render, TestAppContext};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(240.0)).child(
                Skeleton::new("mails", "Loading the mails")
                    .row(Bone::Circle(40.0), [0.6, 0.4])
                    .bone(Bone::Line(1.0))
                    .bone(Bone::Block(80.0)),
            )
        }
    }

    #[gpui::test]
    fn it_is_one_named_node_that_grows_with_the_text(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);
        let small = cx.debug_bounds("mails").unwrap();
        assert_eq!(small.size.width, px(240.0));

        let loading = node(&tree(cx), "Loading the mails");
        assert_eq!(loading["role"], "ProgressIndicator");
        assert!(loading["numeric_value"].is_null());

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let large = cx.debug_bounds("mails").unwrap();
        assert!(large.size.height > small.size.height, "{small:?} {large:?}");
    }
}
