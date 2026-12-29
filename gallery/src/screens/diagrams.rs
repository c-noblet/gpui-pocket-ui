//! Mermaid diagrams in Markdown. Without the `mermaid` feature they show as code.

use gpui::{Div, Entity, div, prelude::*};
use gpui_pocket_ui::material::Markdown;

/// The lesson of the page.
pub const LESSON: &str = include_str!("diagrams.md");

/// The page.
pub(crate) fn render(lesson: &Entity<Markdown>) -> Div {
    div().p_4().child(lesson.clone())
}
