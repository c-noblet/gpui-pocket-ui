use gpui::{ClipboardItem, Entity, TestAppContext, VisualTestContext};

use super::*;
use crate::material::conformance::node;
use crate::test_support::{open, swipe, touch_tap, tree};

struct Page {
    input: Entity<CodeInput>,
    heard: Vec<CodeInputEvent>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.0)).child(self.input.clone())
    }
}

fn page(cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    open(cx, |window, cx| {
        let input = cx.new(|cx| CodeInput::new("sms", "Code", 4, window, cx));
        cx.subscribe(&input, |page: &mut Page, _, event: &CodeInputEvent, _| {
            page.heard.push(event.clone());
        })
        .detach();
        Page {
            input,
            heard: Vec::new(),
        }
    })
}

#[gpui::test]
fn a_tap_on_the_boxes_takes_digits_up_to_the_length(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let boxes = cx.debug_bounds("sms-boxes").unwrap();
    assert!(boxes.size.height >= px(56.0));

    // The boxes are drawn under the label: the touch lands on one of them.
    touch_tap(cx, "sms");
    cx.simulate_input("1a2");
    cx.simulate_input("345");
    cx.run_until_parked();

    page.read_with(cx, |page, cx| {
        assert_eq!(page.input.read(cx).code(), "1234");
        assert_eq!(
            page.heard.last(),
            Some(&CodeInputEvent::Completed("1234".into()))
        );
        let done = |event: &&CodeInputEvent| matches!(event, CodeInputEvent::Completed(_));
        assert_eq!(page.heard.iter().filter(done).count(), 1);
    });
    assert_eq!(node(&tree(cx), "Code")["value"], "1234");
}

#[gpui::test]
fn a_pasted_code_is_cut_to_its_digits(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    cx.write_to_clipboard(ClipboardItem::new_string("Code: 98 76.".into()));
    touch_tap(cx, "sms");

    cx.simulate_keystrokes("ctrl-v");
    cx.run_until_parked();

    page.read_with(cx, |page, cx| {
        assert_eq!(page.input.read(cx).code(), "9876");
    });
}

#[gpui::test]
fn an_error_names_the_field_and_a_swipe_types_nothing(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let at = cx.debug_bounds("sms").unwrap().center();
    swipe(cx, at, px(-100.0));
    swipe(cx, at, px(100.0));

    cx.update(|_, app| {
        page.update(app, |page, context| {
            page.input.update(context, |input, inner| {
                input.set_error(Some("Wrong code".into()), inner);
            });
        });
    });
    cx.run_until_parked();

    node(&tree(cx), "Code, Wrong code");
}
