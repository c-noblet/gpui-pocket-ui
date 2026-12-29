use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::*;
use crate::material::conformance;
use crate::test_support::{drag, open, press, touch_tap, tree};

struct Page {
    sorted: Rc<RefCell<Vec<usize>>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sorted = self.sorted.clone();
        let table = DataTable::new("trips", "Trips")
            .column(Column::new("City", 200.0).sortable())
            .column(Column::new("Nights", 120.0).numeric().sortable())
            .column(Column::new("Note", 200.0))
            .row(["Lyon", "2", "Booked"])
            .row(["Nantes", "5", "Open"])
            .sorted(0, SortOrder::Ascending, "sorted ascending")
            .on_sort(move |&column, _, _| sorted.borrow_mut().push(column));
        div()
            .id("page")
            .w(px(320.0))
            .h(px(300.0))
            .overflow_y_scroll()
            .child(table)
            .child(div().h(px(900.0)))
    }
}

fn page(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<usize>>>, &mut VisualTestContext) {
    let sorted = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = open(cx, |_, _| Page {
        sorted: sorted.clone(),
    });
    (sorted, cx)
}

fn pan(cx: &mut VisualTestContext, x: f32, y: f32) {
    let from = cx.debug_bounds("cell-1-0").unwrap().center();
    drag(cx, from, point(px(x), px(y)));
    cx.run_until_parked();
}

#[gpui::test]
fn it_scrolls_sideways_without_moving_the_page(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    let before = cx.debug_bounds("cell-1-0").unwrap();
    pan(cx, -100.0, -20.0);
    let after = cx.debug_bounds("cell-1-0").unwrap();
    assert!(after.left() < before.left());
    assert_eq!(after.top(), before.top());
}

#[gpui::test]
fn a_vertical_swipe_scrolls_the_page_only(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    let before = cx.debug_bounds("cell-1-0").unwrap();
    pan(cx, -20.0, -100.0);
    let after = cx.debug_bounds("cell-1-0").unwrap();
    assert!(after.top() < before.top());
    assert_eq!(after.left(), before.left());
}

#[gpui::test]
fn a_header_asks_to_sort_by_its_column(cx: &mut TestAppContext) {
    let (sorted, cx) = page(cx);
    touch_tap(cx, "header-1");
    press(cx, "tab");
    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(*sorted.borrow(), [1, 0]);
}

#[gpui::test]
fn the_arrows_scroll_the_focused_table(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    let before = cx.debug_bounds("cell-1-0").unwrap();
    press(cx, "tab");
    press(cx, "right");
    cx.run_until_parked();
    assert!(cx.debug_bounds("cell-1-0").unwrap().left() < before.left());
}

#[gpui::test]
fn a_screen_reader_is_given_a_table(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    let nodes = tree(cx);
    assert_eq!(conformance::node(&nodes, "Trips")["role"], "Table");
    assert_eq!(
        conformance::node(&nodes, "City, sorted ascending")["role"],
        "ColumnHeader"
    );
    assert_eq!(conformance::node(&nodes, "Nantes")["role"], "Cell");
}

#[gpui::test]
fn larger_text_makes_it_wider_and_taller(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    let small = cx.debug_bounds("cell-0-0").unwrap().size;
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();
    let large = cx.debug_bounds("cell-0-0").unwrap().size;
    assert!(large.width > small.width && large.height >= small.height);
}
