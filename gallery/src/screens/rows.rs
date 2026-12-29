//! Rows that are swiped and rows that are reordered.

use gpui::{Context, Div, SharedString, prelude::*};
use gpui_pocket_ui::icon::{CHECK, CLOSE};
use gpui_pocket_ui::material::{ListTile, ReorderItem, ReorderList, SwipeAction, SwipeRow};

use super::Router;
use crate::common::{column, section_label};

/// What the page changes.
pub(crate) struct State {
    /// The order of the reorderable list.
    order: Vec<&'static str>,
    /// What the last swipe or button did.
    done: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            order: vec!["Milk", "Bread", "Eggs", "Coffee"],
            done: None,
        }
    }
}

fn reorder(router: &Router, cx: &mut Context<Router>) -> ReorderList {
    let list = ReorderList::new("groceries", "Groceries", "Move up", "Move down").on_move(
        cx.listener(|this, &(from, to): &(usize, usize), _, cx| {
            let item = this.rows.order.remove(from);
            this.rows.order.insert(to, item);
            cx.notify();
        }),
    );
    router.rows.order.iter().fold(list, |list, &name| {
        list.item(ReorderItem::new(
            name,
            format!("Reorder {name}"),
            ListTile::new(SharedString::from(format!("grocery-{name}")), name),
        ))
    })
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
        .child(section_label("Reorderable list"))
        .child(reorder(router, cx))
}
