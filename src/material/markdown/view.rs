//! The blocks as elements.
// Geometry in floats and small counts, which cannot overflow.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use std::ops::Range;

use gpui::accesskit::{Action, Role};
use gpui::{
    AnyElement, App, Context, Div, Font, FontStyle, FontWeight, HighlightStyle, KeyDownEvent,
    Pixels, ScrollHandle, SharedString, Stateful, StrikethroughStyle, StyledText, TextRun,
    TextStyle, Window, div, point, prelude::*, px, relative, rems, svg, transparent_black,
};
use pulldown_cmark::Alignment;

use super::Markdown;
use super::leaf::{Body, Leaf, LinkBox};
use super::parse::{Group, GroupKind, Item, Mark, Node, Rich};
use crate::icon;
#[cfg(feature = "mermaid")]
use crate::material::diagram;
#[cfg(any(feature = "math", feature = "mermaid"))]
use crate::material::drawing::{Held, State};
use crate::material::flow::{Atom, AtomKind, Content, Flow, READING_SIZE};
#[cfg(feature = "math")]
use crate::material::formula;
use crate::theme::{Colors, Theme};

/// The longest line that stays easy to read, in rems (about 80 characters).
const MEASURE: f32 = 40.0;
/// Space between blocks, in rems.
const GAP: f32 = 0.75;
/// Column of the marker of a list item, in rems.
const MARKER: f32 = 1.5;
/// Narrowest and widest column of a table, in rems, padding excluded.
const COLUMN: (f32, f32) = (3.0, 13.0);
/// Padding on each side of a cell, in rems.
const CELL: f32 = 0.75;
const RADIUS: f32 = 8.0;
/// How far an arrow key scrolls a code block or a table.
const STEP: f32 = 64.0;

/// Size and line height in rems, and weight.
#[derive(Clone, Copy)]
struct Scale(f32, f32, FontWeight);

/// Material 3 `bodyLarge`.
const BODY: Scale = Scale(1.0, 1.5, FontWeight::NORMAL);
/// `bodyMedium`, for code and tables.
const SMALL: Scale = Scale(0.875, 1.25, FontWeight::NORMAL);

/// `headlineMedium`, `headlineSmall`, `titleLarge`, `titleMedium`, `titleSmall`.
fn heading_scale(level: u8) -> Scale {
    match level {
        1 => Scale(1.75, 2.25, FontWeight::NORMAL),
        2 => Scale(1.5, 2.0, FontWeight::NORMAL),
        3 => Scale(1.375, 1.75, FontWeight::NORMAL),
        4 => Scale(1.0, 1.5, FontWeight::MEDIUM),
        _ => Scale(0.875, 1.25, FontWeight::MEDIUM),
    }
}

/// Android 14 grows large text less than small text, so that a title does not break inside a
/// word. These are its sizes at 200 % text, (sp at 100 %, dp at 200 %), from
/// `FontScaleConverterFactory` (AOSP, Apache-2.0).
const AT_200: [(f32, f32); 3] = [(20.0, 34.0), (24.0, 36.0), (30.0, 38.0)];

/// The size in rems to give a heading of `size` rems, for the window's rem.
fn title_rems(size: f32, rem: Pixels) -> f32 {
    let sp = size * 16.0;
    let scale = f32::from(rem) / 16.0;
    // Smaller headings must stay larger than the body, which grows in full.
    if scale <= 1.0 || sp < 22.0 {
        return size;
    }
    let above = AT_200.iter().position(|(from, _)| *from >= sp);
    let large = match above {
        Some(0) | None => return size,
        Some(at) => {
            let ((x0, y0), (x1, y1)) = (AT_200[at - 1], AT_200[at]);
            y0 + (y1 - y0) * (sp - x0) / (x1 - x0)
        }
    };
    let dp = sp + (large - sp) * (scale.min(2.0) - 1.0);
    dp / (16.0 * scale)
}

/// What the elements of one top-level block are made from.
struct Pen<'a> {
    markdown: &'a Markdown,
    block: usize,
    colors: Colors,
    #[cfg(feature = "mermaid")]
    dark: bool,
    /// Numbers the containers of the block, for ids.
    count: usize,
    scrolls: Vec<(usize, ScrollHandle)>,
}

impl Markdown {
    /// The top-level block `index`.
    pub(super) fn block(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(block) = self.document.blocks.get(index) else {
            return div().into_any_element();
        };
        // Taken out so that the loader can borrow the app.
        let node = block.node.clone();
        let mut pen = Pen {
            block: index,
            colors: Theme::colors(window, cx),
            #[cfg(feature = "mermaid")]
            dark: Theme::get(cx).is_dark(window),
            count: 0,
            scrolls: Vec::new(),
            markdown: self,
        };
        let drawn = pen.node(&node, window, cx);
        let scrolls = std::mem::take(&mut pen.scrolls);
        for (key, handle) in scrolls {
            self.scrolls.insert((index, key), handle);
        }
        let heading = matches!(node, Node::Heading(..)) && index > 0;
        div()
            .id(("block", index))
            .flex()
            .flex_col()
            .w_full()
            .max_w(rems(MEASURE))
            .min_w_0()
            .pb(rems(GAP))
            .when(heading, |spaced| spaced.pt(rems(GAP)))
            .text_size(rems(BODY.0))
            .line_height(rems(BODY.1))
            .text_color(pen_color(cx, window))
            .child(drawn)
            .into_any_element()
    }
}

fn pen_color(cx: &App, window: &Window) -> gpui::Hsla {
    Theme::colors(window, cx).on_surface
}

fn column() -> Div {
    div().flex().flex_col().w_full().min_w_0()
}

impl Pen<'_> {
    fn next(&mut self) -> usize {
        self.count += 1;
        self.count
    }

    fn node(&mut self, node: &Node, window: &mut Window, cx: &mut Context<Markdown>) -> AnyElement {
        match node {
            Node::Paragraph(text) => self.paragraph(text, String::new(), window, cx),
            Node::Heading(level, text) => self.heading(*level, text, window, cx),
            Node::Code(text) => self.code(text, cx),
            #[cfg(any(feature = "math", feature = "mermaid"))]
            Node::Drawn(text) => self.drawn(text, window, cx),
            Node::Quote(nodes) => self.quote(nodes, window, cx),
            Node::List { start, items } => self.list(*start, items, window, cx),
            Node::Table { align, rows } => self.table(align, rows, window, cx),
            Node::Rule => div()
                .w_full()
                .h(px(1.0))
                .bg(self.colors.outline_variant)
                .into_any_element(),
        }
    }

    /// The run itself, with its styles, links and selection.
    fn leaf(&self, text: &Rich, cx: &mut Context<Markdown>) -> Leaf {
        let links = text.links.iter().enumerate().map(|(i, link)| {
            let name = text.text.get(link.range.clone()).unwrap_or_default();
            LinkBox {
                index: i,
                range: link.range.clone(),
                url: link.url.clone().into(),
                label: format!("{name}, {}", self.markdown.labels.link).into(),
            }
        });
        let highlights = self.highlights(text);
        let code = text
            .marks
            .iter()
            .filter(|(_, mark)| *mark == Mark::Code)
            .map(|(range, _)| (range.clone(), self.markdown.mono.clone()));
        let body = if text.groups.is_empty() {
            Body::Text(
                StyledText::new(SharedString::from(text.text.clone()))
                    .with_highlights(highlights)
                    .with_font_family_overrides(code),
            )
        } else {
            Body::Flow(self.flow(text, highlights, code.collect()))
        };
        Leaf {
            markdown: cx.entity(),
            key: (self.block, text.id),
            text: body,
            links: links.collect(),
            open: self.markdown.open_link.clone(),
            ring: self.colors.primary,
        }
    }

    /// A run with groups, styled as `StyledText` would.
    fn flow(
        &self,
        text: &Rich,
        highlights: Vec<(Range<usize>, HighlightStyle)>,
        code: Vec<(Range<usize>, SharedString)>,
    ) -> Flow {
        let shown = SharedString::from(text.text.clone());
        let reading = self.colors.on_surface_variant;
        let groups = text.groups.clone();
        let look = Look {
            #[cfg(any(feature = "math", feature = "mermaid"))]
            held: self.markdown.held.clone(),
            #[cfg(feature = "mermaid")]
            colors: self.colors,
            #[cfg(feature = "mermaid")]
            dark: self.dark,
        };
        Flow::new(move |shaping, _app| {
            let style = shaping.text_style();
            let rem = shaping.rem_size();
            let runs = runs(&style, shown.len(), &highlights, &code);
            let font_size = style.font_size.to_pixels(rem);
            let atoms = atoms(&groups, &shown, &look, &runs, font_size, shaping, _app);
            Content {
                runs,
                font_size,
                line_height: style.line_height_in_pixels(rem),
                align: style.text_align,
                text: shown,
                atoms,
                reading,
            }
        })
    }

    /// One style for every stretch between two boundaries of marks, links and selection.
    fn highlights(&self, text: &Rich) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
        let selected = self
            .markdown
            .selection
            .map(|s| s.within(self.block, text.id, text.text.len()))
            .unwrap_or(0..0);
        let mut edges: Vec<usize> = text
            .marks
            .iter()
            .flat_map(|(range, _)| [range.start, range.end])
            .chain(text.links.iter().flat_map(|l| [l.range.start, l.range.end]))
            .chain([selected.start, selected.end])
            .collect();
        edges.sort_unstable();
        edges.dedup();
        let colors = &self.colors;
        edges
            .windows(2)
            .filter_map(|pair| {
                let &[from, to] = pair else { return None };
                let inside =
                    |range: &std::ops::Range<usize>| range.start <= from && to <= range.end;
                let mut style = HighlightStyle::default();
                for (_, mark) in text.marks.iter().filter(|(range, _)| inside(range)) {
                    match mark {
                        Mark::Emphasis => style.font_style = Some(FontStyle::Italic),
                        Mark::Strong => style.font_weight = Some(FontWeight::BOLD),
                        Mark::Strike => {
                            style.strikethrough = Some(StrikethroughStyle {
                                thickness: px(1.0),
                                color: None,
                            });
                        }
                        Mark::Code => {
                            style.background_color = Some(colors.surface_container_highest);
                        }
                    }
                }
                if text.links.iter().any(|link| inside(&link.range)) {
                    style.color = Some(colors.primary);
                    style.underline = Some(gpui::UnderlineStyle {
                        thickness: px(1.0),
                        color: Some(colors.primary),
                        wavy: false,
                    });
                }
                if inside(&selected) {
                    // Alpha of `TextSelectionBackgroundOpacity`.
                    style.background_color = Some(colors.primary.opacity(0.4));
                }
                (style != HighlightStyle::default()).then_some((from..to, style))
            })
            .collect()
    }

    fn paragraph(
        &mut self,
        text: &Rich,
        prefix: String,
        window: &mut Window,
        cx: &mut Context<Markdown>,
    ) -> AnyElement {
        let paragraph = div()
            .id(("leaf", text.id))
            .role(Role::Paragraph)
            .aria_label(format!("{prefix}{}", spoken_run(text)))
            .w_full()
            .min_w_0()
            .child(self.leaf(text, cx));
        let Some(load) = self.markdown.load_picture.clone() else {
            return paragraph.into_any_element();
        };
        let pictures: Vec<_> = text
            .pictures
            .iter()
            .filter_map(|picture| load(&picture.url, &picture.alt, window, cx))
            .collect();
        column()
            .gap(rems(GAP))
            .child(paragraph)
            .children(pictures)
            .into_any_element()
    }

    fn heading(
        &mut self,
        level: u8,
        text: &Rich,
        window: &Window,
        cx: &mut Context<Markdown>,
    ) -> AnyElement {
        let Scale(full, full_line, weight) = heading_scale(level);
        let size = title_rems(full, window.rem_size());
        let line = full_line * size / full;
        let word = &self.markdown.labels.heading;
        div()
            .id(("leaf", text.id))
            .role(Role::Heading)
            .aria_level(usize::from(level))
            .aria_label(format!("{}, {word} {level}", spoken_run(text)))
            .w_full()
            .min_w_0()
            .text_size(rems(size))
            .line_height(rems(line))
            .font_weight(weight)
            .child(self.leaf(text, cx))
            .into_any_element()
    }

    /// A formula or a diagram on its own, centered, that scrolls sideways when it is wide. A
    /// diagram that is not drawn is code.
    #[cfg(any(feature = "math", feature = "mermaid"))]
    fn drawn(
        &mut self,
        text: &Rich,
        window: &mut Window,
        cx: &mut Context<Markdown>,
    ) -> AnyElement {
        let Some(group) = text.groups.first() else {
            return self.code(text, cx);
        };
        let (width, shrinks, role, label) = match &group.kind {
            #[cfg(feature = "math")]
            GroupKind::Math { tex, block } => {
                let font_size = rems(BODY.0).to_pixels(window.rem_size());
                let color = self.colors.on_surface;
                let scale = window.scale_factor();
                let state = formula::request(tex, *block, font_size, color, scale, cx);
                (width_of(&state), 1.0, Role::Math, spoken_run(text))
            }
            #[cfg(feature = "mermaid")]
            GroupKind::Diagram => {
                let look = Look {
                    held: self.markdown.held.clone(),
                    colors: self.colors,
                    dark: self.dark,
                };
                let state = diagram_state(&text.text, &look, window, cx);
                if !matches!(state, State::Ready(_)) {
                    return self.code(text, cx);
                }
                let said = format!("{}, {}", self.markdown.labels.diagram, text.text);
                // Shrunk to fit down to this much, then it scrolls.
                (width_of(&state), 0.75, Role::Image, said)
            }
            GroupKind::Ruby(_) => return self.code(text, cx),
        };
        let label = SharedString::from(label);
        let body = div()
            .id(("leaf", text.id))
            .role(role)
            .aria_label(label.clone())
            .flex_grow(1.0)
            .map(|sized| match width {
                // Its width is asked here, so that a wide one scrolls rather than shrinks.
                Some(width) => sized
                    .flex_basis(px(0.0))
                    .flex_shrink(1.0)
                    .min_w(width * shrinks + px(8.0)),
                None => sized.w_full().flex_shrink(1.0),
            })
            .px(px(4.0))
            .text_center()
            // The text would ask its natural width of the layout; it takes what it is given.
            .child(div().w_0().min_w_full().child(self.leaf(text, cx)));
        self.sideways(label, body).into_any_element()
    }

    /// A box that scrolls sideways, by finger, arrow keys and screen reader.
    fn sideways(&mut self, label: SharedString, content: impl IntoElement) -> Stateful<Div> {
        let key = self.next();
        let handle = self
            .markdown
            .scrolls
            .get(&(self.block, key))
            .cloned()
            .unwrap_or_default();
        self.scrolls.push((key, handle.clone()));
        let keys = handle.clone();
        let (left, right) = (handle.clone(), handle.clone());
        div()
            .id(("sideways", key))
            .debug_selector(move || format!("sideways-{key}"))
            .role(Role::ScrollView)
            .aria_label(label)
            .tab_index(0)
            .track_scroll(&handle)
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .flex()
            .w_full()
            .min_w_0()
            .rounded(px(RADIUS))
            .border_2()
            .border_color(transparent_black())
            .focus_visible({
                let ring = self.colors.primary;
                move |style| style.border_color(ring)
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let by = match event.keystroke.key.as_str() {
                    "left" => -STEP,
                    "right" => STEP,
                    _ => return,
                };
                cx.stop_propagation();
                scroll(&keys, px(by), window);
            })
            .on_a11y_action(Action::ScrollRight, move |_, window, _| {
                scroll(&right, px(STEP), window);
            })
            .on_a11y_action(Action::ScrollLeft, move |_, window, _| {
                scroll(&left, px(-STEP), window);
            })
            .child(content)
    }

    fn code(&mut self, text: &Rich, cx: &mut Context<Markdown>) -> AnyElement {
        let label: SharedString = self.markdown.labels.code.clone();
        let body = div()
            .id(("leaf", text.id))
            .role(Role::Code)
            .aria_label(format!("{label}, {}", text.text))
            .flex_none()
            .p(rems(CELL))
            .whitespace_nowrap()
            .font_family(self.markdown.mono.clone())
            .text_size(rems(SMALL.0))
            .line_height(rems(SMALL.1))
            // The text would ask its natural width of the layout; it takes what it is given.
            .child(div().w_0().min_w_full().child(self.leaf(text, cx)));
        self.sideways(label, body)
            .bg(self.colors.surface_container_high)
            .into_any_element()
    }

    fn quote(
        &mut self,
        nodes: &[Node],
        window: &mut Window,
        cx: &mut Context<Markdown>,
    ) -> AnyElement {
        let key = self.next();
        let children: Vec<_> = nodes.iter().map(|n| self.node(n, window, cx)).collect();
        column()
            .id(("quote", key))
            .role(Role::Blockquote)
            .aria_label(self.markdown.labels.quote.clone())
            .gap(rems(GAP))
            .pl(rems(CELL))
            .border_l_4()
            .border_color(self.colors.primary)
            .text_color(self.colors.on_surface_variant)
            .children(children)
            .into_any_element()
    }

    fn list(
        &mut self,
        start: Option<u64>,
        items: &[Item],
        window: &mut Window,
        cx: &mut Context<Markdown>,
    ) -> AnyElement {
        let key = self.next();
        let said = format!("{} {}", self.markdown.labels.list, items.len());
        // Room for the longest number: about 0.6 rem a digit, and the dot.
        let last = start.map(|s| s.saturating_add(items.len().saturating_sub(1) as u64));
        let digits = last.map_or(0, |n| n.checked_ilog10().unwrap_or(0) + 1);
        #[expect(clippy::cast_precision_loss, reason = "a few digits")]
        let marker = (0.6 * digits as f32 + 0.6).max(MARKER);
        let mut rows = Vec::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            let number = start.map(|s| s.saturating_add(index as u64));
            rows.push(self.item(number, marker, item, window, cx));
        }
        column()
            .id(("list", key))
            .role(Role::List)
            .aria_label(said)
            .gap(rems(GAP / 3.0))
            .children(rows)
            .into_any_element()
    }

    fn marker(&self, number: Option<u64>, task: Option<bool>) -> Div {
        let colors = &self.colors;
        let line = div().h(rems(BODY.1)).flex().items_center();
        match (task, number) {
            (Some(done), _) => {
                let tick = svg()
                    .path(icon::CHECK)
                    .size(rems(0.75))
                    .text_color(colors.surface);
                line.child(
                    div()
                        .size(rems(1.0))
                        .rounded(px(2.0))
                        .border_2()
                        .border_color(colors.on_surface_variant)
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(done, |square| {
                            square.bg(colors.on_surface_variant).child(tick)
                        }),
                )
            }
            (None, Some(number)) => line.justify_end().pr(rems(0.5)).child(format!("{number}.")),
            (None, None) => line.child(
                div()
                    .size(rems(0.375))
                    .rounded_full()
                    .bg(colors.on_surface_variant),
            ),
        }
    }

    fn item(
        &mut self,
        number: Option<u64>,
        marker: f32,
        item: &Item,
        window: &mut Window,
        cx: &mut Context<Markdown>,
    ) -> AnyElement {
        let key = self.next();
        let labels = &self.markdown.labels;
        // The marker is drawn, so the first text says it.
        let prefix = match (item.task, number) {
            (Some(true), _) => format!("{}, ", labels.done),
            (Some(false), _) => format!("{}, ", labels.to_do),
            (None, Some(number)) => format!("{number}. "),
            (None, None) => format!("{}, ", labels.bullet),
        };
        let mut children = Vec::with_capacity(item.nodes.len());
        for (index, node) in item.nodes.iter().enumerate() {
            children.push(match node {
                Node::Paragraph(text) if index == 0 => {
                    self.paragraph(text, prefix.clone(), window, cx)
                }
                Node::Paragraph(_)
                | Node::Heading(..)
                | Node::Code(_)
                | Node::Quote(_)
                | Node::List { .. }
                | Node::Table { .. }
                | Node::Rule => self.node(node, window, cx),
                #[cfg(any(feature = "math", feature = "mermaid"))]
                Node::Drawn(_) => self.node(node, window, cx),
            });
        }
        div()
            .id(("item", key))
            .role(Role::ListItem)
            .flex()
            .w_full()
            .min_w_0()
            .child(self.marker(number, item.task).flex_none().w(rems(marker)))
            .child(column().flex_1().gap(rems(GAP / 3.0)).children(children))
            .into_any_element()
    }

    /// The width of each column: its longest cell, within bounds.
    fn columns(&self, rows: &[Vec<Rich>], window: &mut Window) -> Vec<Pixels> {
        let rem = window.rem_size();
        let size = rems(SMALL.0).to_pixels(rem);
        let (narrow, wide) = (rems(COLUMN.0).to_pixels(rem), rems(COLUMN.1).to_pixels(rem));
        let font = window.text_style().font();
        let mut widths: Vec<Pixels> = Vec::new();
        for (row, cells) in rows.iter().enumerate() {
            for (column, cell) in cells.iter().enumerate() {
                let mut font = font.clone();
                if row == 0 {
                    font.weight = FontWeight::MEDIUM;
                }
                // A cell that long wraps anyway.
                let text: String = cell.text.chars().take(80).map(flat).collect();
                let run = TextRun {
                    len: text.len(),
                    font: font.clone(),
                    color: self.colors.on_surface,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(text.into(), size, &[run], None);
                let longer = readings_over(cell, &font, size, window);
                let width = (shaped.width + longer + px(1.0))
                    .ceil()
                    .max(narrow)
                    .min(wide);
                match widths.get_mut(column) {
                    Some(widest) => *widest = (*widest).max(width),
                    None => widths.push(width),
                }
            }
        }
        let padding = rems(2.0 * CELL).to_pixels(rem);
        widths.into_iter().map(|w| w + padding).collect()
    }

    fn table(
        &mut self,
        align: &[Alignment],
        rows: &[Vec<Rich>],
        window: &mut Window,
        cx: &mut Context<Markdown>,
    ) -> AnyElement {
        let key = self.next();
        let widths = self.columns(rows, window);
        let header = rows.first().map_or(&[][..], Vec::as_slice);
        let said = format!(
            "{} {}",
            self.markdown.labels.table,
            rows.len().saturating_sub(1)
        );
        let mut table = div()
            .id(("table", key))
            .role(Role::Table)
            .aria_label(said.clone())
            .aria_row_count(rows.len())
            .aria_column_count(widths.len())
            .flex()
            .flex_col()
            .flex_none()
            .min_w(relative(1.0))
            .text_size(rems(SMALL.0))
            .line_height(rems(SMALL.1));
        for (index, cells) in rows.iter().enumerate() {
            let mut row = div()
                .id(("row", index))
                .role(Role::Row)
                .flex()
                .when(index == 0, |row| {
                    row.bg(self.colors.surface_container_high)
                        .font_weight(FontWeight::MEDIUM)
                })
                .border_b_1()
                .border_color(self.colors.outline_variant);
            for (column, (cell, width)) in cells.iter().zip(&widths).enumerate() {
                let (role, label) = match header.get(column) {
                    Some(head) if index > 0 => (
                        Role::Cell,
                        format!("{}: {}", spoken_run(head), spoken_run(cell)),
                    ),
                    _ => (Role::ColumnHeader, spoken_run(cell)),
                };
                row = row.child(
                    div()
                        .id(("cell", column))
                        .role(role)
                        .aria_label(label)
                        .w(*width)
                        .flex_grow(1.0)
                        .flex_shrink_0()
                        .px(rems(CELL))
                        .py(rems(0.5))
                        .map(|aligned| match align.get(column) {
                            Some(Alignment::Center) => aligned.text_center(),
                            Some(Alignment::Right) => aligned.text_right(),
                            _ => aligned,
                        })
                        .child(self.leaf(cell, cx)),
                );
            }
            table = table.child(row);
        }
        self.sideways(said.into(), table).into_any_element()
    }
}

/// The colors a diagram is drawn with.
struct Look {
    #[cfg(any(feature = "math", feature = "mermaid"))]
    held: Held,
    #[cfg(feature = "mermaid")]
    colors: Colors,
    #[cfg(feature = "mermaid")]
    dark: bool,
}

/// A diagram grows with the text of the system.
#[cfg(feature = "mermaid")]
fn diagram_state(source: &str, look: &Look, window: &Window, cx: &mut App) -> State {
    let zoom = f32::from(window.rem_size()) / 16.0;
    let scale = window.scale_factor();
    diagram::request(source, &look.colors, look.dark, zoom, scale, cx)
}

/// The groups that are drawn whole now. A formula still being rendered, or that cannot be, is
/// left as its source.
fn atoms(
    groups: &[Group],
    _source: &str,
    _look: &Look,
    _runs: &[TextRun],
    _font_size: Pixels,
    _window: &Window,
    _cx: &mut App,
) -> Vec<Atom> {
    #[cfg_attr(
        not(any(feature = "math", feature = "mermaid")),
        expect(
            clippy::unnecessary_filter_map,
            reason = "formulas are not always drawn"
        )
    )]
    let drawn = groups.iter().filter_map(|group| {
        let kind = match &group.kind {
            GroupKind::Ruby(reading) => AtomKind::Ruby(reading.clone().into()),
            #[cfg(feature = "math")]
            GroupKind::Math { tex, block } => {
                let color = color_at(_runs, group.range.start)?;
                let scale = _window.scale_factor();
                match formula::request(tex, *block, _font_size, color, scale, _cx) {
                    State::Ready(drawing) => {
                        _look.held.borrow_mut().push(drawing.clone());
                        AtomKind::Drawing(drawing)
                    }
                    State::Pending | State::Failed => return None,
                }
            }
            #[cfg(feature = "mermaid")]
            GroupKind::Diagram => match diagram_state(_source, _look, _window, _cx) {
                State::Ready(drawing) => {
                    _look.held.borrow_mut().push(drawing.clone());
                    AtomKind::Drawing(drawing)
                }
                State::Pending | State::Failed => return None,
            },
        };
        Some(Atom {
            range: group.range.clone(),
            kind,
        })
    });
    drawn.collect()
}

#[cfg(feature = "math")]
fn color_at(runs: &[TextRun], index: usize) -> Option<gpui::Hsla> {
    let mut at = 0;
    let run = runs.iter().find(|run| {
        at += run.len;
        index < at
    });
    run.map(|run| run.color)
}

/// What a screen reader says for a run: readings in place of their bases, formulas made readable.
fn spoken_run(text: &Rich) -> String {
    let mut out = String::new();
    let mut at = 0;
    for group in &text.groups {
        out.push_str(&text.text[at..group.range.start]);
        match &group.kind {
            GroupKind::Ruby(reading) => out.push_str(reading),
            #[cfg(feature = "math")]
            GroupKind::Math { tex, .. } => out.push_str(&formula::readable(tex)),
            #[cfg(feature = "mermaid")]
            GroupKind::Diagram => out.push_str(&text.text[group.range.clone()]),
        }
        at = group.range.end;
    }
    out.push_str(&text.text[at..]);
    out
}

/// The highlights and font families, which do not overlap in part, as the runs that cover a text.
fn runs(
    style: &TextStyle,
    length: usize,
    highlights: &[(Range<usize>, HighlightStyle)],
    families: &[(Range<usize>, SharedString)],
) -> Vec<TextRun> {
    let mut edges: Vec<usize> = highlights
        .iter()
        .map(|(range, _)| range)
        .chain(families.iter().map(|(range, _)| range))
        .flat_map(|range| [range.start, range.end])
        .chain([0, length])
        .collect();
    edges.sort_unstable();
    edges.dedup();
    let inside = |range: &Range<usize>, at: usize| range.contains(&at);
    edges
        .windows(2)
        .filter_map(|pair| {
            let &[from, to] = pair else { return None };
            let mut run = match highlights.iter().find(|(range, _)| inside(range, from)) {
                Some((_, highlight)) => style.clone().highlight(*highlight).to_run(to - from),
                None => style.to_run(to - from),
            };
            if let Some((_, family)) = families.iter().find(|(range, _)| inside(range, from)) {
                run.font.family = family.clone();
            }
            Some(run)
        })
        .collect()
}

#[cfg(any(feature = "math", feature = "mermaid"))]
fn width_of(state: &State) -> Option<Pixels> {
    match state {
        State::Ready(drawing) => Some(drawing.extent().0),
        State::Pending | State::Failed => None,
    }
}

/// A line break cannot be shaped in one line.
fn flat(c: char) -> char {
    if c == '\n' { ' ' } else { c }
}

/// How much wider than their bases the readings of a run are.
fn readings_over(text: &Rich, font: &Font, size: Pixels, window: &Window) -> Pixels {
    let width = |part: &str, at: Pixels| {
        let run = TextRun {
            len: part.len(),
            font: font.clone(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(part.to_owned().into(), at, &[run], None)
            .width
    };
    text.groups.iter().take(80).fold(px(0.0), |sum, group| {
        #[cfg_attr(
            not(any(feature = "math", feature = "mermaid")),
            expect(
                clippy::infallible_destructuring_match,
                reason = "readings are not the only groups"
            )
        )]
        let reading = match &group.kind {
            GroupKind::Ruby(reading) => reading,
            // Its source is what was measured.
            #[cfg(feature = "math")]
            GroupKind::Math { .. } => return sum,
            #[cfg(feature = "mermaid")]
            GroupKind::Diagram => return sum,
        };
        let base = width(&text.text[group.range.clone()], size);
        sum + (width(reading, size * READING_SIZE) - base).max(px(0.0))
    })
}

fn scroll(handle: &ScrollHandle, by: Pixels, window: &mut Window) {
    let offset = handle.offset();
    let x = (offset.x - by).max(-handle.max_offset().x).min(px(0.0));
    handle.set_offset(point(x, offset.y));
    window.refresh();
}
