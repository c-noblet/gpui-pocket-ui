//! Text with readings above some of its groups, such as furigana above kanji.
//!
//! ```rust,ignore
//! Ruby::new("word", "漢字", "かんじ").then("を").then_ruby("読", "よ").then("む")
//! Ruby::parse("phrase", "{漢字|かんじ}を{読|よ}む")
//! ```
//!
//! Lines break between groups, never inside one. A screen reader hears a group once, as its
//! reading. It takes the text size, line height and color of its parent.

use gpui::accesskit::Role;
use gpui::{App, ElementId, SharedString, TextAlign, Window, div, prelude::*};

use super::flow::{Atom, AtomKind, Content, Flow};
use crate::theme::Theme;

/// A base or a reading longer than this, in characters, is not a group.
pub(crate) const MAX_PART: usize = 40;

/// One stretch of the source: plain text, or a group and its reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Piece<'a> {
    Plain(&'a str),
    Group {
        base: &'a str,
        reading: &'a str,
        /// Bytes of the whole group in the source.
        length: usize,
        /// Bytes of the source before the base.
        skipped: usize,
    },
}

fn fits(part: &str) -> bool {
    !part.trim().is_empty()
        && part.chars().take(MAX_PART + 1).count() <= MAX_PART
        && !part.contains(['{', '}', '|', '<', '>', '\n'])
}

/// The group `text` starts with.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "offsets inside one bounded text"
)]
fn group(text: &str) -> Option<Piece<'_>> {
    let (open, close) = if text.starts_with("{{") {
        (2, "}}")
    } else {
        (1, "}")
    };
    let inner = text.get(open..)?;
    let end = inner.find(['}', '{', '\n'])?;
    let (base, reading) = inner.get(..end)?.split_once('|')?;
    let closed = inner.get(end..)?.starts_with(close);
    (closed && fits(base) && fits(reading)).then(|| Piece::Group {
        base: base.trim(),
        reading: reading.trim(),
        length: open + end + close.len(),
        skipped: open + base.len() - base.trim_start().len(),
    })
}

/// Splits `{base|reading}`, also written `{{base|reading}}`, out of `source`. What is not well
/// formed stays plain.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "offsets inside one bounded text"
)]
pub(crate) fn pieces(source: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let (mut plain, mut at) = (0, 0);
    while let Some(found) = source.get(at..).and_then(|rest| rest.find('{')) {
        let start = at + found;
        match group(&source[start..]) {
            Some(group @ Piece::Group { length, .. }) => {
                if plain < start {
                    out.push(Piece::Plain(&source[plain..start]));
                }
                out.push(group);
                at = start + length;
                plain = at;
            }
            Some(Piece::Plain(_)) => at = start + 1,
            None => at = start + 1,
        }
    }
    if plain < source.len() {
        out.push(Piece::Plain(&source[plain..]));
    }
    out
}

/// A line or paragraph with readings.
#[derive(IntoElement)]
pub struct Ruby {
    id: ElementId,
    /// The base text.
    text: String,
    atoms: Vec<Atom>,
}

impl Ruby {
    fn empty(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: String::new(),
            atoms: Vec::new(),
        }
    }

    /// `base` with `reading` above it.
    pub fn new(id: impl Into<ElementId>, base: &str, reading: &str) -> Self {
        Self::empty(id).then_ruby(base, reading)
    }

    /// From a source with `{base|reading}` groups.
    pub fn parse(id: impl Into<ElementId>, source: &str) -> Self {
        pieces(source)
            .into_iter()
            .fold(Self::empty(id), |ruby, piece| match piece {
                Piece::Plain(text) => ruby.then(text),
                Piece::Group { base, reading, .. } => ruby.then_ruby(base, reading),
            })
    }

    /// Add text without a reading.
    pub fn then(mut self, text: &str) -> Self {
        self.text.push_str(text);
        self
    }

    /// Add a group and its reading.
    pub fn then_ruby(mut self, base: &str, reading: &str) -> Self {
        let start = self.text.len();
        self.text.push_str(base);
        if !base.is_empty() && !reading.is_empty() {
            self.atoms.push(Atom {
                range: start..self.text.len(),
                kind: AtomKind::Ruby(SharedString::from(reading.to_owned())),
            });
        }
        self
    }

    /// The text without the readings, as a copy of it would be.
    pub fn base_text(&self) -> &str {
        &self.text
    }

    /// What a screen reader says: each group once, as its reading.
    pub fn spoken(&self) -> String {
        spoken(&self.text, &self.atoms)
    }
}

/// `text` with each reading in place of its group.
pub(crate) fn spoken(text: &str, atoms: &[Atom]) -> String {
    let mut out = String::new();
    let mut at = 0;
    for atom in atoms {
        #[cfg_attr(
            not(any(feature = "math", feature = "mermaid")),
            expect(
                clippy::infallible_destructuring_match,
                reason = "readings are not the only groups"
            )
        )]
        let reading = match &atom.kind {
            AtomKind::Ruby(reading) => reading,
            #[cfg(any(feature = "math", feature = "mermaid"))]
            AtomKind::Drawing(_) => continue,
        };
        out.push_str(&text[at..atom.range.start]);
        out.push_str(reading);
        at = atom.range.end;
    }
    out.push_str(&text[at..]);
    out
}

impl RenderOnce for Ruby {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let label = self.spoken();
        let text = SharedString::from(self.text);
        let atoms = self.atoms;
        let flow = Flow::new(move |shaping, _| {
            let style = shaping.text_style();
            let rem = shaping.rem_size();
            Content {
                runs: vec![style.to_run(text.len())],
                font_size: style.font_size.to_pixels(rem),
                line_height: style.line_height_in_pixels(rem),
                text,
                atoms,
                align: TextAlign::Left,
                reading: colors.on_surface_variant,
            }
        });
        div()
            .id(self.id)
            .debug_selector(|| "ruby".to_owned())
            .role(Role::Label)
            .aria_label(label)
            .w_full()
            .min_w_0()
            .child(flow)
    }
}

#[cfg(test)]
mod tests;
