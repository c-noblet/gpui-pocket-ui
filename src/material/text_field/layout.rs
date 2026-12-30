//! Where the text of the field is: shaping, scrolling, offsets on screen, and its drawing.
// Geometry in floats, which cannot overflow.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementInputHandler, Entity, FocusHandle, Font, Hitbox,
    HitboxBehavior, Hsla, Pixels, Point, ScrollEvent, SharedString, Size, Style, TextAlign,
    TextRun, TruncateFrom, UnderlineStyle, Window, WrappedLine, fill, point, prelude::*, px,
    relative, rems, size,
};
use unicode_segmentation::UnicodeSegmentation;

use super::gestures::listen;
use super::{HEIGHT, Kind, TextField, Variant};

/// Room kept around the text of a focused field: its box and the line under it.
pub(crate) const AROUND: f32 = 36.0;
/// Visible lines of a multi-line field before it scrolls.
const MAX_LINES: u16 = 5;
pub(super) const CARET_WIDTH: f32 = 2.0;
/// Alpha of the accent under selected text (`TextSelectionBackgroundOpacity`).
const SELECTION_ALPHA: f32 = 0.4;
const MASK: &str = "•";
/// Text size and line of the input, in rems so that they follow the text size.
const SIZE: f32 = 1.0;
const LINE: f32 = 1.5;
/// What ends a placeholder that does not fit.
const ELLIPSIS: &str = "…";
/// How far around the text a long press still takes it.
const REACH: f32 = 16.0;

/// What the text is drawn with.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ink {
    pub(super) text: Hsla,
    pub(super) placeholder: Hsla,
    pub(super) accent: Hsla,
}

/// The shaped text of the last frame. Offsets are those of the drawn text.
#[derive(Default)]
pub(super) struct Shaped {
    lines: Vec<(usize, WrappedLine)>,
    pub(super) line_height: Pixels,
}

impl Shaped {
    /// Top left of the caret at `offset`, from the start of the text.
    pub(super) fn position(&self, offset: usize) -> Point<Pixels> {
        let mut top = px(0.0);
        for (start, line) in &self.lines {
            if offset <= start + line.len() {
                let inside =
                    line.position_for_index(offset.saturating_sub(*start), self.line_height);
                let at = inside.unwrap_or_default();
                return point(at.x, at.y + top);
            }
            top += line.size(self.line_height).height;
        }
        point(px(0.0), top)
    }

    pub(super) fn offset_at(&self, position: Point<Pixels>) -> usize {
        let mut y = position.y.max(px(0.0));
        let mut end = 0;
        for (start, line) in &self.lines {
            let height = line.size(self.line_height).height;
            end = start + line.len();
            if y < height {
                let at = point(position.x, y);
                let found = line.closest_index_for_position(at, self.line_height);
                return start + found.unwrap_or_else(|nearest| nearest);
            }
            y -= height;
        }
        end
    }

    /// The text of each line as drawn.
    #[cfg(test)]
    pub(super) fn texts(&self) -> Vec<String> {
        let texts = self.lines.iter().map(|(_, line)| line.text.to_string());
        texts.collect()
    }

    /// The number of visual lines.
    #[cfg(test)]
    pub(super) fn rows(&self) -> usize {
        let rows = self
            .lines
            .iter()
            .map(|(_, line)| line.wrap_boundaries().len() + 1);
        rows.sum()
    }

    fn size(&self) -> Size<Pixels> {
        let mut total = size(px(0.0), px(0.0));
        for (_, line) in &self.lines {
            let line = line.size(self.line_height);
            total.width = total.width.max(line.width);
            total.height += line.height;
        }
        total
    }
}

/// Where the text was drawn, for touches and for the handles.
#[derive(Default)]
pub(super) struct Frame {
    /// The visible box of the text.
    pub(super) bounds: Bounds<Pixels>,
    pub(super) shaped: Shaped,
    /// What the screen around the field lets show.
    pub(super) clip: Bounds<Pixels>,
}

impl TextField {
    // What is drawn: the text, or one mark per grapheme of a secret.

    pub(super) fn drawn(&self) -> String {
        if self.is_secret() {
            MASK.repeat(self.editor.text().graphemes(true).count())
        } else {
            self.editor.text().to_owned()
        }
    }

    pub(super) fn to_drawn(&self, offset: usize) -> usize {
        if self.is_secret() {
            self.editor.text()[..offset].graphemes(true).count() * MASK.len()
        } else {
            offset
        }
    }

    pub(super) fn offset_of_drawn(&self, offset: usize) -> usize {
        if !self.is_secret() {
            return offset;
        }
        self.editor
            .text()
            .grapheme_indices(true)
            .nth(offset / MASK.len())
            .map_or(self.editor.text().len(), |(at, _)| at)
    }

    /// The text offset under a window position.
    pub(super) fn offset_at(&self, position: Point<Pixels>) -> usize {
        let mut local = position - self.frame.bounds.origin + self.scroll;
        // A low box is touched just off itself too: one line keeps the finger's column.
        if self.height < HEIGHT && self.kind != Kind::Multiline {
            local.y = px(0.0);
        }
        self.offset_of_drawn(self.frame.shaped.offset_at(local))
    }

    /// Where the caret would be drawn for a text offset, in the window.
    pub(super) fn window_position(&self, offset: usize) -> Point<Pixels> {
        self.frame.bounds.origin + self.frame.shaped.position(self.to_drawn(offset)) - self.scroll
    }

    pub(super) fn scroll_by(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta = event.delta.pixel_delta(self.frame.shaped.line_height);
        let limit = self.scroll_limit();
        let next = point(
            (self.scroll.x - delta.x).clamp(px(0.0), limit.x),
            (self.scroll.y - delta.y).clamp(px(0.0), limit.y),
        );
        // A field with nothing left to show leaves the gesture to the screen.
        if next != self.scroll {
            self.scroll = next;
            self.reveal = false;
            cx.stop_propagation();
            window.refresh();
            cx.notify();
        }
    }

    pub(super) fn scroll_limit(&self) -> Point<Pixels> {
        let content = self.frame.shaped.size();
        let room = self.frame.bounds.size;
        point(
            (content.width + px(CARET_WIDTH) - room.width).max(px(0.0)),
            (content.height - room.height).max(px(0.0)),
        )
    }

    /// Keeps the scroll inside the text, and the caret inside the box when asked or resized.
    pub(super) fn lay_out(&mut self, bounds: Bounds<Pixels>, shaped: Shaped) {
        let resized = self.frame.bounds.size != bounds.size;
        self.frame = Frame {
            bounds,
            shaped,
            clip: self.frame.clip,
        };
        if self.reveal || resized {
            let caret = self
                .frame
                .shaped
                .position(self.to_drawn(self.editor.caret()));
            let below = caret.y + self.frame.shaped.line_height - bounds.size.height;
            let beyond = caret.x + px(CARET_WIDTH) - bounds.size.width;
            self.scroll.y = self.scroll.y.max(below).min(caret.y);
            self.scroll.x = self.scroll.x.max(beyond).min(caret.x);
            self.reveal = false;
        }
        let limit = self.scroll_limit();
        self.scroll.x = self.scroll.x.clamp(px(0.0), limit.x);
        self.scroll.y = self.scroll.y.clamp(px(0.0), limit.y);
    }

    /// What shows while the field is empty.
    fn hint(&self) -> SharedString {
        if self.variant == Variant::Search {
            self.label.clone()
        } else {
            self.placeholder.clone().unwrap_or_default()
        }
    }

    /// One run for the text, three when the keyboard underlines a composition.
    fn runs(&self, text: &str, font: Font, ink: Ink) -> Vec<TextRun> {
        let empty = self.editor.text().is_empty();
        let base = TextRun {
            len: text.len(),
            font,
            color: if empty { ink.placeholder } else { ink.text },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let composed = self
            .editor
            .composing()
            .filter(|_| !empty)
            .map(|range| self.to_drawn(range.start)..self.to_drawn(range.end));
        let Some(composed) = composed else {
            return vec![base];
        };
        let underline = UnderlineStyle {
            color: Some(base.color),
            thickness: px(1.0),
            wavy: false,
        };
        let run = |len, line| TextRun {
            len,
            underline: line,
            ..base.clone()
        };
        vec![
            run(composed.start, None),
            run(composed.len(), Some(underline)),
            run(text.len() - composed.end, None),
        ]
    }

    /// The hint of a field of one line, cut to `width` and ended by [`ELLIPSIS`].
    fn one_line_hint(
        &self,
        width: Pixels,
        font: Font,
        ink: Ink,
        window: &mut Window,
    ) -> (SharedString, Vec<TextRun>) {
        // A space takes the one byte of a line break, so the runs still fit.
        let line: SharedString = self.hint().replace('\n', " ").into();
        let runs = self.runs(&line, font.clone(), ink);
        // Measured with no width: there is nothing to cut to yet.
        if width <= px(0.0) {
            return (line, runs);
        }
        let size = rems(SIZE).to_pixels(window.rem_size());
        let mut wrapper = window.text_system().line_wrapper(font, size);
        let (short, cut) = wrapper.truncate_line(line, width, ELLIPSIS, &runs, TruncateFrom::End);
        (short, cut.into_owned())
    }

    fn shape(&self, width: Pixels, font: Font, ink: Ink, window: &mut Window) -> Shaped {
        let empty = self.editor.text().is_empty();
        let wraps = self.kind == Kind::Multiline;
        let (text, runs) = if empty && !wraps {
            self.one_line_hint(width, font, ink, window)
        } else {
            let text: SharedString = if empty {
                self.hint()
            } else {
                self.drawn().into()
            };
            let runs = self.runs(&text, font, ink);
            (text, runs)
        };
        let size = rems(SIZE).to_pixels(window.rem_size());
        // Text that cannot be shaped draws nothing; the model keeps it.
        let lines = window
            .text_system()
            .shape_text(text, size, &runs, wraps.then_some(width), None)
            .unwrap_or_default();
        let mut start = 0;
        let lines = lines
            .into_iter()
            .map(|line| {
                let at = start;
                start += line.len() + 1;
                (at, line)
            })
            .collect();
        Shaped {
            lines,
            line_height: rems(LINE).to_pixels(window.rem_size()),
        }
    }

    /// The boxes under the selected text, one per visual line, in the window.
    pub(super) fn selection_boxes(&self) -> Vec<Bounds<Pixels>> {
        let selection = self.editor.selection();
        if selection.is_empty() {
            return Vec::new();
        }
        let start = self.window_position(selection.start);
        let end = self.window_position(selection.end);
        let height = self.frame.shaped.line_height;
        let row = |from: Point<Pixels>, to: Pixels| {
            Bounds::from_corners(from, point(to, from.y + height))
        };
        if start.y == end.y {
            return vec![row(start, end.x)];
        }
        let left = self.frame.bounds.left();
        let right = self.frame.bounds.right();
        let mut boxes = vec![row(start, right)];
        let mut y = start.y + height;
        while y < end.y {
            boxes.push(row(point(left, y), right));
            y += height;
        }
        boxes.push(row(point(left, end.y), end.x));
        boxes
    }
}

/// The text itself, with its selection and caret.
pub(super) struct FieldText {
    pub(super) field: Entity<TextField>,
    pub(super) ink: Ink,
}

impl Element for FieldText {
    type RequestLayoutState = Font;
    type PrepaintState = Hitbox;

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
        _: &mut App,
    ) -> (gpui::LayoutId, Font) {
        let field = self.field.clone();
        let ink = self.ink;
        // The measure below runs outside the inherited text style.
        let font = window.text_style().font();
        let measured = font.clone();
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        let layout = window.request_measured_layout(style, move |known, available, window, cx| {
            let width = known.width.unwrap_or(match available.width {
                AvailableSpace::Definite(width) => width,
                AvailableSpace::MinContent | AvailableSpace::MaxContent => px(0.0),
            });
            let field = field.read(cx);
            let shaped = field.shape(width, measured.clone(), ink, window);
            let line = shaped.line_height;
            let height = shaped.size().height;
            let wraps = field.kind == Kind::Multiline;
            let most = if wraps { MAX_LINES } else { 1 };
            size(width, height.clamp(line, line * f32::from(most)))
        });
        (layout, font)
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        font: &mut Font,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        let shaped = self
            .field
            .read(cx)
            .shape(bounds.size.width, font.clone(), self.ink, window);
        let clip = window.content_mask().bounds;
        self.field.update(cx, |field, _| {
            let focused = field.focus.is_focused(window);
            // Just focused, typed in, or cut by a keyboard that came up.
            let show = focused && (!field.focused || field.reveal || field.frame.clip != clip);
            field.focused = focused;
            field.lay_out(bounds, shaped);
            field.frame.clip = clip;
            if show {
                // A `ScrollPage` or a `gpui::list` around the field answers.
                window.request_autoscroll(bounds.dilate(px(AROUND)));
            }
        });
        // The box around the text, padding included.
        window.insert_hitbox(bounds.dilate(px(REACH)), HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Font,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let field = self.field.read(cx);
        let focus = field.focus.clone();
        if field.editable() {
            let handler = ElementInputHandler::new(bounds, self.field.clone());
            window.handle_input(&focus, handler, cx);
        }
        if !self.field.read(cx).disabled {
            listen(&self.field, hitbox.clone(), window);
        }

        let mask = gpui::ContentMask { bounds };
        window.with_content_mask(Some(mask), |window| {
            self.paint_selection(window, cx);
            let caret = self.caret(&focus, window, cx);
            self.paint_lines(bounds, window, cx);
            if let Some(caret) = caret {
                window.paint_quad(fill(caret, self.ink.accent));
            }
        });
    }
}

impl FieldText {
    fn paint_selection(&self, window: &mut Window, cx: &App) {
        let under = self.ink.accent.opacity(SELECTION_ALPHA);
        for area in self.field.read(cx).selection_boxes() {
            window.paint_quad(fill(area, under));
        }
    }

    fn caret(&self, focus: &FocusHandle, window: &Window, cx: &App) -> Option<Bounds<Pixels>> {
        let field = self.field.read(cx);
        let shown = field.editable() && field.editor.selection().is_empty();
        (shown && focus.is_focused(window)).then(|| {
            let at = field.window_position(field.editor.caret());
            Bounds::new(at, size(px(CARET_WIDTH), field.frame.shaped.line_height))
        })
    }

    fn paint_lines(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let field = self.field.read(cx);
        let origin = bounds.origin - field.scroll;
        let height = field.frame.shaped.line_height;
        // Painting needs the context mutably: take the lines out for the duration.
        let lines = self
            .field
            .update(cx, |drawn, _| std::mem::take(&mut drawn.frame.shaped.lines));
        let mut top = origin.y;
        for (_, line) in &lines {
            let at = point(origin.x, top);
            // A line that fails to paint leaves a gap; the next frame tries again.
            let _ = line.paint(at, height, TextAlign::Left, None, window, cx);
            top += line.size(height).height;
        }
        self.field
            .update(cx, |drawn, _| drawn.frame.shaped.lines = lines);
    }
}
