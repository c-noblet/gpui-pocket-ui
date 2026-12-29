//! One run of text: it records where it was painted, for the selection, and lays a focusable
//! box over each link.
// Geometry in floats, which cannot overflow.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use std::ops::Range;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, Entity, Hsla, MouseButton, Pixels,
    SharedString, StyledText, TextLayout, Window, div, point, prelude::*, px, transparent_black,
};

use super::{Drawn, Markdown, OpenLink};

pub(super) struct LinkBox {
    pub(super) index: usize,
    pub(super) range: Range<usize>,
    pub(super) url: SharedString,
    pub(super) label: SharedString,
}

pub(super) struct Leaf {
    pub(super) markdown: Entity<Markdown>,
    pub(super) key: (usize, usize),
    pub(super) text: StyledText,
    pub(super) links: Vec<LinkBox>,
    pub(super) open: OpenLink,
    pub(super) ring: Hsla,
}

/// The stretch of `range` on each line it covers.
pub(super) fn line_boxes(layout: &TextLayout, range: &Range<usize>) -> Vec<Bounds<Pixels>> {
    let (Some(start), Some(end)) = (
        layout.position_for_index(range.start),
        layout.position_for_index(range.end),
    ) else {
        return Vec::new();
    };
    let height = layout.line_height();
    let whole = layout.bounds();
    let row = |x: Pixels, y: Pixels, to: Pixels| {
        Bounds::from_corners(point(x, y), point(to.max(x), y + height))
    };
    if start.y >= end.y {
        return vec![row(start.x, start.y, end.x)];
    }
    let mut rows = vec![row(start.x, start.y, whole.right())];
    let mut y = start.y + height;
    while y < end.y {
        rows.push(row(whole.left(), y, whole.right()));
        y += height;
    }
    rows.push(row(whole.left(), end.y, end.x));
    rows
}

impl Leaf {
    fn link_box(&self, link: &LinkBox, line: usize, area: Bounds<Pixels>) -> AnyElement {
        let (open, url, ring) = (self.open.clone(), link.url.clone(), self.ring);
        let selector = format!("link-{}-{}-{line}", self.key.0, link.index);
        div()
            .id(("link", link.index * 64 + line))
            .debug_selector(move || selector.clone())
            .w(area.size.width)
            .h(area.size.height)
            .cursor_pointer()
            // One node and one tab stop for a link that wraps.
            .when(line == 0, |first| {
                first
                    .role(Role::Link)
                    .aria_label(link.label.clone())
                    .tab_index(0)
                    .border_1()
                    .border_color(transparent_black())
                    .rounded(px(2.0))
                    .focus_visible(move |style| style.border_color(ring))
            })
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(move |_, window, cx| open(&url, window, cx))
            .into_any_element()
    }
}

impl Element for Leaf {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&gpui::GlobalElementId>,
        inspector: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        self.text.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&gpui::GlobalElementId>,
        inspector: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        self.text.prepaint(id, inspector, bounds, state, window, cx);
        let layout = self.text.layout().clone();
        let clip = window.content_mask().bounds;
        let mut boxes = Vec::new();
        for link in &self.links {
            for (line, area) in line_boxes(&layout, &link.range).into_iter().enumerate() {
                let mut element = self.link_box(link, line, area);
                let room = area.size.map(AvailableSpace::Definite);
                element.prepaint_as_root(area.origin, room, window, cx);
                boxes.push(element);
            }
        }
        let key = self.key;
        self.markdown.update(cx, |markdown, _| {
            markdown.drawn.insert(key, Drawn { layout, clip });
        });
        boxes
    }

    fn paint(
        &mut self,
        id: Option<&gpui::GlobalElementId>,
        inspector: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        boxes: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text
            .paint(id, inspector, bounds, state, &mut (), window, cx);
        for element in boxes {
            element.paint(window, cx);
        }
    }
}
