//! Lines of text that also hold what a run of text cannot: a reading above a group (ruby) and a
//! drawing on the baseline (a formula). Breaks are the Unicode ones, never inside such a group.
// Geometry in floats and byte offsets inside one bounded text.
#![allow(
    clippy::arithmetic_side_effects,
    reason = "pixel and offset arithmetic"
)]

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, Pixels, Point, ShapedLine, SharedString, Style, TextAlign, TextRun, Window, point,
    px, size,
};
use icu_segmenter::{LineSegmenter, LineSegmenterBorrowed};
use unicode_segmentation::UnicodeSegmentation;

#[cfg(any(feature = "math", feature = "mermaid"))]
use super::drawing::Drawing;
#[cfg(any(feature = "math", feature = "mermaid"))]
use gpui::fill;

/// The size of a reading against its base.
pub(crate) const READING_SIZE: f32 = 0.5;
/// The line of a reading, against the size of the reading.
const READING_LINE: f32 = 1.3;

/// A stretch of the text that is never cut.
#[derive(Clone)]
pub(crate) struct Atom {
    pub(crate) range: Range<usize>,
    pub(crate) kind: AtomKind,
}

/// What makes a stretch whole.
#[derive(Clone)]
pub(crate) enum AtomKind {
    /// The reading above it.
    Ruby(SharedString),
    /// What is drawn in place of it.
    #[cfg(any(feature = "math", feature = "mermaid"))]
    Drawing(Rc<Drawing>),
}

/// What is laid out: the text, its styles and its whole groups, in order.
#[derive(Clone)]
pub(crate) struct Content {
    pub(crate) text: SharedString,
    /// Cover the text.
    pub(crate) runs: Vec<TextRun>,
    pub(crate) atoms: Vec<Atom>,
    pub(crate) font_size: Pixels,
    pub(crate) line_height: Pixels,
    pub(crate) align: TextAlign,
    /// The color of the readings.
    pub(crate) reading: Hsla,
}

enum Shape {
    Text(Box<ShapedLine>),
    Ruby(Box<(ShapedLine, ShapedLine)>),
    /// And how much it was shrunk to fit a line.
    #[cfg(any(feature = "math", feature = "mermaid"))]
    Drawing(Rc<Drawing>, f32),
}

struct Part {
    range: Range<usize>,
    shape: Shape,
    width: Pixels,
    /// From the left of its line.
    x: Pixels,
}

struct Line {
    /// Its stretch of the text; the next one starts at or after its end.
    range: Range<usize>,
    parts: Vec<Part>,
    top: Pixels,
    height: Pixels,
    /// From the top of the line.
    baseline: Pixels,
    /// From the top of the line to the top of its text box, under the readings.
    text_top: Pixels,
    left: Pixels,
    width: Pixels,
}

/// Where the text went.
#[derive(Default)]
struct Placed {
    lines: Vec<Line>,
    bounds: Bounds<Pixels>,
    line_height: Pixels,
}

/// Where a painted [`Flow`] put its text. Empty until it was laid out.
#[derive(Clone, Default)]
pub(crate) struct FlowLayout(Rc<RefCell<Placed>>);

struct Shaper<'a> {
    content: &'a Content,
    /// The width of a line.
    #[cfg_attr(
        not(any(feature = "math", feature = "mermaid")),
        expect(dead_code, reason = "only drawings shrink")
    )]
    room: Pixels,
    window: &'a Window,
}

impl Shaper<'_> {
    /// The runs of `range`.
    fn runs(&self, range: &Range<usize>) -> Vec<TextRun> {
        let mut at = 0;
        let mut out = Vec::new();
        for run in &self.content.runs {
            let (from, to) = (at.max(range.start), (at + run.len).min(range.end));
            at += run.len;
            if from < to {
                let mut part = run.clone();
                part.len = to - from;
                out.push(part);
            }
        }
        out
    }

    fn line(&self, text: &str, runs: &[TextRun], font_size: Pixels) -> ShapedLine {
        let text = SharedString::from(text.replace('\n', " "));
        self.window
            .text_system()
            .shape_line(text, font_size, runs, None)
    }

    fn text(&self, range: Range<usize>) -> Part {
        let text = &self.content.text[range.clone()];
        let line = self.line(text, &self.runs(&range), self.content.font_size);
        Part {
            width: line.width,
            x: px(0.0),
            range,
            shape: Shape::Text(Box::new(line)),
        }
    }

    #[cfg(any(feature = "math", feature = "mermaid"))]
    fn drawing(&self, drawing: &Rc<Drawing>) -> (Shape, Pixels) {
        let width = drawing.extent().0;
        // Too wide for a line by itself: made smaller, but for the smallest widths asked.
        let shrunk = if width > self.room && self.room > px(0.0) {
            self.room / width
        } else {
            1.0
        };
        (Shape::Drawing(drawing.clone(), shrunk), width * shrunk)
    }

    fn atom(&self, atom: &Atom) -> Part {
        let range = atom.range.clone();
        let (shape, width) = match &atom.kind {
            #[cfg(any(feature = "math", feature = "mermaid"))]
            AtomKind::Drawing(drawing) => self.drawing(drawing),
            AtomKind::Ruby(reading) => {
                let runs = self.runs(&range);
                let base = self.line(
                    &self.content.text[range.clone()],
                    &runs,
                    self.content.font_size,
                );
                let small = runs.first().map(|run| TextRun {
                    len: reading.len(),
                    color: self.content.reading,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                    ..run.clone()
                });
                let size = self.content.font_size * READING_SIZE;
                let reading = self.line(reading, small.as_slice(), size);
                let width = base.width.max(reading.width);
                (Shape::Ruby(Box::new((base, reading))), width)
            }
        };
        Part {
            range,
            shape,
            width,
            x: px(0.0),
        }
    }

    /// The parts of one stretch between two breaks.
    fn segment(&self, range: Range<usize>) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut at = range.start;
        let atoms = self.content.atoms.iter();
        for atom in atoms.filter(|a| range.contains(&a.range.start)) {
            if at < atom.range.start {
                parts.push(self.text(at..atom.range.start));
            }
            parts.push(self.atom(atom));
            at = atom.range.end;
        }
        if at < range.end {
            parts.push(self.text(at..range.end));
        }
        parts
    }

    /// Shrink the drawing of a stretch wider than a line, so that what touches it (a full stop)
    /// stays with it.
    #[cfg(any(feature = "math", feature = "mermaid"))]
    fn tighten(&self, parts: Vec<Part>, range: Range<usize>) -> Vec<Part> {
        let wide = inked(&parts, &self.content.text);
        let drawn = parts
            .iter()
            .filter(|part| matches!(part.shape, Shape::Drawing(..)))
            .fold(px(0.0), |sum, part| sum + part.width);
        let room = self.room - (wide - drawn);
        if wide <= self.room || room <= self.room / 2.0 {
            return parts;
        }
        Shaper { room, ..*self }.segment(range)
    }

    /// A stretch wider than a line, cut between characters; groups stay whole.
    fn split(&self, parts: Vec<Part>, room: Pixels) -> Vec<Vec<Part>> {
        let mut pieces = Vec::new();
        for part in parts {
            if !matches!(part.shape, Shape::Text(_)) || part.width <= room {
                pieces.push(vec![part]);
                continue;
            }
            let start = part.range.start;
            let mut from = start;
            let whole = &self.content.text[part.range.clone()];
            let Shape::Text(line) = &part.shape else {
                continue;
            };
            for (at, grapheme) in whole.grapheme_indices(true) {
                let end = start + at + grapheme.len();
                let wide = line.x_for_index(end - start) - line.x_for_index(from - start);
                if wide > room && start + at > from {
                    pieces.push(vec![self.text(from..start + at)]);
                    from = start + at;
                }
            }
            pieces.push(vec![self.text(from..part.range.end)]);
        }
        pieces
    }
}

/// Where a line may end. Without the `word-dictionaries` feature, Thai, Khmer, Lao and Burmese
/// have no such place between two spaces.
fn line_segmenter() -> LineSegmenterBorrowed<'static> {
    let options = Default::default();
    #[cfg(feature = "word-dictionaries")]
    return LineSegmenter::new_auto(options);
    #[cfg(not(feature = "word-dictionaries"))]
    return LineSegmenter::new_for_non_complex_scripts(options);
}

/// The places where a line may end, the end of the text last, and whether it must.
fn breaks(content: &Content) -> Vec<(usize, bool)> {
    let text: &str = &content.text;
    let segmenter = line_segmenter();
    let inside = |at: usize| {
        content
            .atoms
            .iter()
            .any(|atom| atom.range.start < at && at < atom.range.end)
    };
    segmenter
        .segment_str(text)
        .filter(|at| *at > 0 && !inside(*at))
        .map(|at| (at, text[..at].ends_with('\n')))
        .collect()
}

/// Width of a stretch without the blanks at its end, which may hang past the line.
fn inked(parts: &[Part], text: &str) -> Pixels {
    let mut width = parts.iter().fold(px(0.0), |sum, part| sum + part.width);
    if let Some(Part {
        shape: Shape::Text(line),
        range,
        ..
    }) = parts.last()
    {
        let slice = &text[range.clone()];
        let kept = slice.trim_end_matches([' ', '\t', '\n']).len();
        width -= line.width - line.x_for_index(kept);
    }
    width
}

/// Fills lines no wider than `room`.
fn flow(content: &Content, room: Pixels, window: &Window) -> (Vec<Line>, Pixels) {
    let shaper = Shaper {
        content,
        room,
        window,
    };
    let mut rows: Vec<Vec<Part>> = vec![Vec::new()];
    let mut used = px(0.0);
    let mut widest = px(0.0);
    let mut from = 0;
    for (to, forced) in breaks(content) {
        let parts = shaper.segment(from..to);
        #[cfg(any(feature = "math", feature = "mermaid"))]
        let parts = shaper.tighten(parts, from..to);
        from = to;
        let wide = inked(&parts, &content.text);
        let pieces = if wide > room {
            shaper.split(parts, room)
        } else {
            vec![parts]
        };
        for piece in pieces {
            let needed = inked(&piece, &content.text);
            let filled = rows.last().is_some_and(|row| !row.is_empty());
            // Half a pixel of slack, for the rounding of the layout engine.
            if filled && used + needed > room + px(0.5) {
                rows.push(Vec::new());
                used = px(0.0);
            }
            widest = widest.max(used + needed);
            for mut part in piece {
                part.x = used;
                used += part.width;
                if let Some(last) = rows.last_mut() {
                    last.push(part);
                }
            }
        }
        if forced && to < content.text.len() {
            rows.push(Vec::new());
            used = px(0.0);
        }
    }
    (stack(content, rows, room, window), widest)
}

/// The height and depth of a line of text, or more for what it draws.
fn heights(parts: &[Part], above: Pixels, below: Pixels) -> (Pixels, Pixels) {
    #[cfg(any(feature = "math", feature = "mermaid"))]
    let (above, below) = parts.iter().fold((above, below), |(above, below), part| {
        let Shape::Drawing(drawing, shrunk) = &part.shape else {
            return (above, below);
        };
        let (_, high, low) = drawing.extent();
        (above.max(high * *shrunk), below.max(low * *shrunk))
    });
    #[cfg(not(any(feature = "math", feature = "mermaid")))]
    let _ = parts;
    (above, below)
}

/// Gives each line its height, its baseline and its place.
fn stack(content: &Content, rows: Vec<Vec<Part>>, room: Pixels, window: &Window) -> Vec<Line> {
    let shaper = Shaper {
        content,
        room,
        window,
    };
    // The ascent and descent of the font, which an empty or drawn line still needs.
    let probe = shaper.line("x", &shaper.runs(&(0..1)), content.font_size);
    let half = (content.line_height - probe.ascent - probe.descent) / 2.0;
    let above = half + probe.ascent;
    let below = content.line_height - above;
    let has_ruby = content
        .atoms
        .iter()
        .any(|atom| matches!(atom.kind, AtomKind::Ruby(_)));
    let ruby = if has_ruby {
        content.font_size * (READING_SIZE * READING_LINE)
    } else {
        px(0.0)
    };

    let mut top = px(0.0);
    let mut end = 0;
    let mut lines = Vec::with_capacity(rows.len());
    for parts in rows {
        let (ascent, descent) = heights(&parts, above + ruby, below);
        let start = parts.first().map_or(end, |p| p.range.start);
        end = parts.last().map_or(start, |p| p.range.end);
        let width = inked(&parts, &content.text);
        let spare = if room < Pixels::MAX {
            (room - width).max(px(0.0))
        } else {
            px(0.0)
        };
        let left = match content.align {
            TextAlign::Left => px(0.0),
            TextAlign::Center => spare / 2.0,
            TextAlign::Right => spare,
        };
        lines.push(Line {
            range: start..end,
            parts,
            top,
            height: ascent + descent,
            baseline: ascent,
            text_top: ascent - above,
            left,
            width,
        });
        top += ascent + descent;
    }
    lines
}

impl FlowLayout {
    fn place(&self, content: &Content, bounds: Bounds<Pixels>, window: &Window) {
        let (lines, _) = flow(content, bounds.size.width, window);
        *self.0.borrow_mut() = Placed {
            lines,
            bounds,
            line_height: content.line_height,
        };
    }

    pub(crate) fn bounds(&self) -> Bounds<Pixels> {
        self.0.borrow().bounds
    }

    /// The offset nearest to `position`; `Err` when it is outside the text.
    pub(crate) fn index_for_position(&self, position: Point<Pixels>) -> Result<usize, usize> {
        let placed = self.0.borrow();
        let local = position - placed.bounds.origin;
        if local.y < px(0.0) {
            return Err(0);
        }
        let Some(line) = placed.lines.iter().find(|l| local.y < l.top + l.height) else {
            return Err(placed.lines.last().map_or(0, |l| l.range.end));
        };
        let x = local.x - line.left;
        if x < px(0.0) {
            return Err(line.range.start);
        }
        for part in &line.parts {
            if x >= part.x + part.width {
                continue;
            }
            let within = x - part.x;
            return Ok(match &part.shape {
                Shape::Text(shaped) => part.range.start + shaped.closest_index_for_x(within),
                Shape::Ruby(_) if within * 2.0 < part.width => part.range.start,
                Shape::Ruby(_) => part.range.end,
                #[cfg(any(feature = "math", feature = "mermaid"))]
                Shape::Drawing(..) if within * 2.0 < part.width => part.range.start,
                #[cfg(any(feature = "math", feature = "mermaid"))]
                Shape::Drawing(..) => part.range.end,
            });
        }
        Err(line.range.end)
    }

    /// The top of the caret before the byte at `index`.
    pub(crate) fn position_for_index(&self, index: usize) -> Option<Point<Pixels>> {
        let placed = self.0.borrow();
        let line = placed
            .lines
            .iter()
            .rev()
            .find(|line| line.range.start <= index)?;
        let x = line.x_of(index);
        Some(placed.bounds.origin + point(line.left + x, line.top + line.text_top))
    }

    pub(crate) fn line_height(&self) -> Pixels {
        self.0.borrow().line_height
    }

    /// The stretch of `range` on each line it covers, over the text and its readings.
    pub(crate) fn boxes(&self, range: &Range<usize>) -> Vec<Bounds<Pixels>> {
        let placed = self.0.borrow();
        let covered = placed
            .lines
            .iter()
            .filter(|l| l.range.start < range.end && range.start < l.range.end);
        covered
            .map(|line| {
                let from = line.x_of(range.start.max(line.range.start));
                let to = line.x_of(range.end.min(line.range.end));
                let origin = placed.bounds.origin + point(line.left + from, line.top);
                Bounds::new(origin, size((to - from).max(px(0.0)), line.height))
            })
            .collect()
    }
}

impl Line {
    /// From the left of the line to the byte at `index`.
    fn x_of(&self, index: usize) -> Pixels {
        for part in &self.parts {
            if index >= part.range.end {
                continue;
            }
            return part.x
                + match &part.shape {
                    Shape::Text(shaped) => {
                        shaped.x_for_index(index.saturating_sub(part.range.start))
                    }
                    Shape::Ruby(_) => px(0.0),
                    #[cfg(any(feature = "math", feature = "mermaid"))]
                    Shape::Drawing(..) => px(0.0),
                };
        }
        self.width
    }

    fn paint(&self, content: &Content, origin: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let left = origin.x + self.left;
        let baseline = origin.y + self.top + self.baseline;
        let box_top = origin.y + self.top + self.text_top;
        for part in &self.parts {
            let x = left + part.x;
            // `ShapedLine::paint` centres the font in the line height it is given.
            let at = |line: &ShapedLine, from: Pixels, height: Pixels| {
                let y = baseline - line.ascent - (height - line.ascent - line.descent) / 2.0;
                point(from, y)
            };
            match &part.shape {
                Shape::Text(line) => {
                    let height = content.line_height;
                    paint_line(line, at(line, x, height), height, window, cx);
                }
                Shape::Ruby(shaped) => {
                    let (base, reading) = shaped.as_ref();
                    let height = content.line_height;
                    let inset = (part.width - base.width) / 2.0;
                    paint_line(base, at(base, x + inset, height), height, window, cx);
                    let small = content.font_size * (READING_SIZE * READING_LINE);
                    let above = point(x + (part.width - reading.width) / 2.0, box_top - small);
                    paint_line(reading, above, small, window, cx);
                }
                #[cfg(any(feature = "math", feature = "mermaid"))]
                Shape::Drawing(drawing, shrunk) => {
                    if let Some(color) = content.background_at(part.range.start) {
                        let area = size(part.width, content.line_height);
                        window.paint_quad(fill(Bounds::new(point(x, box_top), area), color));
                    }
                    drawing.paint(point(x, baseline), *shrunk, window);
                }
            }
        }
    }
}

fn paint_line(
    line: &ShapedLine,
    origin: Point<Pixels>,
    height: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    let painted = line
        .paint_background(origin, height, TextAlign::Left, None, window, cx)
        .and_then(|()| line.paint(origin, height, TextAlign::Left, None, window, cx));
    if let Err(error) = painted {
        log::warn!("text not drawn: {error}");
    }
}

#[cfg(any(feature = "math", feature = "mermaid"))]
impl Content {
    fn background_at(&self, index: usize) -> Option<Hsla> {
        let mut at = 0;
        let run = self.runs.iter().find(|run| {
            at += run.len;
            index < at
        });
        run.and_then(|run| run.background_color)
    }
}

type Build = Box<dyn FnOnce(&mut Window, &mut App) -> Content>;

/// The element that draws [`Content`], as wide as its parent gives.
pub(crate) struct Flow {
    /// Run during layout, where the text style of the parents is known.
    build: Option<Build>,
    content: Option<Rc<Content>>,
    layout: FlowLayout,
}

impl Flow {
    pub(crate) fn new(build: impl FnOnce(&mut Window, &mut App) -> Content + 'static) -> Self {
        Self {
            build: Some(Box::new(build)),
            content: None,
            layout: FlowLayout::default(),
        }
    }

    /// Where the text will be, known after `prepaint`.
    pub(crate) fn layout(&self) -> &FlowLayout {
        &self.layout
    }
}

impl Element for Flow {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        if let Some(build) = self.build.take() {
            self.content = Some(Rc::new(build(window, cx)));
        }
        let Some(content) = self.content.clone() else {
            return (window.request_layout(Style::default(), [], cx), ());
        };
        let id =
            window.request_measured_layout(Style::default(), move |known, space, window, _| {
                let room = known.width.unwrap_or(match space.width {
                    AvailableSpace::Definite(width) => width,
                    AvailableSpace::MinContent => px(0.0),
                    AvailableSpace::MaxContent => Pixels::MAX,
                });
                let (lines, widest) = flow(&content, room, window);
                let height = lines.last().map_or(px(0.0), |l| l.top + l.height);
                size(known.width.unwrap_or(widest.ceil()), height.ceil())
            });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        if let Some(content) = &self.content {
            self.layout.place(content, bounds, window);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(content) = &self.content else {
            return;
        };
        for line in &self.layout.0.borrow().lines {
            line.paint(content, bounds.origin, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::line_segmenter;

    /// The stretches a line may not be broken inside.
    fn stretches(text: &str) -> Vec<&str> {
        let ends: Vec<usize> = line_segmenter().segment_str(text).collect();
        ends.iter()
            .zip(ends.iter().skip(1))
            .map(|(from, to)| &text[*from..*to])
            .collect()
    }

    #[test]
    fn japanese_and_chinese_lines_break_between_characters() {
        assert_eq!(stretches("東京に住む"), ["東", "京", "に", "住", "む"]);
        assert_eq!(stretches("学习中文。"), ["学", "习", "中", "文。"]);
    }

    #[cfg(feature = "word-dictionaries")]
    #[test]
    fn thai_lines_break_between_words() {
        assert_eq!(stretches("ฉันชอบกินข้าว"), ["ฉัน", "ชอบ", "กิน", "ข้าว"]);
    }

    #[cfg(not(feature = "word-dictionaries"))]
    #[test]
    fn without_dictionaries_thai_lines_break_only_at_spaces() {
        assert_eq!(stretches("ฉันชอบกินข้าว"), ["ฉันชอบกินข้าว"]);
        assert_eq!(stretches("กิน ข้าว"), ["กิน ", "ข้าว"]);
    }
}
