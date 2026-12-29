//! The selection handles and the cut, copy, paste and select all bar. Both are drawn above the
//! screen, and stay inside the part of the window that the system bars and keyboard leave free.

// Geometry in floats, which cannot overflow.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, Entity, Hsla, MouseButton, Pixels, Point,
    SharedString, Window, div, point, prelude::*, px, size,
};

use super::TextField;
use super::commands::Command;
use super::gestures::Handle;
use crate::material::button::{Button, Variant};
use crate::pressable::TARGET;
use crate::theme::{Colors, Theme};

/// Room between the bar and the selection or the edge of the screen.
const GAP: f32 = 8.0;
/// Corner of the bar.
const BAR_RADIUS: f32 = 8.0;
/// Diameter of the drawn part of a handle.
pub(super) const KNOB: f32 = 22.0;

pub(super) struct Overlay {
    field: Entity<TextField>,
}

impl Overlay {
    pub(super) fn new(field: Entity<TextField>) -> Self {
        Self { field }
    }

    /// Whether the screen around the field shows any of the selection, or of the caret.
    fn selection_shown(field: &TextField) -> bool {
        let selection = field.editor.selection();
        let top = field.window_position(selection.start).y;
        let bottom = field.window_position(selection.end).y + field.frame.shaped.line_height;
        let shown = field.frame.bounds.intersect(&field.frame.clip);
        shown.size.height > px(0.0) && top < shown.bottom() && bottom > shown.top()
    }

    /// Above the selection, else below it and its handles.
    fn bar_place(
        field: &TextField,
        bar: gpui::Size<Pixels>,
        visible: Bounds<Pixels>,
    ) -> Point<Pixels> {
        let selection = field.editor.selection();
        let start = field.window_position(selection.start);
        let end = field.window_position(selection.end);
        let line = field.frame.shaped.line_height;
        let gap = px(GAP);
        // The selection may be scrolled out of the field: keep to the field then.
        let top = start.y.max(field.frame.bounds.top());
        let bottom = (end.y + line).min(field.frame.bounds.bottom());
        let middle = if start.y == end.y {
            (start.x + end.x) / 2.0
        } else {
            field.frame.bounds.center().x
        };
        let above = top - gap - bar.height;
        let y = if above >= visible.top() {
            above
        } else {
            bottom + px(TARGET)
        };
        inside(point(middle - bar.width / 2.0, y), bar, visible)
    }

    fn button(&self, id: &'static str, name: &SharedString, command: Command) -> Button {
        let field = self.field.clone();
        Button::new(id, name.clone())
            .variant(Variant::Text)
            .on_click(move |_, window, cx| {
                field.update(cx, |target, cx| command(target, window, cx));
            })
    }

    fn bar(&self, field: &TextField, colors: &Colors) -> AnyElement {
        let labels = &field.labels;
        let selected = !field.editor.selection().is_empty();
        let readable = selected && !field.is_secret();
        let editable = field.editable();
        let all = field.editor.selection().len() == field.editor.text().len();
        div()
            .id("field-bar")
            .occlude()
            // A press here must neither move the caret nor take the focus from the field.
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
            .when(readable && editable, |bar| {
                bar.child(self.button("field-cut", &labels.cut, TextField::cut))
            })
            .when(readable, |bar| {
                bar.child(self.button("field-copy", &labels.copy, TextField::copy))
            })
            .when(editable, |bar| {
                bar.child(self.button("field-paste", &labels.paste, TextField::paste))
            })
            .when(!all, |bar| {
                bar.child(self.button(
                    "field-select-all",
                    &labels.select_all,
                    TextField::select_all,
                ))
            })
            .into_any_element()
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

/// Moves a box of `side` at `corner` inside `visible`.
pub(super) fn inside(
    corner: Point<Pixels>,
    side: gpui::Size<Pixels>,
    visible: Bounds<Pixels>,
) -> Point<Pixels> {
    point(
        corner
            .x
            .min(visible.right() - side.width)
            .max(visible.left()),
        corner
            .y
            .min(visible.bottom() - side.height)
            .max(visible.top()),
    )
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
        // The field was laid out before this deferred pass, so its text positions are current.
        let visible = window.fully_visible_bounds().dilate(px(-GAP));
        let colors = Theme::colors(window, cx);
        let field = self.field.read(cx);
        let places = field.place_handles(visible);
        let bar = (field.bar && Self::selection_shown(field)).then(|| self.bar(field, &colors));

        let mut drawn = Vec::new();
        for place in places.into_iter().flatten() {
            let mut handle = Self::handle(place, colors.primary);
            let room = place.bounds.size.map(AvailableSpace::Definite);
            handle.prepaint_as_root(place.bounds.origin, room, window, cx);
            drawn.push(handle);
        }
        let bar_bounds = bar.map(|mut bar| {
            let room = size(
                AvailableSpace::Definite(visible.size.width),
                AvailableSpace::MinContent,
            );
            let measured = bar.layout_as_root(room, window, cx);
            let origin = Self::bar_place(self.field.read(cx), measured, visible);
            bar.prepaint_at(origin, window, cx);
            drawn.push(bar);
            Bounds::new(origin, measured)
        });
        self.field.update(cx, |drawn_field, _| {
            drawn_field.handles_shown = places;
            drawn_field.bar_bounds = bar_bounds;
        });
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
