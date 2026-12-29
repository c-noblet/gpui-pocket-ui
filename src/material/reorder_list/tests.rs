use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    Context, IntoElement, Render, TestAppContext, TouchPhase, VisualTestContext, Window, div,
    point, px,
};

use super::*;
use crate::material::conformance;
use crate::material::list_tile::ListTile;
use crate::test_support::{drag, open, press, touch, touch_tap, tree};

struct Page {
    order: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let order = self.order.clone();
        let list = ReorderList::new("list", "Groceries", "Move up", "Move down").on_move(
            cx.listener(move |_, &(from, to): &(usize, usize), _, cx| {
                let mut order = order.borrow_mut();
                let item = order.remove(from);
                order.insert(to, item);
                cx.notify();
            }),
        );
        let list = self.order.borrow().iter().fold(list, |list, &name| {
            let tile = ListTile::new(SharedString::from(format!("tile-{name}")), name);
            list.item(ReorderItem::new(name, format!("Reorder {name}"), tile))
        });
        div()
            .id("page")
            .w(px(360.0))
            .h(px(400.0))
            .overflow_y_scroll()
            .child(list)
            .child(div().h(px(900.0)))
    }
}

fn page(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<&'static str>>>, &mut VisualTestContext) {
    let order = Rc::new(RefCell::new(vec!["Milk", "Bread", "Eggs"]));
    let (_, cx) = open(cx, |_, _| Page {
        order: order.clone(),
    });
    (order, cx)
}

#[gpui::test]
fn dragging_the_handle_moves_the_row_and_not_the_page(cx: &mut TestAppContext) {
    let (order, cx) = page(cx);
    let top = cx.debug_bounds("list").unwrap().top();
    let row = cx.debug_bounds("Milk").unwrap().size.height;
    let from = cx.debug_bounds("Milk-handle").unwrap().center();
    drag(cx, from, point(px(0.0), row * 2.2));
    cx.run_until_parked();
    assert_eq!(*order.borrow(), ["Bread", "Eggs", "Milk"]);
    assert_eq!(cx.debug_bounds("list").unwrap().top(), top);
}

#[gpui::test]
fn the_others_step_aside_while_it_is_held(cx: &mut TestAppContext) {
    let (order, cx) = page(cx);
    let row = cx.debug_bounds("Milk").unwrap().size.height;
    let bread = cx.debug_bounds("Bread-front").unwrap().top();
    let from = cx.debug_bounds("Milk-handle").unwrap().center();
    touch(cx, TouchPhase::Started, from);
    touch(cx, TouchPhase::Moved, from + point(px(0.0), row * 1.2));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("Bread-front").unwrap().top(), bread - row);
    touch(cx, TouchPhase::Cancelled, from);
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("Bread-front").unwrap().top(), bread);
    assert_eq!(*order.borrow(), ["Milk", "Bread", "Eggs"]);
}

#[gpui::test]
fn a_swipe_elsewhere_scrolls_the_page(cx: &mut TestAppContext) {
    let (order, cx) = page(cx);
    let top = cx.debug_bounds("list").unwrap().top();
    let from = cx.debug_bounds("tile-Bread").unwrap().center();
    drag(cx, from, point(px(0.0), px(-100.0)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("list").unwrap().top() < top);
    assert_eq!(*order.borrow(), ["Milk", "Bread", "Eggs"]);
}

#[gpui::test]
fn a_tap_on_the_handle_shows_the_move_buttons(cx: &mut TestAppContext) {
    let (order, cx) = page(cx);
    assert!(cx.debug_bounds("Milk-down").is_none());
    touch_tap(cx, "Milk-handle");
    cx.run_until_parked();
    touch_tap(cx, "Milk-down");
    cx.run_until_parked();
    assert_eq!(*order.borrow(), ["Bread", "Milk", "Eggs"]);
    let nodes = tree(cx);
    assert_eq!(conformance::node(&nodes, "Groceries")["role"], "List");
    assert_eq!(conformance::node(&nodes, "Reorder Milk")["role"], "Button");
    assert_eq!(conformance::node(&nodes, "Move up")["role"], "Button");
}

#[gpui::test]
fn the_keyboard_moves_a_row(cx: &mut TestAppContext) {
    let (order, cx) = page(cx);
    // The tiles have no action: the first stop is the first handle.
    press(cx, "tab");
    press(cx, "down");
    cx.run_until_parked();
    assert_eq!(*order.borrow(), ["Bread", "Milk", "Eggs"]);
    // The focus stays with the row.
    press(cx, "down");
    cx.run_until_parked();
    assert_eq!(*order.borrow(), ["Bread", "Eggs", "Milk"]);
    press(cx, "enter");
    cx.run_until_parked();
    assert!(cx.debug_bounds("Milk-up").is_some());
}
