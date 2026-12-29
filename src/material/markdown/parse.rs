//! Markdown to a typed tree, with bounds on size and depth. Reparses only the end of a text
//! that grows.
//!
//! The events of pulldown-cmark are foreign enums: what is not matched is dropped on purpose.
#![allow(
    clippy::wildcard_enum_match_arm,
    reason = "foreign enums, unmatched events are dropped on purpose"
)]

use std::ops::Range;

use pulldown_cmark::{Alignment, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::material::ruby::{Piece, pieces};

/// What is read of one text; the rest is dropped.
pub(super) const MAX_BYTES: usize = 512 * 1024;
/// Quotes, lists and items inside one another; deeper content joins the deepest one.
pub(super) const MAX_DEPTH: usize = 16;
pub(super) const MAX_COLUMNS: usize = 24;
/// A short source can name a huge number of events (a wide table with short rows).
const MAX_EVENTS: usize = 200_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Emphasis,
    Strong,
    Strike,
    Code,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Link {
    pub(super) range: Range<usize>,
    pub(super) url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Picture {
    pub(super) url: String,
    pub(super) alt: String,
}

/// A group of a run that is drawn in its own way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Group {
    pub(super) range: Range<usize>,
    pub(super) kind: GroupKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GroupKind {
    /// The reading above the base, which is the text of the group.
    Ruby(String),
    /// A formula; the text of the group is its source, dollars included.
    #[cfg(feature = "math")]
    Math { tex: String, block: bool },
    /// A Mermaid diagram; the text of the group is its source.
    #[cfg(feature = "mermaid")]
    Diagram,
}

/// One run of selectable text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Rich {
    /// Its number in its top-level block, in reading order.
    pub(super) id: usize,
    /// What a copy puts before it when the text before it in the same block is copied too.
    pub(super) sep: &'static str,
    pub(super) text: String,
    pub(super) marks: Vec<(Range<usize>, Mark)>,
    pub(super) links: Vec<Link>,
    pub(super) pictures: Vec<Picture>,
    /// In order, none inside another.
    pub(super) groups: Vec<Group>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Item {
    pub(super) task: Option<bool>,
    pub(super) nodes: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Node {
    Paragraph(Rich),
    Heading(u8, Rich),
    Code(Rich),
    /// A formula or a diagram on its own; its text is its source.
    #[cfg(any(feature = "math", feature = "mermaid"))]
    Drawn(Rich),
    Quote(Vec<Node>),
    List {
        start: Option<u64>,
        items: Vec<Item>,
    },
    Table {
        align: Vec<Alignment>,
        /// The first row is the header.
        rows: Vec<Vec<Rich>>,
    },
    Rule,
}

impl Node {
    /// Every run of text under this node, in reading order.
    pub(super) fn leaves<'a>(&'a self, out: &mut Vec<&'a Rich>) {
        match self {
            Node::Paragraph(text) | Node::Heading(_, text) | Node::Code(text) => out.push(text),
            #[cfg(any(feature = "math", feature = "mermaid"))]
            Node::Drawn(text) => out.push(text),
            Node::Quote(nodes) => nodes.iter().for_each(|node| node.leaves(out)),
            Node::List { items, .. } => {
                for node in items.iter().flat_map(|item| &item.nodes) {
                    node.leaves(out);
                }
            }
            Node::Table { rows, .. } => out.extend(rows.iter().flatten()),
            Node::Rule => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Block {
    /// Where its first line starts in the source.
    pub(super) start: usize,
    pub(super) node: Node,
}

/// A parsed text that can grow.
#[derive(Default)]
pub(super) struct Document {
    source: String,
    pub(super) blocks: Vec<Block>,
    /// Text was dropped for being over [`MAX_BYTES`].
    pub(super) truncated: bool,
    /// A line looks like a reference definition, which can change any earlier link.
    references: bool,
}

impl Document {
    pub(super) fn source(&self) -> &str {
        &self.source
    }

    pub(super) fn set(&mut self, text: &str) {
        self.source.clear();
        self.truncated = false;
        self.references = false;
        self.push(text);
        self.blocks = parse(&self.source, 0);
    }

    /// Adds `text` at the end and returns the index of the first block that may have changed.
    pub(super) fn append(&mut self, text: &str) -> usize {
        self.push(text);
        // The last block may still grow, and a new line can make it join the one before (the
        // next item of a list).
        let keep = self.blocks.len().saturating_sub(2);
        let keep = if self.references { 0 } else { keep };
        let from = match self.blocks.get(keep) {
            Some(block) if keep > 0 => block.start,
            _ => 0,
        };
        let tail = parse(self.source.get(from..).unwrap_or_default(), from);
        self.blocks.truncate(keep);
        self.blocks.extend(tail);
        keep
    }

    fn push(&mut self, text: &str) {
        let room = MAX_BYTES.saturating_sub(self.source.len());
        let mut end = text.len().min(room);
        while !text.is_char_boundary(end) {
            end = end.saturating_sub(1);
        }
        self.truncated |= end < text.len();
        // The last line may only now be complete.
        let tail = self.source.rfind('\n').map_or(0, |at| at.saturating_add(1));
        self.source.push_str(&text[..end]);
        let added = self.source.get(tail..).unwrap_or_default();
        self.references |= added.lines().any(|line| {
            line.trim_start_matches([' ', '>', '-', '*', '+'])
                .starts_with('[')
                && line.contains("]:")
        });
    }
}

/// The only schemes a link may have.
pub(super) fn is_allowed(url: &str) -> bool {
    ["http:", "https:", "mailto:"].iter().any(|scheme| {
        url.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    })
}

/// The blocks of `source`, which starts at byte `offset` of the whole text.
fn parse(source: &str, offset: usize) -> Vec<Block> {
    let mut options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    if cfg!(feature = "math") {
        options |= Options::ENABLE_MATH;
    }
    let mut builder = Builder::default();
    let events = Parser::new_ext(source, options).into_offset_iter();
    for (event, range) in events.take(MAX_EVENTS) {
        let before = builder.blocks.len();
        if builder.stack.is_empty() && builder.text.is_none() {
            let line = source[..range.start]
                .rfind('\n')
                .map_or(0, |at| at.saturating_add(1));
            builder.start = offset.saturating_add(line);
        }
        builder.event(event);
        debug_assert!(builder.blocks.len() >= before);
    }
    builder.finish()
}

enum Container {
    Quote(Vec<Node>),
    List(Option<u64>, Vec<Item>),
    Item(Item),
}

/// The run being read and what it will become.
#[derive(Clone, Copy)]
enum Leaf {
    Paragraph,
    Heading(u8),
    Code,
    Cell,
    #[cfg(feature = "mermaid")]
    Diagram,
}

struct Table {
    align: Vec<Alignment>,
    rows: Vec<Vec<Rich>>,
}

#[derive(Default)]
struct Builder {
    blocks: Vec<Block>,
    stack: Vec<Container>,
    /// Containers open inside the deepest one kept: their content joins it.
    flat: usize,
    start: usize,
    text: Option<(Leaf, Rich)>,
    open_marks: Vec<(usize, Mark)>,
    /// The destination of each open link or image, and where its text starts.
    open_links: Vec<(usize, String)>,
    table: Option<Table>,
}

impl Builder {
    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.open(tag),
            Event::End(tag) => self.close(tag),
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => self.push(&text),
            Event::Code(text) => {
                let start = self.length();
                self.push(&text);
                let end = self.length();
                self.mark(start..end, Mark::Code);
            }
            #[cfg(feature = "math")]
            Event::InlineMath(tex) => self.math(&tex, false),
            #[cfg(feature = "math")]
            Event::DisplayMath(tex) => self.math(&tex, true),
            Event::SoftBreak => self.push(" "),
            Event::HardBreak => self.push("\n"),
            Event::Rule => {
                self.flush();
                self.add(Node::Rule);
            }
            Event::TaskListMarker(done) => {
                if let Some(Container::Item(item)) = self.stack.last_mut() {
                    item.task = Some(done);
                }
            }
            _ => {}
        }
    }

    #[cfg(feature = "math")]
    fn math(&mut self, tex: &str, block: bool) {
        let tex = tex.replace('\r', "");
        let fence = if block { "$$" } else { "$" };
        let start = self.length();
        self.push(&format!("{fence}{tex}{fence}"));
        let end = self.length();
        if let Some((_, rich)) = &mut self.text {
            rich.groups.push(Group {
                range: start..end,
                kind: GroupKind::Math {
                    tex: tex.trim().to_owned(),
                    block,
                },
            });
        }
    }

    fn open(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Emphasis => self.open_marks.push((self.length(), Mark::Emphasis)),
            Tag::Strong => self.open_marks.push((self.length(), Mark::Strong)),
            Tag::Strikethrough => self.open_marks.push((self.length(), Mark::Strike)),
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                self.open_links
                    .push((self.length(), dest_url.into_string()));
            }
            Tag::Paragraph | Tag::HtmlBlock => self.begin(Leaf::Paragraph),
            Tag::Heading { level, .. } => self.begin(Leaf::Heading(level as u8)),
            #[cfg(feature = "mermaid")]
            Tag::CodeBlock(CodeBlockKind::Fenced(info))
                if info.split_whitespace().next() == Some("mermaid") =>
            {
                self.begin(Leaf::Diagram);
            }
            Tag::CodeBlock(CodeBlockKind::Fenced(_) | CodeBlockKind::Indented) => {
                self.begin(Leaf::Code);
            }
            Tag::BlockQuote(_) => self.enter(Container::Quote(Vec::new()), 1),
            // A list needs room for its items.
            Tag::List(start) => self.enter(Container::List(start, Vec::new()), 2),
            Tag::Item => {
                self.flush();
                if self.flat == 0 && matches!(self.stack.last(), Some(Container::List(..))) {
                    self.stack.push(Container::Item(Item {
                        task: None,
                        nodes: Vec::new(),
                    }));
                } else {
                    self.flat = self.flat.saturating_add(1);
                }
            }
            Tag::Table(align) => {
                self.flush();
                let align = align.into_iter().take(MAX_COLUMNS).collect();
                self.table = Some(Table {
                    align,
                    rows: Vec::new(),
                });
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(table) = &mut self.table {
                    table.rows.push(Vec::new());
                }
            }
            Tag::TableCell => self.begin(Leaf::Cell),
            _ => {}
        }
    }

    fn close(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                if let Some((start, mark)) = self.open_marks.pop() {
                    let end = self.length();
                    self.mark(start..end, mark);
                }
            }
            TagEnd::Link => self.close_link(),
            TagEnd::Image => self.close_image(),
            TagEnd::Paragraph
            | TagEnd::HtmlBlock
            | TagEnd::Heading(_)
            | TagEnd::CodeBlock
            | TagEnd::TableCell => self.flush(),
            TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item => self.leave(),
            TagEnd::Table => {
                if let Some(Table { align, rows }) = self.table.take() {
                    self.add(Node::Table { align, rows });
                }
            }
            _ => {}
        }
    }

    fn close_link(&mut self) {
        let Some((start, url)) = self.open_links.pop() else {
            return;
        };
        let end = self.length();
        if start >= end || !is_allowed(&url) {
            return;
        }
        if let Some((_, rich)) = &mut self.text {
            rich.links.push(Link {
                range: start..end,
                url,
            });
        }
    }

    fn close_image(&mut self) {
        let Some((start, url)) = self.open_links.pop() else {
            return;
        };
        if let Some((_, rich)) = &mut self.text {
            let alt = rich.text.get(start..).unwrap_or_default().to_owned();
            rich.pictures.push(Picture { url, alt });
        }
    }

    fn length(&self) -> usize {
        self.text.as_ref().map_or(0, |(_, rich)| rich.text.len())
    }

    fn mark(&mut self, range: Range<usize>, mark: Mark) {
        if range.is_empty() {
            return;
        }
        if let Some((_, rich)) = &mut self.text {
            rich.marks.push((range, mark));
        }
    }

    fn begin(&mut self, leaf: Leaf) {
        self.flush();
        self.text = Some((leaf, Rich::default()));
    }

    fn push(&mut self, text: &str) {
        // A tight list item has text with no paragraph around it.
        let (_, rich) = self
            .text
            .get_or_insert_with(|| (Leaf::Paragraph, Rich::default()));
        // A carriage return would be drawn, and copied, as a character of its own.
        rich.text.extend(text.chars().filter(|c| *c != '\r'));
    }

    fn enter(&mut self, container: Container, levels: usize) {
        self.flush();
        if self.flat == 0 && self.stack.len().saturating_add(levels) <= MAX_DEPTH {
            self.stack.push(container);
        } else {
            self.flat = self.flat.saturating_add(1);
        }
    }

    fn leave(&mut self) {
        self.flush();
        if self.flat > 0 {
            self.flat = self.flat.saturating_sub(1);
            return;
        }
        match self.stack.pop() {
            Some(Container::Quote(nodes)) => self.add(Node::Quote(nodes)),
            Some(Container::List(start, items)) => self.add(Node::List { start, items }),
            Some(Container::Item(item)) => {
                if let Some(Container::List(_, items)) = self.stack.last_mut() {
                    items.push(item);
                }
            }
            None => {}
        }
    }

    /// Ends the run being read.
    fn flush(&mut self) {
        let Some((leaf, mut rich)) = self.text.take() else {
            return;
        };
        self.open_marks.clear();
        let kept = rich.text.trim_end_matches('\n').len();
        rich.text.truncate(kept);
        let verbatim = match leaf {
            Leaf::Code => true,
            #[cfg(feature = "mermaid")]
            Leaf::Diagram => true,
            Leaf::Paragraph | Leaf::Heading(_) | Leaf::Cell => false,
        };
        if !verbatim {
            annotate(&mut rich);
        }
        match leaf {
            Leaf::Paragraph if rich.text.is_empty() && rich.pictures.is_empty() => {}
            Leaf::Paragraph => self.add(paragraph(rich)),
            Leaf::Heading(level) => self.add(Node::Heading(level, rich)),
            Leaf::Code => self.add(Node::Code(rich)),
            #[cfg(feature = "mermaid")]
            Leaf::Diagram => self.add(diagram(rich)),
            Leaf::Cell => {
                let row = self.table.as_mut().and_then(|t| t.rows.last_mut());
                if let Some(row) = row.filter(|row| row.len() < MAX_COLUMNS) {
                    row.push(rich);
                }
            }
        }
    }

    fn add(&mut self, node: Node) {
        let open = self
            .stack
            .iter_mut()
            .rev()
            .find(|open| matches!(open, Container::Quote(_) | Container::Item(_)));
        match open {
            Some(Container::Quote(nodes)) => nodes.push(node),
            Some(Container::Item(item)) => item.nodes.push(node),
            _ => {
                let start = self.start;
                self.blocks.push(Block { start, node });
            }
        }
    }

    fn finish(mut self) -> Vec<Block> {
        self.flush();
        self.flat = 0;
        while !self.stack.is_empty() {
            self.leave();
        }
        if let Some(Table { align, rows }) = self.table.take() {
            self.add(Node::Table { align, rows });
        }
        for block in &mut self.blocks {
            number(&mut block.node, &mut 0, "");
        }
        self.blocks
    }
}

/// A diagram of a kind that is drawn, or code.
#[cfg(feature = "mermaid")]
fn diagram(mut rich: Rich) -> Node {
    if !crate::material::diagram::is_drawn(&rich.text) {
        return Node::Code(rich);
    }
    rich.groups.push(Group {
        range: 0..rich.text.len(),
        kind: GroupKind::Diagram,
    });
    Node::Drawn(rich)
}

/// A paragraph that is one formula on its own is that formula.
fn paragraph(rich: Rich) -> Node {
    #[cfg(feature = "math")]
    {
        let alone = |group: &Group| {
            group.range == (0..rich.text.len())
                && matches!(group.kind, GroupKind::Math { block: true, .. })
        };
        if matches!(rich.groups.as_slice(), [group] if alone(group)) {
            return Node::Drawn(rich);
        }
    }
    Node::Paragraph(rich)
}

/// Keeps only the base of each `{base|reading}` of a run, and remembers its reading. Groups
/// that touch inline code stay as written.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "offsets inside one bounded text"
)]
fn annotate(rich: &mut Rich) {
    if !rich.text.contains('|') {
        return;
    }
    let source = std::mem::take(&mut rich.text);
    // Stretches kept as written: inline code and the sources of formulas.
    let code: Vec<Range<usize>> = rich
        .marks
        .iter()
        .filter(|(_, mark)| *mark == Mark::Code)
        .map(|(range, _)| range.clone())
        .chain(rich.groups.iter().map(|group| group.range.clone()))
        .collect();
    // What was cut: where it starts in the source, and how much.
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut at = 0;
    for piece in pieces(&source) {
        match piece {
            Piece::Plain(plain) => {
                rich.text.push_str(plain);
                at += plain.len();
            }
            Piece::Group {
                base,
                reading,
                length,
                skipped,
            } => {
                let end = at + length;
                if code.iter().any(|c| c.start < end && at < c.end) {
                    rich.text.push_str(&source[at..end]);
                } else {
                    let start = rich.text.len();
                    rich.text.push_str(base);
                    rich.groups.push(Group {
                        range: start..rich.text.len(),
                        kind: GroupKind::Ruby(reading.to_owned()),
                    });
                    cuts.push((at, skipped));
                    cuts.push((at + skipped + base.len(), length - skipped - base.len()));
                }
                at = end;
            }
        }
    }
    shift(rich, &cuts);
}

/// Moves the ranges of a run back by what was cut before them.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "offsets inside one bounded text"
)]
fn shift(rich: &mut Rich, cuts: &[(usize, usize)]) {
    let moved = |offset: usize| {
        let gone: usize = cuts
            .iter()
            .map(|&(from, length)| offset.saturating_sub(from).min(length))
            .sum();
        offset - gone
    };
    for (range, _) in &mut rich.marks {
        *range = moved(range.start)..moved(range.end);
    }
    for link in &mut rich.links {
        link.range = moved(link.range.start)..moved(link.range.end);
    }
    for group in &mut rich.groups {
        // The new readings are already in the new offsets.
        if !matches!(group.kind, GroupKind::Ruby(_)) {
            group.range = moved(group.range.start)..moved(group.range.end);
        }
    }
    rich.groups.sort_by_key(|group| group.range.start);
}

/// Gives every run its number in the block and what separates it from the one before.
fn number(node: &mut Node, next: &mut usize, between: &'static str) {
    match node {
        Node::Paragraph(text) | Node::Heading(_, text) | Node::Code(text) => {
            take(text, next, between);
        }
        #[cfg(any(feature = "math", feature = "mermaid"))]
        Node::Drawn(text) => take(text, next, between),
        Node::Table { rows, .. } => {
            for row in rows {
                for (column, cell) in row.iter_mut().enumerate() {
                    take(cell, next, if column == 0 { "\n" } else { "\t" });
                }
            }
        }
        Node::Quote(nodes) => {
            for child in nodes {
                number(child, next, "\n");
            }
        }
        Node::List { items, .. } => {
            for child in items.iter_mut().flat_map(|item| &mut item.nodes) {
                number(child, next, "\n");
            }
        }
        Node::Rule => {}
    }
}

fn take(rich: &mut Rich, next: &mut usize, sep: &'static str) {
    rich.id = *next;
    rich.sep = sep;
    *next = next.saturating_add(1);
}
