//! Rows that are swiped and rows that are reordered.

use gpui::{Context, Div, Hsla, SharedString, div, prelude::*};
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
    /// The rows a swipe has taken out of their list.
    gone: Vec<&'static str>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            order: vec!["Milk", "Bread", "Eggs", "Coffee"],
            done: None,
            gone: Vec::new(),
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
            ListTile::new(SharedString::from(format!("grocery-{name}")), name).action(
                format!("Note {name}"),
                cx.listener(move |this, _, _, cx| {
                    this.rows.done = Some(format!("Noted: {name}"));
                    cx.notify();
                }),
            ),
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

/// Rows whose action takes them away: one swipe takes one, also when it coasts.
fn leaving(router: &Router, cx: &mut Context<Router>) -> Div {
    let gone = &router.rows.gone;
    let rows = ["Ann", "Ben", "Cleo", "Dan", "Eve", "Finn"]
        .into_iter()
        .filter(|name| !gone.contains(name))
        .map(|name| {
            let id = |part: &str| SharedString::from(format!("{part}-{name}"));
            let delete = cx.listener(move |this: &mut Router, _, _, cx| {
                this.rows.gone.push(name);
                cx.notify();
            });
            let action = SwipeAction::new(id("remove"), "Remove", CLOSE, delete).destructive();
            let content = ListTile::new(id("guest"), name);
            SwipeRow::new(id("leaving"), format!("Actions for {name}"), content).end_action(action)
        });
    div()
        .flex()
        .flex_col()
        .child(format!("Removed: {}", gone.join(", ")))
        .children(rows)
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
    let row = SwipeRow::tile("bare-row", "Actions for the bare message", content)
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
        list.item(ReorderItem::tile(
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
            SwipeRow::tile(
                ("swipe-row", row),
                format!("Actions for message {row}"),
                content,
            )
            .start_action(action(cx, ("archive", row), "Archive", CHECK))
            .end_action(action(cx, ("delete", row), "Delete", CLOSE).destructive())
        }))
        .child(section_label("Rows that go away"))
        .child(leaving(router, cx))
        .child(section_label("In a card"))
        .child(in_a_card(cx))
        .child(section_label(
            "Without the buttons, in a card without padding",
        ))
        .child(without_buttons(router, cx))
        .child(section_label("Reorderable list"))
        .child(reorder(router, cx))
}
