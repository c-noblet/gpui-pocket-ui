//! The selection handles and the copy bar, drawn above the screen.
// Geometry in floats, which cannot overflow.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, Entity, Hsla, MouseButton, Pixels, Point,
    Window, div, point, prelude::*, px, size,
};

use super::Markdown;
use super::gestures::Handle;
use crate::material::button::{Button, Variant};
use crate::material::text_field::overlay::{KNOB, inside};
use crate::pressable::TARGET;
use crate::theme::{Colors, Theme};

/// Room between the bar and the selection or the edge of the screen.
const GAP: f32 = 8.0;
/// Corner of the bar.
const BAR_RADIUS: f32 = 8.0;

pub(super) struct Overlay {
    markdown: Entity<Markdown>,
}

impl Overlay {
    pub(super) fn new(markdown: Entity<Markdown>) -> Self {
        Self { markdown }
    }

    fn bar(&self, markdown: &Markdown, colors: &Colors) -> AnyElement {
        let copy = self.markdown.clone();
        let all = self.markdown.clone();
        div()
            .id("markdown-bar")
            .occlude()
            // A press here must neither drop the selection nor take the focus.
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .flex()
            .flex_wrap()
            .rounded(px(BAR_RADIUS))
            .border_1()
            .border_color(colors.outline_variant)
            .bg(colors.surface_container)
            .shadow_md()
            .child(
                Button::new("markdown-copy", markdown.labels.copy.clone())
                    .variant(Variant::Text)
                    .on_click(move |_, _, cx| copy.update(cx, |m, cx| m.copy(cx))),
            )
            .child(
                Button::new("markdown-select-all", markdown.labels.select_all.clone())
                    .variant(Variant::Text)
                    .on_click(move |_, _, cx| all.update(cx, |m, cx| m.select_all(cx))),
            )
            .into_any_element()
    }

    /// Above the selection, else below it and its handles, else at the top of the screen.
    fn bar_place(
        markdown: &Markdown,
        bar: gpui::Size<Pixels>,
        visible: Bounds<Pixels>,
    ) -> Point<Pixels> {
        let selection = markdown.selection;
        let start = selection.and_then(|s| markdown.caret(s.start()));
        let end = selection.and_then(|s| markdown.caret(s.end()));
        let middle = match (start, end) {
            (Some((a, _)), Some((b, _))) if a.y == b.y => (a.x + b.x) / 2.0,
            _ => visible.center().x,
        };
        let above = start.map(|(at, _)| at.y - px(GAP) - bar.height);
        let below = end.map(|(at, line)| at.y + line + px(TARGET));
        let y = match (above, below) {
            (Some(y), _) if y >= visible.top() => y,
            (_, Some(y)) if y + bar.height <= visible.bottom() => y,
            _ => visible.top(),
        };
        inside(point(middle - bar.width / 2.0, y), bar, visible)
    }

    fn handle(handle: Handle, color: Hsla) -> AnyElement {
        let at = handle.knob.origin - handle.bounds.origin;
        div()
            .occlude()
            .relative()
            .size(px(TARGET))
            .child(
                div()
                    .absolute()
                    .left(at.x)
                    .top(at.y)
                    .size(px(KNOB))
                    .rounded_full()
                    .bg(color),
            )
            .into_any_element()
    }
}

impl Element for Overlay {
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
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        let style = gpui::Style {
            position: gpui::Position::Absolute,
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        // The text was painted before this deferred pass, so its positions are current.
        let visible = window.fully_visible_bounds().dilate(px(-GAP));
        let colors = Theme::colors(window, cx);
        let markdown = self.markdown.read(cx);
        let places = markdown.place_handles(visible);
        // Nothing to hang the bar on when the selection is scrolled away.
        let shown = markdown.bar && places.iter().any(Option::is_some);
        let bar = shown.then(|| self.bar(markdown, &colors));

        let mut drawn = Vec::new();
        for place in places.into_iter().flatten() {
            let mut handle = Self::handle(place, colors.primary);
            let room = place.bounds.size.map(AvailableSpace::Definite);
            handle.prepaint_as_root(place.bounds.origin, room, window, cx);
            drawn.push(handle);
        }
        if let Some(mut bar) = bar {
            let room = size(
                AvailableSpace::Definite(visible.size.width),
                AvailableSpace::MinContent,
            );
            let measured = bar.layout_as_root(room, window, cx);
            let origin = Self::bar_place(self.markdown.read(cx), measured, visible);
            bar.prepaint_at(origin, window, cx);
            drawn.push(bar);
        }
        self.markdown
            .update(cx, |drawn_in, _| drawn_in.handles_shown = places);
        drawn
    }

    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        drawn: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for element in drawn {
            element.paint(window, cx);
        }
    }
}
