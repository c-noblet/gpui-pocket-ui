use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    ClickEvent, Context, IntoElement, Render, TestAppContext, TouchPhase, VisualTestContext,
    Window, div, point, px,
};

use super::*;
use crate::a11y::probe;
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

struct Own {
    moved: Rc<RefCell<Vec<(usize, usize)>>>,
}

impl Render for Own {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let moved = self.moved.clone();
        let item = |name: &'static str| {
            let tile = ListTile::new(SharedString::from(format!("tile-{name}")), name);
            ReorderItem::new(name, format!("Reorder {name}"), tile)
        };
        let list = ReorderList::new("list", "Groceries", "Move up", "Move down")
            .hide_move_buttons()
            .item(item("Milk"))
            .item(item("Bread"))
            .on_move(move |&step, _, _| moved.borrow_mut().push(step));
        div().w(px(280.0)).child(list)
    }
}

#[gpui::test]
fn with_its_own_buttons_the_handle_only_drags_and_takes_arrows(cx: &mut TestAppContext) {
    let moved = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = open(cx, |_, _| Own {
        moved: moved.clone(),
    });
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();
    let handle = cx.debug_bounds("Milk-handle").unwrap();
    assert!(handle.size.width >= px(48.0) && handle.size.height >= px(48.0));
    assert!(handle.right() <= px(280.0), "{handle:?}");

    crate::a11y::probe::take();
    tree(cx);
    let hidden = crate::a11y::probe::take();
    let hidden = hidden.iter().filter(|node| node.hidden);
    assert!(hidden.count() >= 2, "both handles");

    touch_tap(cx, "Milk-handle");
    press(cx, "tab");
    press(cx, "enter");
    cx.run_until_parked();
    assert!(cx.debug_bounds("Milk-down").is_none());
    assert!(moved.borrow().is_empty());

    press(cx, "down");
    cx.run_until_parked();
    assert_eq!(*moved.borrow(), [(0, 1)]);

    let row = cx.debug_bounds("Milk").unwrap().size.height;
    drag(cx, handle.center(), point(px(0.0), row * 1.2));
    cx.run_until_parked();
    assert_eq!(*moved.borrow(), [(0, 1), (0, 1)]);
}

struct Tiles {
    moved: Rc<RefCell<Vec<(usize, usize)>>>,
}

impl Render for Tiles {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let moved = self.moved.clone();
        let item = |name: &'static str| {
            let tile = ListTile::new(SharedString::from(format!("tile-{name}")), name);
            ReorderItem::tile(name, format!("Reorder {name}"), tile)
        };
        let list = ReorderList::new("list", "Groceries", "Move up", "Move down")
            .hide_move_buttons()
            .item(item("Milk"))
            .item(item("Bread"))
            .item(item("Eggs"))
            .on_move(move |&step, _, _| moved.borrow_mut().push(step));
        div().w(px(360.0)).child(list)
    }
}

#[gpui::test]
fn on_android_a_tile_offers_the_moves_it_can_make(cx: &mut TestAppContext) {
    let _android = probe::android();
    let moved = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = open(cx, |_, _| Tiles {
        moved: moved.clone(),
    });

    let nodes = tree(cx);

    let bread = conformance::node(&nodes, "Bread")["on_action"].to_string();
    assert!(bread.contains("CustomAction"), "{bread}");
    for (name, labels) in [
        ("Milk", &["Move down"][..]),
        ("Bread", &["Move up", "Move down"]),
        ("Eggs", &["Move up"]),
    ] {
        let declared = probe::declared(name).unwrap().actions;
        let found: Vec<_> = declared.iter().map(|(label, _)| label.as_ref()).collect();
        assert_eq!(found, labels, "{name}");
    }
    for (_, run) in probe::declared("Bread").unwrap().actions {
        cx.update(|window, cx| run(&ClickEvent::default(), window, cx));
    }
    assert_eq!(*moved.borrow(), [(1, 0), (1, 2)]);
}
