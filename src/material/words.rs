//! Room for a label that wraps between its words and never inside one.

use gpui::{Font, FontWeight, Pixels, SharedString, TextRun, Window, px, rems};

/// The width of the longest word of `label`, at `size` rems.
pub(super) fn widest_word(label: &str, size: f32, weight: FontWeight, window: &Window) -> Pixels {
    let style = window.text_style();
    let font = Font {
        weight,
        ..style.font()
    };
    let size = rems(size).to_pixels(window.rem_size());
    label
        .split_whitespace()
        .map(|word| {
            let run = TextRun {
                len: word.len(),
                font: font.clone(),
                color: style.color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let word = SharedString::from(word.to_owned());
            window
                .text_system()
                .shape_line(word, size, &[run], None)
                .width
                .ceil()
        })
        .fold(px(0.0), Pixels::max)
}
