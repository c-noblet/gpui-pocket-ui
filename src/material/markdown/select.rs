//! What is selected, and what a copy of it gives.

use std::ops::Range;

use super::parse::Block;

/// A place in the text: top-level block, run in the block, byte in the run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Pos {
    pub(super) block: usize,
    pub(super) leaf: usize,
    pub(super) offset: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Selection {
    /// The end that stays put.
    pub(super) anchor: Pos,
    pub(super) head: Pos,
}

impl Selection {
    pub(super) fn start(&self) -> Pos {
        self.anchor.min(self.head)
    }

    pub(super) fn end(&self) -> Pos {
        self.anchor.max(self.head)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    /// The selected bytes of a run of `len` bytes.
    pub(super) fn within(&self, block: usize, leaf: usize, len: usize) -> Range<usize> {
        let at = (block, leaf);
        let (start, end) = (self.start(), self.end());
        if at < (start.block, start.leaf) || at > (end.block, end.leaf) {
            return 0..0;
        }
        let from = if at == (start.block, start.leaf) {
            start.offset.min(len)
        } else {
            0
        };
        let to = if at == (end.block, end.leaf) {
            end.offset.min(len)
        } else {
            len
        };
        from..to.max(from)
    }
}

/// The selected text, without formatting.
pub(super) fn plain_text(blocks: &[Block], selection: &Selection) -> String {
    let mut out = String::new();
    let (start, end) = (selection.start(), selection.end());
    let span = blocks.iter().enumerate().take(end.block.saturating_add(1));
    for (index, block) in span.skip(start.block) {
        let mut leaves = Vec::new();
        block.node.leaves(&mut leaves);
        let mut first = true;
        for leaf in leaves {
            let part = selection.within(index, leaf.id, leaf.text.len());
            let Some(text) = leaf.text.get(part) else {
                continue;
            };
            if (index, leaf.id) < (start.block, start.leaf)
                || (index, leaf.id) > (end.block, end.leaf)
            {
                continue;
            }
            if !out.is_empty() {
                out.push_str(if first { "\n\n" } else { leaf.sep });
            }
            first = false;
            out.push_str(text);
        }
    }
    out
}
