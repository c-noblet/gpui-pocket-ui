use gpui::{Entity, TestAppContext, VisualTestContext};

use super::*;
use crate::material::conformance::node;
use crate::test_support::{open, press, tap, tree};

fn words() -> TimeLabels {
    TimeLabels {
        hour: "Hour".into(),
        minute: "Minute".into(),
        invalid: "Not a time".into(),
    }
}

struct Page {
    input: Entity<TimeInput>,
    heard: Vec<Option<Time>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.input.clone())
    }
}

fn page(
    cx: &mut TestAppContext,
    period: Option<[SharedString; 2]>,
    time: Option<Time>,
) -> (Entity<Page>, &mut VisualTestContext) {
    open(cx, |window, cx| {
        let input =
            cx.new(|cx| TimeInput::new("alarm", "Alarm", words(), period, time, window, cx));
        cx.subscribe(&input, |page: &mut Page, _, event, _| {
            let TimeInputEvent::Changed(typed) = event;
            page.heard.push(*typed);
        })
        .detach();
        Page {
            input,
            heard: Vec::new(),
        }
    })
}

fn last(page: &Entity<Page>, cx: &mut VisualTestContext) -> Option<Option<Time>> {
    page.read_with(cx, |page, _| page.heard.last().copied())
}

#[gpui::test]
fn typing_both_fields_gives_the_time(cx: &mut TestAppContext) {
    let (page, cx) = page(cx, None, None);

    tap(cx, "alarm-hour");
    cx.simulate_input("23");
    assert_eq!(last(&page, cx), Some(None));
    // The focus went on to the minutes.
    cx.simulate_input("05");
    assert_eq!(last(&page, cx), Some(Time::new(23, 5)));
    // There is no third digit.
    cx.simulate_input("9");
    assert_eq!(last(&page, cx), Some(Time::new(23, 5)));

    press(cx, "ctrl-a");
    cx.simulate_input("75");
    assert_eq!(last(&page, cx), Some(None));
    cx.run_until_parked();
    let nodes = tree(cx);
    node(&nodes, "Minute, Not a time");
    assert_eq!(node(&nodes, "Alarm")["role"], "Group");
}

#[gpui::test]
fn a_12_hour_clock_turns_noon_and_midnight_right(cx: &mut TestAppContext) {
    let names = Some(["AM".into(), "PM".into()]);
    let (page, cx) = page(cx, names, Time::new(0, 30));
    let time = |app: &mut VisualTestContext| {
        page.read_with(app, |page, inner| page.input.read(inner).time(inner))
    };
    assert_eq!(time(cx), Time::new(0, 30));
    page.read_with(cx, |page, cx| {
        assert_eq!(page.input.read(cx).hour.read(cx).text(), "12");
    });

    tap(cx, "alarm-period-1");
    assert_eq!(last(&page, cx), Some(Time::new(12, 30)));
}
