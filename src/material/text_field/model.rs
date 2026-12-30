//! The editing model of the text field: text, selection and composition. It knows nothing about
//! the screen. Offsets are UTF-8 bytes on character boundaries; the `_utf16` methods are the
//! keyboard's edge. Caret moves and deletion go by grapheme.
//!
//! It holds secrets too, so it is not `Debug`.

use std::ops::Range;

use icu_segmenter::options::WordBreakInvariantOptions;
use icu_segmenter::{WordSegmenter, WordSegmenterBorrowed};
use unicode_segmentation::UnicodeSegmentation;

/// What one mask character stands for in [`Editor::text_utf16`] of a secret.
const MASK: char = '•';

/// Where words end. Without the `word-dictionaries` feature, text that needs a dictionary or a
/// model (Japanese, Chinese, Thai, Khmer, Lao, Burmese) is not cut into its words.
fn word_segmenter() -> WordSegmenterBorrowed<'static> {
    let options = WordBreakInvariantOptions::default();
    #[cfg(feature = "word-dictionaries")]
    return WordSegmenter::new_dictionary(options);
    #[cfg(not(feature = "word-dictionaries"))]
    return WordSegmenter::new_for_non_complex_scripts(options);
}

/// The word at `offset`, which must be a character boundary. Empty on blank space away from a
/// word.
pub(crate) fn word_at(text: &str, offset: usize) -> Range<usize> {
    let segmenter = word_segmenter();
    let mut start = 0;
    let mut previous = None;
    for (end, _) in segmenter.segment_str(text).iter_with_word_type() {
        if end == 0 {
            continue;
        }
        let segment = start..end;
        let blank = text[segment.clone()].trim().is_empty();
        if offset < end {
            return match (blank, previous) {
                (false, _) => segment,
                (true, Some(word)) if offset == start => word,
                (true, _) => offset..offset,
            };
        }
        previous = (!blank).then_some(segment);
        start = end;
    }
    previous.unwrap_or(offset..offset)
}

#[derive(Default)]
pub(super) struct Editor {
    text: String,
    /// The end of the selection that stays put.
    anchor: usize,
    /// The caret: the end of the selection that moves.
    head: usize,
    /// What the keyboard is still composing.
    composing: Option<Range<usize>>,
    single_line: bool,
}

impl Editor {
    pub(super) fn new(single_line: bool) -> Self {
        Self {
            single_line,
            ..Self::default()
        }
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub(super) fn caret(&self) -> usize {
        self.head
    }

    pub(super) fn is_reversed(&self) -> bool {
        self.head < self.anchor
    }

    pub(super) fn composing(&self) -> Option<Range<usize>> {
        self.composing.clone()
    }

    pub(super) fn selected_text(&self) -> &str {
        &self.text[self.selection()]
    }

    /// Replaces the whole text, caret at the end.
    pub(super) fn set_text(&mut self, text: &str) {
        self.text = self.clean(text);
        self.composing = None;
        self.place(self.text.len());
    }

    /// Selects from `anchor` to `head`; both are moved to character boundaries.
    pub(super) fn select(&mut self, anchor: usize, head: usize) {
        self.anchor = self.floor(anchor);
        self.head = self.floor(head);
    }

    pub(super) fn place(&mut self, offset: usize) {
        self.select(offset, offset);
    }

    pub(super) fn select_all(&mut self) {
        self.select(0, self.text.len());
    }

    /// What the user does, not the keyboard: replaces the selection and ends a composition.
    pub(super) fn insert(&mut self, text: &str) {
        self.composing = None;
        let range = self.selection();
        let inserted = self.splice(range.clone(), text);
        self.place(range.start.saturating_add(inserted));
    }

    /// Deletes the selection, or the grapheme before the caret.
    pub(super) fn delete_backward(&mut self) {
        if self.anchor == self.head {
            self.anchor = self.before(self.head);
        }
        self.insert("");
    }

    /// Deletes the selection, or the grapheme after the caret.
    pub(super) fn delete_forward(&mut self) {
        if self.anchor == self.head {
            self.anchor = self.after(self.head);
        }
        self.insert("");
    }

    /// One grapheme to the left; `extend` keeps the anchor.
    pub(super) fn left(&mut self, extend: bool) {
        let target = if extend || self.anchor == self.head {
            self.before(self.head)
        } else {
            self.selection().start
        };
        self.move_to(target, extend);
    }

    /// One grapheme to the right; `extend` keeps the anchor.
    pub(super) fn right(&mut self, extend: bool) {
        let target = if extend || self.anchor == self.head {
            self.after(self.head)
        } else {
            self.selection().end
        };
        self.move_to(target, extend);
    }

    /// To the start of the word before the caret.
    pub(super) fn word_left(&mut self, extend: bool) {
        let target = self
            .words()
            .map(|word| word.start)
            .take_while(|start| *start < self.head)
            .last();
        self.move_to(target.unwrap_or(0), extend);
    }

    /// To the end of the word after the caret.
    pub(super) fn word_right(&mut self, extend: bool) {
        let target = self
            .words()
            .map(|word| word.end)
            .find(|end| *end > self.head);
        self.move_to(target.unwrap_or(self.text.len()), extend);
    }

    /// The segments that are not blank.
    fn words(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        let segmenter = word_segmenter();
        let ends: Vec<usize> = segmenter.segment_str(&self.text).collect();
        let mut start = 0;
        ends.into_iter().filter_map(move |end| {
            let segment = start..end;
            start = end;
            (!self.text[segment.clone()].trim().is_empty()).then_some(segment)
        })
    }

    pub(super) fn move_to(&mut self, offset: usize, extend: bool) {
        self.head = self.floor(offset);
        if !extend {
            self.anchor = self.head;
        }
    }

    /// The word at `offset`. Empty on blank space that follows no word.
    pub(super) fn word_at(&self, offset: usize) -> Range<usize> {
        word_at(&self.text, self.floor(offset))
    }

    // The keyboard's edge, in UTF-16.

    /// A keyboard commit. Without a range it replaces the composition, else the selection. A range
    /// outside the composition leaves the composition as it is.
    pub(super) fn replace_utf16(&mut self, range: Option<Range<usize>>, text: &str) {
        let asked = range.is_some();
        let mut range = self.target(range);
        // A keyboard's delete counts in UTF-16 units or code points: never leave part of a grapheme.
        if asked && text.is_empty() && !range.is_empty() {
            range = self.grapheme_floor(range.start)..self.grapheme_ceil(range.end);
        }
        let kept = self
            .composing
            .take()
            .filter(|composed| range.end <= composed.start || range.start >= composed.end);
        let inserted = self.splice(range.clone(), text);
        self.composing = kept.map(|composed| {
            if composed.start >= range.end {
                let moved = |at: usize| at.saturating_sub(range.len()).saturating_add(inserted);
                moved(composed.start)..moved(composed.end)
            } else {
                composed
            }
        });
        self.place(range.start.saturating_add(inserted));
    }

    /// A composition update; `selected` is relative to the composed text.
    pub(super) fn compose_utf16(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
    ) {
        let range = self.target(range);
        let inserted = self.splice(range.clone(), text);
        let composed = range.start..range.start.saturating_add(inserted);
        self.composing = (inserted > 0).then(|| composed.clone());
        match selected {
            Some(selected) => {
                let base = self.to_utf16(composed.start);
                let limit = self.to_utf16(composed.end);
                let at = |offset: usize| self.byte_at(base.saturating_add(offset).min(limit));
                let (anchor, head) = (at(selected.start), at(selected.end));
                self.select(anchor, head);
            }
            None => self.place(composed.end),
        }
    }

    /// Ends the composition and keeps its text.
    pub(super) fn unmark(&mut self) {
        self.composing = None;
    }

    pub(super) fn select_utf16(&mut self, range: Range<usize>) {
        let (start, end) = (self.byte_at(range.start), self.byte_at(range.end));
        self.select(start, end);
    }

    pub(super) fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.to_utf16(range.start)..self.to_utf16(range.end)
    }

    /// Never splits a character: the start moves back and the end forward.
    pub(super) fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        let start = self.byte_at(range.start);
        let mut end = self.byte_at(range.end);
        if self.to_utf16(end) < range.end {
            end = self.text[end..]
                .chars()
                .next()
                .map_or(end, |next| end.saturating_add(next.len_utf8()));
        }
        start..end.max(start)
    }

    /// The text of a UTF-16 range. A secret is masked, one mark per UTF-16 unit, so that offsets
    /// still hold and nothing leaves the model.
    pub(super) fn text_utf16(&self, range: &Range<usize>, secret: bool) -> String {
        let text = &self.text[self.range_from_utf16(range)];
        if secret {
            std::iter::repeat_n(MASK, text.encode_utf16().count()).collect()
        } else {
            text.to_owned()
        }
    }

    pub(super) fn len_utf16(&self) -> usize {
        self.to_utf16(self.text.len())
    }

    fn to_utf16(&self, offset: usize) -> usize {
        self.text[..self.floor(offset)].encode_utf16().count()
    }

    /// The last character boundary at or before the UTF-16 offset.
    fn byte_at(&self, offset: usize) -> usize {
        let mut units = 0_usize;
        for (at, ch) in self.text.char_indices() {
            units = units.saturating_add(ch.len_utf16());
            if units > offset {
                return at;
            }
        }
        self.text.len()
    }

    fn target(&self, range: Option<Range<usize>>) -> Range<usize> {
        range
            .map(|range| self.range_from_utf16(&range))
            .or_else(|| self.composing.clone())
            .unwrap_or_else(|| self.selection())
    }

    /// Returns how many bytes were put in.
    fn splice(&mut self, range: Range<usize>, text: &str) -> usize {
        let text = self.clean(text);
        self.text.replace_range(range, &text);
        text.len()
    }

    fn clean(&self, text: &str) -> String {
        if self.single_line {
            text.replace("\r\n", " ").replace(['\n', '\r'], " ")
        } else {
            text.replace("\r\n", "\n")
        }
    }

    fn floor(&self, offset: usize) -> usize {
        let mut offset = offset.min(self.text.len());
        while !self.text.is_char_boundary(offset) {
            offset = offset.saturating_sub(1);
        }
        offset
    }

    /// The last grapheme boundary at or before `offset`.
    pub(super) fn grapheme_floor(&self, offset: usize) -> usize {
        if offset >= self.text.len() {
            return self.text.len();
        }
        self.text
            .grapheme_indices(true)
            .map(|(at, _)| at)
            .take_while(|at| *at <= offset)
            .last()
            .unwrap_or(0)
    }

    fn grapheme_ceil(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .map(|(at, _)| at)
            .find(|at| *at >= offset)
            .unwrap_or(self.text.len())
    }

    /// The grapheme boundary before `offset`.
    pub(super) fn before(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .map(|(at, _)| at)
            .take_while(|at| *at < offset)
            .last()
            .unwrap_or(0)
    }

    /// The grapheme boundary after `offset`.
    pub(super) fn after(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .map(|(at, _)| at)
            .find(|at| *at > offset)
            .unwrap_or(self.text.len())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::arithmetic_side_effects, reason = "small test counts")]

    use super::*;

    fn editor(text: &str) -> Editor {
        let mut editor = Editor::new(false);
        editor.set_text(text);
        editor
    }

    /// `|` marks the caret, `[...]` the selection, `_..._` the composition.
    fn show(editor: &Editor) -> String {
        let mut out = editor.text.clone();
        let selection = editor.selection();
        let mut marks = if selection.is_empty() {
            vec![(selection.start, "|")]
        } else {
            vec![(selection.end, "]"), (selection.start, "[")]
        };
        if let Some(composed) = editor.composing() {
            marks.push((composed.end, "_"));
            marks.push((composed.start, "_"));
        }
        marks.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        for (at, mark) in marks {
            out.insert_str(at, mark);
        }
        out
    }

    #[test]
    fn a_composition_is_replaced_until_committed() {
        let mut e = editor("I ");
        e.compose_utf16(None, "h", Some(1..1));
        e.compose_utf16(None, "he", Some(2..2));
        assert_eq!(show(&e), "I _he_|");
        e.replace_utf16(None, "hello ");
        e.unmark();
        assert_eq!(show(&e), "I hello |");
    }

    #[test]
    fn a_japanese_conversion_replaces_the_kana() {
        let mut e = editor("");
        e.compose_utf16(None, "にほんご", Some(4..4));
        e.compose_utf16(None, "日本語", Some(3..3));
        e.replace_utf16(None, "日本語");
        assert_eq!(show(&e), "日本語|");
    }

    #[test]
    fn deleting_inside_a_composition_loses_nothing_else() {
        let mut e = editor("ab");
        e.compose_utf16(None, "にほ", Some(2..2));
        e.compose_utf16(None, "に", Some(1..1));
        e.compose_utf16(None, "", None);
        assert_eq!(show(&e), "ab|");
    }

    #[test]
    fn autocorrection_after_a_space_replaces_the_word_once() {
        let mut e = editor("bonjuor ");
        e.replace_utf16(Some(0..7), "bonjour");
        assert_eq!(e.text(), "bonjour ");
    }

    #[test]
    fn a_range_outside_the_composition_keeps_it() {
        let mut e = editor("teh ");
        e.compose_utf16(None, "cat", None);
        e.replace_utf16(Some(0..3), "these");
        assert_eq!(e.text(), "these cat");
        assert_eq!(e.composing(), Some(6..9));
        // The next update still replaces the composition only.
        e.compose_utf16(None, "cats", None);
        assert_eq!(e.text(), "these cats");
    }

    #[test]
    fn a_range_after_the_composition_keeps_it_too() {
        let mut e = editor("");
        e.compose_utf16(None, "ab", None);
        e.replace_utf16(Some(2..2), "c");
        assert_eq!((e.text(), e.composing()), ("abc", Some(0..2)));
    }

    #[test]
    fn deletion_takes_one_grapheme() {
        for grapheme in ["é", "e\u{301}", "👨‍👩‍👧", "🇫🇷", "語"] {
            let mut e = editor(&format!("a{grapheme}"));
            e.delete_backward();
            assert_eq!(show(&e), "a|", "{grapheme}");
            let mut after = editor(&format!("{grapheme}a"));
            after.place(0);
            after.delete_forward();
            assert_eq!(show(&after), "|a", "{grapheme}");
        }
    }

    #[test]
    fn the_caret_moves_over_whole_graphemes() {
        let mut e = editor("a👨‍👩‍👧b");
        e.left(false);
        e.left(false);
        assert_eq!(e.caret(), 1);
        e.right(true);
        assert_eq!(e.selected_text(), "👨‍👩‍👧");
    }

    #[test]
    fn utf16_offsets_never_split_an_emoji() {
        let mut e = editor("a😀b");
        assert_eq!(e.len_utf16(), 4);
        e.select_utf16(1..3);
        assert_eq!(e.selected_text(), "😀");
        // Half of the surrogate pair takes the whole character.
        e.replace_utf16(Some(2..3), "x");
        assert_eq!(e.text(), "axb");
        assert_eq!(editor("ab").text_utf16(&(0..usize::MAX), false), "ab");
    }

    #[test]
    fn a_composed_selection_counts_in_utf16() {
        let mut e = editor("é");
        e.compose_utf16(None, "😀a", Some(2..2));
        assert_eq!(show(&e), "é_😀|a_");
    }

    #[test]
    fn a_secret_gives_the_keyboard_marks_only() {
        let text = editor("k😀").text_utf16(&(0..usize::MAX), true);
        assert_eq!(text, "•••");
    }

    #[test]
    fn typing_replaces_the_selection() {
        let mut e = editor("one two");
        e.select(0, 3);
        e.insert("1");
        assert_eq!(show(&e), "1| two");
    }

    #[test]
    fn a_single_line_takes_no_line_break() {
        let mut e = Editor::new(true);
        e.insert("a\r\nb\nc");
        assert_eq!(e.text(), "a b c");
    }

    /// What a double tap on the first `at` takes.
    fn word(text: &str, at: &str) -> String {
        let e = editor(text);
        e.text()[e.word_at(text.find(at).expect("in text"))].to_owned()
    }

    /// Where ctrl+right takes the caret, from the start to the end.
    fn stops(text: &str) -> Vec<usize> {
        let mut e = editor(text);
        e.place(0);
        let mut stops = Vec::new();
        while e.caret() < text.len() {
            e.word_right(false);
            stops.push(e.caret());
        }
        stops
    }

    #[cfg(feature = "word-dictionaries")]
    #[test]
    fn dictionaries_find_japanese_chinese_and_thai_words() {
        assert_eq!(word("東京に住んでいます", "京"), "東京");
        assert_eq!(word("私は日本語を勉強します", "本"), "日本語");
        assert_eq!(word("私は日本語を勉強します", "強"), "勉強");
        assert_eq!(word("我喜欢学习中文。", "欢"), "喜欢");
        assert_eq!(word("ฉันชอบกินข้าว", "ชอบ"), "ชอบ");
        assert_eq!(stops("我喜欢学习中文。").len(), 5);
    }

    #[cfg(not(feature = "word-dictionaries"))]
    #[test]
    fn without_dictionaries_a_run_of_japanese_chinese_or_thai_is_one_word() {
        for text in ["東京に住んでいます", "私は日本語を勉強します", "ฉันชอบกินข้าว"]
        {
            let middle = text.char_indices().nth(4).expect("long enough").0;
            let e = editor(text);
            assert_eq!(e.word_at(middle), 0..text.len(), "{text}");
            assert_eq!(stops(text), [text.len()], "{text}");
        }
        assert_eq!(word("我喜欢学习中文。", "欢"), "我喜欢学习中文");
        // Katakana, Latin letters with digits, and punctuation are still cut apart.
        let mixed = "コンピューターで123abcを使う。";
        assert_eq!(word(mixed, "ピ"), "コンピューター");
        assert_eq!(word(mixed, "2"), "123abc");
        assert_eq!(word(mixed, "使"), "を使う");
    }

    #[test]
    fn a_word_is_found_in_french() {
        assert_eq!(word("l'élève a réécrit", "lève"), "l'élève");
        assert_eq!(
            word("l'e\u{301}le\u{300}ve ici", "ve"),
            "l'e\u{301}le\u{300}ve"
        );
        assert_eq!(word("ok 👍 done", "👍"), "👍");
    }

    #[test]
    fn at_the_end_of_a_word_the_word_is_taken_and_blank_space_gives_nothing() {
        let e = editor("one   two");
        assert_eq!(e.word_at(3), 0..3);
        assert_eq!(e.word_at(4), 4..4);
        assert_eq!(e.word_at(9), 6..9);
        assert_eq!(editor("").word_at(0), 0..0);
    }

    /// Xorshift with a fixed seed: the same walk on every run.
    struct Random(u64);

    impl Random {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 % u64::try_from(n).expect("small")).expect("small")
        }
    }

    const PIECES: [&str; 14] = [
        "a",
        " ",
        "é",
        "\u{301}",
        "👨‍👩‍👧",
        "\u{200d}",
        "🇫",
        "🇷",
        "❤️",
        "日本",
        "に",
        "\r",
        "\n",
        "",
    ];

    fn boundaries(text: &str) -> Vec<usize> {
        let mut all: Vec<usize> = text.grapheme_indices(true).map(|(at, _)| at).collect();
        all.push(text.len());
        all
    }

    /// The keyboard's delete: what goes starts and ends on a grapheme of what was.
    fn keyboard_delete(e: &mut Editor, asked: Range<usize>) {
        let before = e.text.clone();
        e.unmark();
        let taken = e.range_from_utf16(&asked);
        e.replace_utf16(Some(asked), "");
        if taken.is_empty() {
            return;
        }
        let all = boundaries(&before);
        let cut = |start: usize, end: usize| {
            start <= taken.start
                && taken.end <= end
                && e.text == format!("{}{}", &before[..start], &before[end..])
        };
        let whole = all
            .iter()
            .any(|&start| all.iter().any(|&end| cut(start, end)));
        assert!(whole, "{before:?} {taken:?} -> {:?}", e.text);
    }

    fn step(e: &mut Editor, random: &mut Random) {
        let units = e.len_utf16() + 3;
        let some = |from: &mut Random| {
            let start = from.below(units);
            start..start + from.below(4)
        };
        let range = (random.below(2) == 0).then(|| some(random));
        let piece = PIECES[random.below(PIECES.len())];
        match random.below(14) {
            0 => e.insert(piece),
            1 => e.replace_utf16(range, piece),
            2 => {
                let selected = (random.below(2) == 0).then(|| some(random));
                e.compose_utf16(range, piece, selected);
            }
            3 => e.delete_backward(),
            4 => e.delete_forward(),
            5 => e.left(random.below(2) == 0),
            6 => e.right(random.below(2) == 0),
            7 => e.word_left(random.below(2) == 0),
            8 => e.word_right(random.below(2) == 0),
            9 => e.select_utf16(some(random)),
            10 => e.select(random.below(units * 4), random.below(units * 4)),
            11 => assert!(e.word_at(random.below(units * 4)).end <= e.text.len()),
            12 => e.unmark(),
            _ => keyboard_delete(e, some(random)),
        }
        if e.text.len() > 200 {
            e.set_text("");
        }
    }

    #[test]
    fn random_edits_keep_offsets_on_boundaries() {
        let mut random = Random(0x9E37_79B9_7F4A_7C15);
        for run in 0..1500 {
            let mut e = Editor::new(run % 2 == 0);
            for _ in 0..120 {
                step(&mut e, &mut random);
                let composed = e.composing().unwrap_or(0..0);
                for at in [e.anchor, e.head, composed.start, composed.end] {
                    assert!(e.text.is_char_boundary(at), "{at} in {:?}", e.text);
                }
                let marks = e.text_utf16(&(0..usize::MAX), true);
                assert!(marks.chars().all(|c| c == MASK));
                assert_eq!(marks.chars().count(), e.len_utf16());
                assert!(!e.single_line || !e.text.contains(['\n', '\r']));
            }
        }
    }
}
