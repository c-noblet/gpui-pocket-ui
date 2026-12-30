//! Rows that are swiped and rows that are reordered.

use gpui::{Context, Div, Hsla, SharedString, prelude::*};
use gpui_pocket_ui::icon::{CHECK, CLOSE};
use gpui_pocket_ui::material::{Card, ListTile, ReorderItem, ReorderList, SwipeAction, SwipeRow};
use gpui_pocket_ui::theme::Colors;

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

/// What a card and the rows in it are filled with: white on a light page.
fn white(colors: &Colors) -> Hsla {
    colors.surface_container_lowest
}

/// A card and a swiped row of the same role, so that the card keeps its corners.
fn in_a_card(cx: &mut Context<Router>) -> Card {
    let content = ListTile::new("carded", "Message in a card");
    Card::new("white-card", "Rows in a card").fill(white).child(
        SwipeRow::new("white-row", "Actions for the message in a card", content)
            .end_action(action(cx, ("white-delete", 0), "Delete", CLOSE).destructive())
            .fill(white),
    )
}

/// Rows whose actions and moves the page offers elsewhere.
fn without_buttons(router: &Router, cx: &mut Context<Router>) -> Card {
    let content = ListTile::new("swiped-bare", "Message without a button");
    let row = SwipeRow::new("bare-row", "Actions for the bare message", content)
        .end_action(action(cx, ("bare-delete", 0), "Delete", CLOSE).destructive())
        .hide_actions_button()
        .fill(white);
    let list = ReorderList::new("bare-list", "Groceries to drag", "Move up", "Move down")
        .hide_move_buttons()
        .fill(white)
        .on_move(cx.listener(|this, &(from, to): &(usize, usize), _, cx| {
            let item = this.rows.order.remove(from);
            this.rows.order.insert(to, item);
            cx.notify();
        }));
    let list = router.rows.order.iter().fold(list, |list, &name| {
        list.item(ReorderItem::new(
            name,
            format!("Drag {name}"),
            ListTile::new(SharedString::from(format!("bare-{name}")), name),
        ))
    });
    Card::new("flush-card", "Rows that fill a card")
        .padding(0.0)
        .gap(0.0)
        .fill(white)
        .child(row)
        .child(list)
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
        .child(section_label("In a card"))
        .child(in_a_card(cx))
        .child(section_label(
            "Without the buttons, in a card without padding",
        ))
        .child(without_buttons(router, cx))
        .child(section_label("Reorderable list"))
        .child(reorder(router, cx))
}
