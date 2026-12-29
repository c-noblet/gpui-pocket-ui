//! Readings above the characters, alone and in Markdown.

use gpui::{Div, Entity, div, prelude::*};
use gpui_pocket_ui::material::{Markdown, Ruby};

/// The lesson of the page.
pub const LESSON: &str = include_str!("readings.md");

/// The page.
pub(crate) fn render(lesson: &Entity<Markdown>) -> Div {
    div()
        .p_4()
        .flex()
        .flex_col()
        .gap_4()
        .child(Ruby::new("word", "日本語", "にほんご"))
        .child(div().text_2xl().child(Ruby::parse(
            "phrase",
            "{毎朝|まいあさ}、{駅|えき}まで{歩|ある}いて{新聞|しんぶん}を{買|か}います。",
        )))
        .child(lesson.clone())
}
