//! Rows that are swiped and rows that are reordered.

use gpui::{Context, Div, prelude::*};
use gpui_pocket_ui::icon::{CHECK, CLOSE};
use gpui_pocket_ui::material::{ListTile, SwipeAction, SwipeRow};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
#[derive(Default)]
pub(crate) struct State {
    /// What the last swipe or button did.
    done: Option<String>,
}

fn action(
    cx: &mut Context<Router>,
    id: (&'static str, usize),
    label: &'static str,
    icon: &'static str,
) -> SwipeAction {
    let (_, row) = id;
    SwipeAction::new(
        id,
        label,
        icon,
        cx.listener(move |this, _, _, cx| {
            this.rows.done = Some(format!("{label}: message {row}"));
            cx.notify();
        }),
    )
}

/// The page.
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    let done = router
        .rows
        .done
        .clone()
        .unwrap_or_else(|| "Swipe a row, or use the button at its end".to_owned());
    column()
        .child(section_label("Swipe actions"))
        .child(done)
        .children((1..=3usize).map(|row| {
            let content = ListTile::new(("swiped", row), format!("Message {row}"))
                .supporting("Swipe right to archive, left to delete");
            SwipeRow::new(
                ("swipe-row", row),
                format!("Actions for message {row}"),
                content,
            )
            .start_action(action(cx, ("archive", row), "Archive", CHECK))
            .end_action(action(cx, ("delete", row), "Delete", CLOSE).destructive())
        }))
}
