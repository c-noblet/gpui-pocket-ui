use gpui::{Context, Render, TestAppContext, size};

use super::*;
use crate::material::conformance::node;
use crate::test_support::{open, press, swipe, tap, touch_tap, tree};

pub(super) fn names() -> DateNames {
    let words = |text: &str| SharedString::from(text.to_owned());
    DateNames {
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ]
        .map(words),
        weekdays: [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ]
        .map(words),
        short_weekdays: ["M", "T", "W", "T", "F", "S", "S"].map(words),
        previous_month: "Previous month".into(),
        next_month: "Next month".into(),
        today: "today".into(),
    }
}

struct Page {
    month: Month,
    selected: Option<Date>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        DatePicker::new("when", "Departure", self.month, names())
            .selected(self.selected)
            .today(Date::new(2026, 3, 4).unwrap())
            .bounds(Date::new(2026, 3, 2), Date::new(2026, 4, 20))
            .on_select(cx.listener(|page, date, _, cx| {
                page.selected = Some(*date);
                cx.notify();
            }))
            .on_month(cx.listener(|page, month, _, cx| {
                page.month = *month;
                cx.notify();
            }))
    }
}

fn page(cx: &mut TestAppContext) -> (gpui::Entity<Page>, &mut gpui::VisualTestContext) {
    let (page, cx) = open(cx, |_, _| Page {
        month: Month::new(2026, 3).unwrap(),
        selected: None,
    });
    cx.simulate_resize(size(px(360.0), px(800.0)));
    cx.run_until_parked();
    (page, cx)
}

#[gpui::test]
fn a_day_is_picked_and_the_month_turns_within_bounds(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let picked = |app: &mut gpui::VisualTestContext| page.read_with(app, |page, _| page.selected);
    let target = cx.debug_bounds("when-10").unwrap().size;
    assert!(
        target.height >= px(48.0) && target.width >= px(48.0),
        "{target:?}"
    );

    touch_tap(cx, "when-10");
    assert_eq!(picked(cx), Date::new(2026, 3, 10));
    // A swipe over a day scrolls, up or down, and picks nothing.
    let at = cx.debug_bounds("when-11").unwrap().center();
    swipe(cx, at, px(-100.0));
    swipe(cx, at, px(100.0));
    assert_eq!(picked(cx), Date::new(2026, 3, 10));
    // Out of bounds.
    tap(cx, "when-1");
    assert_eq!(picked(cx), Date::new(2026, 3, 10));

    tap(cx, "when-previous");
    assert_eq!(page.read_with(cx, |page, _| page.month.month()), 3);
    tap(cx, "when-next");
    cx.run_until_parked();
    assert_eq!(page.read_with(cx, |page, _| page.month.month()), 4);
}

#[gpui::test]
fn days_are_spoken_with_their_state_and_reached_by_tab(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);

    // The previous arrow is out of bounds: the next arrow, then 2 March.
    press(cx, "tab");
    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(
        page.read_with(cx, |page, _| page.selected),
        Date::new(2026, 3, 2)
    );

    let nodes = tree(cx);
    assert_eq!(node(&nodes, "Departure")["role"], "Group");
    let today = node(&nodes, "Wednesday 4 March 2026, today");
    assert_eq!(today["role"], "Button");
    let chosen = node(&nodes, "Monday 2 March 2026");
    assert_eq!(chosen["selected"], true, "{chosen}");
    let gone = node(&nodes, "Sunday 1 March 2026");
    assert!(!gone["on_action"].to_string().contains("Click"));
}

#[gpui::test]
fn at_200_percent_in_320_dp_it_stays_inside(cx: &mut TestAppContext) {
    let (_, cx) = page(cx);
    cx.simulate_resize(size(px(320.0), px(800.0)));
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();

    let picker = cx.debug_bounds("when").unwrap();
    // A week that the month does not fill keeps the columns: 30 March is under 23.
    let (full, short) = (
        cx.debug_bounds("when-23").unwrap(),
        cx.debug_bounds("when-30").unwrap(),
    );
    assert_eq!(full.left(), short.left());
    assert_eq!(full.size.width, short.size.width);
    assert!(picker.right() <= px(320.0), "{picker:?}");
    for id in ["when-1", "when-8", "when-31", "when-next"] {
        let day = cx.debug_bounds(id).unwrap();
        assert!(day.right() <= picker.right(), "{id}: {day:?}");
    }
}
