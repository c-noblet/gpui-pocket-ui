//! Room that text takes: on one line, or wrapped between its words and never inside one.

use gpui::{Font, FontWeight, Pixels, SharedString, TextRun, Window, px, rems};

/// The width of `text` on one line, at `size` rems.
pub(super) fn line_width(text: &str, size: f32, weight: FontWeight, window: &Window) -> Pixels {
    let style = window.text_style();
    let run = TextRun {
        len: text.len(),
        font: Font {
            weight,
            ..style.font()
        },
        color: style.color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let size = rems(size).to_pixels(window.rem_size());
    let text = SharedString::from(text.to_owned());
    window
        .text_system()
        .shape_line(text, size, &[run], None)
        .width
        .ceil()
}

/// The width of the longest word of `label`, at `size` rems.
pub(super) fn widest_word(label: &str, size: f32, weight: FontWeight, window: &Window) -> Pixels {
    label
        .split_whitespace()
        .map(|word| line_width(word, size, weight, window))
        .fold(px(0.0), Pixels::max)
}
