//! The field in a window, driven as a user drives it: touches, keys and the keyboard's calls.

// Geometry in floats, which cannot overflow.
#![expect(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]
#![expect(
    clippy::shadow_unrelated,
    reason = "each step of a gesture names its own position"
)]

use gpui::accesskit::Role;
use gpui::{
    ClipboardItem, Context, Entity, EntityInputHandler, Focusable, IntoElement, KeyBinding,
    Modifiers, Pixels, Point, Render, TestAppContext, TextInputAction, TouchPhase,
    VisualTestContext, Window, actions, div, point, prelude::*, px, size,
};
use serde_json::Value;

use super::keyboard::probe;
use super::{Autocapitalize, KeyboardType, Kind, Labels, TextField, TextFieldEvent, Variant};
use crate::icon::{CLOSE, Icon};
use crate::material::conformance::{node, targets_and_pointers};
use crate::overlay::{Overlay, OverlayHost, OverlayState};
use crate::pressable::TARGET;
use crate::test_support::{Count, open, press, swipe, tap, touch, tree};

const PHONE: (f32, f32) = (393.0, 851.0);
const ANSWER: &str = "Answer";
const NAME: &str = "Name";
const KEY: &str = "Key";

actions!(field_tests, [Back]);

/// Three fields at the top of a screen, like a form.
struct Form {
    fields: [Entity<TextField>; 3],
    backs: usize,
    submits: usize,
    changes: usize,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context("Form")
            .on_action(cx.listener(|form, _: &Back, _, _| form.backs += 1))
            .size_full()
            .flex()
            .flex_col()
            .gap(px(80.0))
            .p(px(16.0))
            .pt(px(120.0))
            .children(self.fields.clone())
    }
}

fn form(cx: &mut Context<Form>, labels: Labels) -> Form {
    let fields = [
        ("answer", Kind::Multiline, ANSWER),
        ("name", Kind::Line, NAME),
        ("key", Kind::Secret, KEY),
    ]
    .map(|(id, kind, label)| {
        let labels = labels.clone();
        cx.new(|cx| TextField::new(id, label, cx).kind(kind).labels(labels))
    });
    for field in &fields {
        cx.subscribe(field, |form: &mut Form, _, event, _| match event {
            TextFieldEvent::Changed => form.changes += 1,
            TextFieldEvent::Submitted => form.submits += 1,
        })
        .detach();
    }
    Form {
        fields,
        backs: 0,
        submits: 0,
        changes: 0,
    }
}

struct Setup<'a> {
    cx: &'a mut VisualTestContext,
    form: Entity<Form>,
}

fn setup(cx: &mut TestAppContext) -> Setup<'_> {
    setup_with(cx, Labels::default())
}

fn setup_with(cx: &mut TestAppContext, labels: Labels) -> Setup<'_> {
    let (view, cx) = open(cx, |_, cx| form(cx, labels));
    cx.update(|_, app| app.bind_keys([KeyBinding::new("back", Back, Some("Form"))]));
    cx.update(|_, app| app.bind_keys([KeyBinding::new("escape", Back, Some("Form"))]));
    cx.simulate_resize(size(px(PHONE.0), px(PHONE.1)));
    draw(cx);
    Setup { cx, form: view }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn focused(cx: &mut VisualTestContext, field: &Entity<TextField>) -> bool {
    cx.update(|window, app| field.read(app).focus_handle(app).is_focused(window))
}

impl Setup<'_> {
    fn field(&mut self, index: usize) -> Entity<TextField> {
        self.form
            .read_with(self.cx, |form, _| form.fields[index].clone())
    }

    fn text(&mut self, index: usize) -> String {
        self.field(index)
            .read_with(self.cx, |field, _| field.text().to_owned())
    }

    fn selected(&mut self, index: usize) -> String {
        self.field(index)
            .read_with(self.cx, |field, _| field.editor.selected_text().to_owned())
    }

    fn fill(&mut self, index: usize, text: &str) {
        let field = self.field(index);
        self.cx.update(|window, cx| {
            field.update(cx, |field, cx| field.set_text(text, window, cx));
        });
        draw(self.cx);
    }

    /// The middle of the line at the text offset, in the window.
    fn at(&mut self, index: usize, offset: usize) -> Point<Pixels> {
        self.field(index).read_with(self.cx, |field, _| {
            let half = f32::from(field.frame.shaped.line_height) / 2.0;
            field.window_position(offset) + point(px(1.0), px(half))
        })
    }

    fn touch(&mut self, phase: TouchPhase, position: Point<Pixels>) {
        touch(self.cx, phase, position);
    }

    fn tap_at(&mut self, position: Point<Pixels>) {
        self.touch(TouchPhase::Started, position);
        self.touch(TouchPhase::Ended, position);
        draw(self.cx);
    }

    fn long_press(&mut self, position: Point<Pixels>) {
        self.touch(TouchPhase::Started, position);
        self.cx
            .executor()
            .advance_clock(std::time::Duration::from_secs(1));
        self.cx.run_until_parked();
        self.touch(TouchPhase::Ended, position);
        draw(self.cx);
    }

    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        self.touch(TouchPhase::Started, from);
        self.touch(TouchPhase::Moved, to);
        self.touch(TouchPhase::Ended, to);
        draw(self.cx);
    }

    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        draw(self.cx);
    }

    fn type_text(&mut self, text: &str) {
        self.cx.simulate_input(text);
        draw(self.cx);
    }

    fn tap_button(&mut self, id: &'static str) {
        tap(self.cx, id);
        draw(self.cx);
    }

    fn has_button(&mut self, name: &str) -> bool {
        tree(self.cx)
            .iter()
            .any(|node| node["role"] == "Button" && node["label"] == name)
    }

    /// The accessibility node of a field.
    fn node(&mut self, label: &str) -> Value {
        node(&tree(self.cx), label)
    }

    fn clipboard(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|item| item.text())
    }

    /// Gives the focus without a touch.
    fn focus_bare(&mut self, index: usize) {
        let field = self.field(index);
        self.cx.update(|window, cx| {
            let handle = gpui::Focusable::focus_handle(field.read(cx), cx);
            window.focus(&handle, cx);
        });
        draw(self.cx);
    }

    fn keyboard_call(
        &mut self,
        index: usize,
        call: impl FnOnce(&mut TextField, &mut Window, &mut Context<TextField>),
    ) {
        let field = self.field(index);
        self.cx
            .update(|window, cx| field.update(cx, |field, cx| call(field, window, cx)));
        draw(self.cx);
    }
}

#[gpui::test]
fn a_tap_focuses_and_typing_fills_the_field(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(0, 0);
    app.tap_at(at);
    app.type_text("é 日本 😀");

    assert_eq!(app.text(0), "é 日本 😀");
    assert_eq!(probe::asked(), asked(false, TextInputAction::Enter));
}

#[gpui::test]
fn the_keyboard_composes_and_commits_without_doubling(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(0, 0);
    app.tap_at(at);
    app.keyboard_call(0, |field, window, cx| {
        field.replace_and_mark_text_in_range(None, "にほん", Some(3..3), window, cx);
        field.replace_and_mark_text_in_range(None, "日本", Some(2..2), window, cx);
        field.replace_text_in_range(None, "日本", window, cx);
        field.unmark_text(window, cx);
    });

    assert_eq!(app.text(0), "日本");
}

#[gpui::test]
fn a_tap_places_the_caret(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "bonjour");
    let at = app.at(0, 3);
    app.tap_at(at);
    app.type_text("X");

    assert_eq!(app.text(0), "bonXjour");
}

#[gpui::test]
fn a_long_press_selects_the_word_and_shows_the_bar(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "one two three");
    let at = app.at(0, 5);
    app.long_press(at);

    assert_eq!(app.selected(0), "two");
    for name in ["Cut", "Copy", "Paste", "Select all"] {
        assert!(app.has_button(name), "{name}");
    }

    app.tap_button("field-copy");
    assert_eq!(app.clipboard().as_deref(), Some("two"));
    assert!(!app.has_button("Copy"));
    assert_eq!(app.text(0), "one two three");
}

#[gpui::test]
fn cut_paste_and_select_all(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "one two");
    let at = app.at(0, 5);
    app.long_press(at);
    app.tap_button("field-cut");
    assert_eq!(app.text(0), "one ");
    assert_eq!(app.clipboard().as_deref(), Some("two"));

    let at = app.at(0, 0);
    app.long_press(at);
    app.tap_button("field-select-all");
    assert_eq!(app.selected(0), "one ");
    app.tap_button("field-paste");
    assert_eq!(app.text(0), "two");
}

#[gpui::test]
fn a_long_press_on_an_empty_field_offers_paste(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.cx
        .write_to_clipboard(ClipboardItem::new_string("sk-1234\n".into()));
    let at = app.at(2, 0);
    app.long_press(at);
    app.tap_button("field-paste");

    assert_eq!(app.text(2), "sk-1234");
}

#[gpui::test]
fn handles_extend_the_selection_both_ways(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "one two three");
    let at = app.at(0, 5);
    app.long_press(at);
    let handles = |app: &mut Setup<'_>| {
        app.field(0)
            .read_with(app.cx, |field, _| field.handles_shown)
            .map(|handle| handle.expect("handle").bounds)
    };
    let [start, end] = handles(&mut app);
    for handle in [start, end] {
        assert!(handle.size.width >= px(TARGET) && handle.size.height >= px(TARGET));
    }

    let to = app.at(0, 13) + (end.center() - app.at(0, 7));
    app.drag(end.center(), to);
    assert_eq!(app.selected(0), "two three");

    let [start, _] = handles(&mut app);
    let to = app.at(0, 0) + (start.center() - app.at(0, 4));
    app.drag(start.center(), to);
    assert_eq!(app.selected(0), "one two three");
    assert!(app.has_button("Copy"));
}

#[gpui::test]
fn a_long_press_then_a_slide_grows_the_selection(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "one two three");
    let at = app.at(0, 5);
    app.touch(TouchPhase::Started, at);
    app.cx
        .executor()
        .advance_clock(std::time::Duration::from_secs(1));
    app.cx.run_until_parked();
    let to = app.at(0, 1);
    app.touch(TouchPhase::Moved, to);
    app.touch(TouchPhase::Ended, to);

    assert_eq!(app.selected(0), "ne two");
}

#[gpui::test]
fn a_mouse_held_or_double_clicked_selects_the_word(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "one two");
    let at = app.at(0, 5);
    app.cx
        .simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    app.cx
        .executor()
        .advance_clock(std::time::Duration::from_secs(1));
    app.cx.run_until_parked();
    app.cx
        .simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
    assert_eq!(app.selected(0), "two");

    let at = app.at(0, 1);
    app.cx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position: at,
        modifiers: Modifiers::default(),
        click_count: 2,
        first_mouse: false,
    });
    assert_eq!(app.selected(0), "one");
}

#[gpui::test]
fn keys_delete_by_grapheme_and_select(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(0, 0);
    app.tap_at(at);
    app.type_text("ae\u{301}👨‍👩‍👧");
    app.press("backspace backspace");
    assert_eq!(app.text(0), "a");

    app.press("enter");
    app.type_text("b");
    app.press("shift-left ctrl-x ctrl-v ctrl-v");
    assert_eq!(app.text(0), "a\nbb");
}

#[gpui::test]
fn enter_submits_a_one_line_field(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(1, 0);
    app.tap_at(at);
    app.type_text("Ada");
    app.press("enter");
    // The keyboard's own Enter is a line break.
    app.keyboard_call(1, |field, window, cx| {
        field.replace_text_in_range(None, "\n", window, cx);
    });

    assert_eq!(app.text(1), "Ada");
    assert_eq!(app.form.read_with(app.cx, |form, _| form.submits), 2);
    assert_eq!(probe::asked(), asked(false, TextInputAction::Done));
}

#[gpui::test]
fn done_on_the_keyboard_submits_and_closes_it(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(1, 0);
    app.tap_at(at);
    probe::set_up(true);
    // The keyboard's Done reaches the app as Enter.
    app.press("enter");

    assert_eq!(app.form.read_with(app.cx, |form, _| form.submits), 1);
    assert!(!probe::up());
    let field = app.field(1);
    assert!(focused(app.cx, &field));
}

#[gpui::test]
fn a_field_that_keeps_its_keyboard_submits_and_stays(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.form.update(app.cx, |form, cx| {
        let subscribe = |form: &mut Form, _, event: &TextFieldEvent, _: &mut Context<Form>| {
            form.submits += usize::from(*event == TextFieldEvent::Submitted);
        };
        form.fields[1] = cx.new(|cx| TextField::new("kept", NAME, cx).keep_keyboard_on_submit());
        cx.subscribe(&form.fields[1], subscribe).detach();
        cx.notify();
    });
    draw(app.cx);
    let at = app.at(1, 0);
    app.tap_at(at);
    app.type_text("milk");
    probe::set_up(true);

    app.press("enter");
    app.keyboard_call(1, |field, window, cx| {
        field.replace_text_in_range(None, "\n", window, cx);
    });

    assert_eq!(app.form.read_with(app.cx, |form, _| form.submits), 2);
    assert!(probe::up());
    let field = app.field(1);
    assert!(focused(app.cx, &field));
    assert_eq!(app.text(1), "milk");
}

/// Moves the focus from field to field, and collects what each has gpui pass to the platform.
#[gpui::test]
fn the_keyboard_is_told_the_capitals_of_the_focused_field(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.form.update(app.cx, |form, cx| {
        form.fields[1] = cx.new(|cx| {
            TextField::new("capitals", NAME, cx)
                .autocapitalize(Autocapitalize::Sentences)
                .keep_keyboard_on_submit()
        });
        cx.notify();
    });
    draw(app.cx);

    let mut asked = |index: usize| {
        let at = app.at(index, 0);
        app.tap_at(at);
        let configuration = app.cx.update(|window, cx| {
            let field = app.form.read(cx).fields[index].clone();
            field.update(cx, |field, cx| field.text_input_configuration(window, cx))
        });
        assert!(!configuration.autocorrect && !configuration.suggestions);
        assert_eq!(configuration.input_action, TextInputAction::Unspecified);
        configuration.autocapitalize
    };

    assert_eq!(asked(0), Autocapitalize::None);
    assert_eq!(asked(1), Autocapitalize::Sentences);
    assert_eq!(asked(2), Autocapitalize::None);
    assert_eq!(asked(1), Autocapitalize::Sentences);
}

#[gpui::test]
fn new_texts_keep_what_is_typed_and_selected(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(1, 0);
    app.tap_at(at);
    app.type_text("Ada");
    probe::set_up(true);
    app.press("ctrl-a");
    let field = app.field(1);

    field.update(app.cx, |field, cx| {
        field.set_label("Nom", cx);
        field.set_placeholder(Some("Ada Lovelace".into()), cx);
        field.set_labels(
            Labels {
                copy: "Copier".into(),
                ..Labels::default()
            },
            cx,
        );
    });
    draw(app.cx);

    let nodes = tree(app.cx);
    assert_eq!(node(&nodes, "Nom")["placeholder"], "Ada Lovelace");
    assert!(nodes.iter().all(|node| node["label"] != NAME));
    assert_eq!(node(&nodes, "Copier")["role"], "Button");
    assert_eq!((app.text(1), app.selected(1)), ("Ada".into(), "Ada".into()));
    assert!(focused(app.cx, &field));
    assert!(probe::up());
}

#[gpui::test]
fn a_field_focused_without_a_tap_sets_its_own_keyboard(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(1, 0);
    app.tap_at(at);

    // What gpui does for the accessibility Focus action, which a test cannot send.
    app.focus_bare(2);
    assert_eq!(probe::asked(), asked(true, TextInputAction::Done));

    app.focus_bare(0);
    assert_eq!(probe::asked(), asked(false, TextInputAction::Enter));
}

#[gpui::test]
fn a_delete_from_the_keyboard_takes_the_whole_grapheme(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    for grapheme in ["e\u{301}", "👨‍👩‍👧", "🇫🇷", "❤️", "👍🏽"] {
        app.fill(0, &format!("a{grapheme}"));
        // The last UTF-16 unit or code point, as the platform computes it for one delete.
        let end = 1 + grapheme.encode_utf16().count();
        let unit = if grapheme.ends_with(|c: char| c.len_utf16() == 2) {
            2
        } else {
            1
        };
        app.keyboard_call(0, |field, window, cx| {
            field.replace_text_in_range(Some(end - unit..end), "", window, cx);
        });
        assert_eq!(app.text(0), "a", "{grapheme}");
    }
}

/// The middle of the drawn knob of one end of the selection.
fn knob(app: &mut Setup<'_>, index: usize, end: usize) -> Point<Pixels> {
    app.field(index).read_with(app.cx, |field, _| {
        field.handles_shown[end].expect("a handle").knob.center()
    })
}

#[gpui::test]
fn on_a_short_word_each_handle_moves_its_own_end(cx: &mut TestAppContext) {
    for text in ["il y a du monde", "y a du monde"] {
        let mut app = setup(cx);
        app.fill(0, text);
        let y = text.find('y').expect("y");
        let at = app.at(0, y);
        app.long_press(at);
        assert_eq!(app.selected(0), "y", "{text}");

        let from = knob(&mut app, 0, 1);
        app.drag(from, from + point(px(60.0), px(0.0)));
        let grown = app.selected(0);
        assert!(grown.starts_with("y a"), "{text}: {grown:?}");

        // The end handle dragged past the start stops one grapheme after it.
        let from = knob(&mut app, 0, 1);
        app.drag(from, point(px(0.0), from.y));
        assert_eq!(app.selected(0), "y", "{text}");

        // And the start handle stops one grapheme before the end.
        let from = knob(&mut app, 0, 0);
        app.drag(from, point(px(PHONE.0), from.y));
        assert_eq!(app.selected(0), "y", "{text}");
    }
}

#[gpui::test]
fn linux_keys_extend_by_line_and_move_by_word(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(0, 0);
    app.tap_at(at);
    app.type_text("one two\nthree");
    app.press("ctrl-shift-left");
    assert_eq!(app.selected(0), "three");
    app.press("left ctrl-left");
    app.press("ctrl-shift-right");
    assert_eq!(app.selected(0), "two");
    app.press("end shift-home");
    assert_eq!(app.selected(0), "one two\nthree");
    app.press("home shift-end");
    assert_eq!(app.selected(0), "one two\nthree");
    app.press("home shift-down");
    assert_eq!(app.selected(0), "one two\n");
    app.press("end shift-up");
    assert!(app.selected(0).ends_with("three"));
}

#[gpui::test]
fn a_long_answer_scrolls_with_the_caret_in_view(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(0, 0);
    app.tap_at(at);
    app.type_text(&"word ".repeat(80));
    draw(app.cx);

    let (caret, bounds, line, len) = app.field(0).read_with(app.cx, |field, _| {
        (
            field.window_position(field.editor.caret()),
            field.frame.bounds,
            field.frame.shaped.line_height,
            field.text().len(),
        )
    });
    assert_eq!(len, 400);
    assert!(bounds.size.height <= line * 5.0 + px(0.5), "{bounds:?}");
    assert!(caret.y >= bounds.top() && caret.y + line <= bounds.bottom() + px(0.5));
    // Back to the start: the field follows.
    app.press("home");
    let caret = app.at(0, 0);
    assert!(bounds.contains(&caret), "{caret:?} in {bounds:?}");
}

#[gpui::test]
fn a_secret_cannot_be_read_back(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(2, 0);
    app.tap_at(at);
    app.type_text("sk-secret");
    assert_eq!(probe::asked(), asked(true, TextInputAction::Done));

    app.press("ctrl-a ctrl-c ctrl-x");
    assert_eq!(app.clipboard(), None);
    assert_eq!(app.text(2), "sk-secret");

    let at = app.at(2, 2);
    app.long_press(at);
    assert!(app.has_button("Paste"));
    assert!(!app.has_button("Copy") && !app.has_button("Cut"));

    let node = app.node(KEY);
    assert_eq!(node["role"], "PasswordInput");
    assert!(node["value"].is_null(), "{node}");
    assert!(
        !tree(app.cx)
            .iter()
            .any(|node| node.to_string().contains("sk-"))
    );

    app.keyboard_call(2, |field, window, cx| {
        let mut adjusted = None;
        let text = field.text_for_range(0..usize::MAX, &mut adjusted, window, cx);
        assert_eq!(text.as_deref(), Some("•••••••••"));
    });
}

#[gpui::test]
fn a_field_has_a_label_a_role_and_a_value(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "42");
    app.fill(1, "Ada");

    let answer = app.node(ANSWER);
    assert_eq!(
        (answer["role"].as_str(), answer["value"].as_str()),
        (Some("MultilineTextInput"), Some("42"))
    );
    let name = app.node(NAME);
    assert_eq!(
        (name["role"].as_str(), name["value"].as_str()),
        (Some("TextInput"), Some("Ada"))
    );
}

#[gpui::test]
fn back_closes_the_keyboard_first_and_a_tap_reopens_it(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let at = app.at(0, 0);
    app.tap_at(at);
    probe::set_up(true);

    app.press("back");
    assert_eq!(app.form.read_with(app.cx, |form, _| form.backs), 0);
    assert!(!probe::up());

    // Keyboard already gone: Back goes on to the screen.
    app.press("back");
    assert_eq!(app.form.read_with(app.cx, |form, _| form.backs), 1);
    app.press("escape");
    assert_eq!(app.form.read_with(app.cx, |form, _| form.backs), 2);
}

#[gpui::test]
fn back_closes_the_bar_before_the_screen_hears_it(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "word");
    let at = app.at(0, 1);
    app.long_press(at);

    app.press("back");

    assert!(!app.has_button("Copy"));
    assert_eq!(app.form.read_with(app.cx, |form, _| form.backs), 0);
}

#[gpui::test]
fn the_bar_and_handles_stay_on_screen_at_large_text(cx: &mut TestAppContext) {
    let mut app = setup_with(
        cx,
        Labels {
            cut: "Couper".into(),
            copy: "Copier".into(),
            paste: "Coller".into(),
            select_all: "Tout sélectionner".into(),
        },
    );
    app.cx.update(|window, _| window.set_rem_size(px(32.0)));
    app.fill(0, &"mot ".repeat(12));
    let at = app.at(0, 1);
    app.long_press(at);

    let window = app.cx.update(|window, _| window.viewport_size());
    let (handles, bar) = app.field(0).read_with(app.cx, |field, _| {
        (field.handles_shown, field.bar_bounds.expect("bar"))
    });
    for bounds in handles.into_iter().flatten().map(|h| h.bounds).chain([bar]) {
        assert!(
            bounds.left() >= px(0.0) && bounds.right() <= window.width,
            "{bounds:?}"
        );
        assert!(
            bounds.top() >= px(0.0) && bounds.bottom() <= window.height,
            "{bounds:?}"
        );
    }
    for name in ["Couper", "Copier", "Coller", "Tout sélectionner"] {
        assert!(app.has_button(name), "{name}");
    }
}

/// One field in a box that cuts it, as a scrolled page does.
struct Clipped {
    field: Entity<TextField>,
    scrolled: f32,
}

impl Render for Clipped {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().pt(px(200.0)).child(
            div().h(px(100.0)).overflow_hidden().child(
                div()
                    .relative()
                    .top(px(-self.scrolled))
                    .child(self.field.clone()),
            ),
        )
    }
}

#[gpui::test]
fn the_bar_and_handles_go_when_a_parent_hides_the_selection(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, |_, cx| Clipped {
        field: cx.new(|cx| TextField::new("answer", ANSWER, cx).kind(Kind::Multiline)),
        scrolled: 0.0,
    });
    cx.simulate_resize(size(px(PHONE.0), px(PHONE.1)));
    let field = view.read_with(cx, |view, _| view.field.clone());
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.set_text("word", window, cx);
            field.focus(window, cx);
            field.select_all(window, cx);
        });
    });
    draw(cx);
    let shown = |cx: &mut VisualTestContext| {
        field.read_with(cx, |field, _| {
            (
                field.handles_shown.iter().flatten().count(),
                field.bar_bounds,
            )
        })
    };
    let (handles, bar) = shown(cx);
    assert!(handles == 2 && bar.is_some(), "{handles} {bar:?}");

    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.scrolled = 90.0;
            cx.notify();
        })
    });
    draw(cx);
    assert_eq!(shown(cx), (0, None));
}

fn asked(secure: bool, action: TextInputAction) -> Option<(KeyboardType, bool, TextInputAction)> {
    Some((KeyboardType::Default, secure, action))
}

#[gpui::test]
fn typing_is_reported_and_a_text_set_by_the_app_is_not(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(1, "Ada");
    assert_eq!(app.form.read_with(app.cx, |form, _| form.changes), 0);

    let at = app.at(1, 3);
    app.tap_at(at);
    app.type_text("m");

    assert_eq!(app.form.read_with(app.cx, |form, _| form.changes), 1);
}

#[gpui::test]
fn the_keyboard_type_is_the_one_of_the_field(cx: &mut TestAppContext) {
    let (field, cx) = open(cx, |_, cx| {
        TextField::new("mail", "Email", cx).keyboard(KeyboardType::EmailAddress)
    });

    cx.update(|window, app| field.update(app, |field, cx| field.focus(window, cx)));

    let asked = Some((KeyboardType::EmailAddress, false, TextInputAction::Done));
    assert_eq!(probe::asked(), asked);
}

/// A field in a scrolling page.
struct Scrolled(Entity<TextField>);

impl Render for Scrolled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("scroll")
            .size_full()
            .overflow_y_scroll()
            .child(self.0.clone())
            .child(div().flex_none().h(px(2000.0)))
    }
}

#[gpui::test]
fn a_swipe_that_starts_on_it_scrolls_and_does_not_focus(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, |_, cx| {
        Scrolled(cx.new(|cx| TextField::new("name", NAME, cx)))
    });
    let field = view.read_with(cx, |view, _| view.0.clone());
    let before = cx.debug_bounds("name").unwrap();

    swipe(cx, before.center(), px(-200.0));
    draw(cx);

    assert!(cx.debug_bounds("name").unwrap().top() < before.top());
    assert!(!focused(cx, &field));
}

/// Three fields with a button at their end; the second is disabled.
struct Trailed {
    fields: [Entity<TextField>; 3],
}

impl Render for Trailed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(self.fields.clone())
    }
}

fn trailed(cx: &mut TestAppContext) -> (Count, Entity<Trailed>, &mut VisualTestContext) {
    let clicks = Count::default();
    let seen = clicks.clone();
    let (view, cx) = open(cx, |_, cx| {
        let fields = [("one", "One"), ("off", "Off"), ("two", "Two")].map(|(id, label)| {
            let clicks = clicks.clone();
            cx.new(|cx| {
                TextField::new(id, format!("Field {label}"), cx)
                    .disabled(id == "off")
                    .trailing(Icon::new(CLOSE, label), move |_, _, _| clicks.add())
            })
        });
        Trailed { fields }
    });
    (seen, view, cx)
}

fn trailing(id: &'static str) -> &'static str {
    match id {
        "one" => "one-trailing",
        "off" => "off-trailing",
        _ => "two-trailing",
    }
}

#[gpui::test]
fn the_button_at_the_end_presses_like_any_other(cx: &mut TestAppContext) {
    let (clicks, view, cx) = trailed(cx);

    targets_and_pointers(cx, &clicks, trailing);

    let field = view.read_with(cx, |view, _| view.fields[0].clone());
    assert!(!focused(cx, &field), "a tap on the button took the focus");
    let nodes = tree(cx);
    assert_eq!(node(&nodes, "One")["role"], "Button");
    assert!(
        !node(&nodes, "Off")["on_action"]
            .to_string()
            .contains("Click")
    );
}

#[gpui::test]
fn tab_goes_from_the_field_to_its_button_and_skips_the_disabled(cx: &mut TestAppContext) {
    let (clicks, view, cx) = trailed(cx);
    let fields = view.read_with(cx, |view, _| view.fields.clone());

    press(cx, "tab");
    assert!(focused(cx, &fields[0]));
    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(clicks.get(), 1);
    press(cx, "tab");
    assert!(focused(cx, &fields[2]));
}

#[gpui::test]
fn a_disabled_field_is_neither_focused_nor_typed_in(cx: &mut TestAppContext) {
    let (field, cx) = open(cx, |_, cx| {
        TextField::new("name", NAME, cx)
            .with_text("Ada")
            .disabled(true)
    });
    crate::a11y::probe::take();

    tap(cx, "name");
    cx.update(|window, app| field.update(app, |field, cx| field.focus(window, cx)));
    cx.simulate_input("x");

    assert!(!focused(cx, &field));
    assert_eq!(
        field.read_with(cx, |field, _| field.text().to_owned()),
        "Ada"
    );
    assert_eq!(probe::asked(), None);
    let nodes = tree(cx);
    assert!(
        !node(&nodes, NAME)["on_action"]
            .to_string()
            .contains("Click")
    );
    assert!(
        crate::a11y::probe::take()
            .iter()
            .any(|n| n.disabled && n.role == Role::TextInput)
    );
}

#[gpui::test]
fn a_read_only_field_is_copied_and_not_changed(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    app.fill(0, "one two");
    let field = app.field(0);
    app.cx
        .update(|_, app| field.update(app, |field, cx| field.set_read_only(true, cx)));
    draw(app.cx);

    let at = app.at(0, 5);
    app.long_press(at);
    assert!(app.has_button("Copy"));
    assert!(!app.has_button("Cut") && !app.has_button("Paste"));
    app.tap_button("field-copy");
    app.press("backspace delete enter ctrl-x ctrl-v");
    app.type_text("x");

    assert_eq!(app.clipboard().as_deref(), Some("two"));
    assert_eq!(app.text(0), "one two");
}

#[gpui::test]
fn an_error_is_part_of_the_name_and_shown_under_the_field(cx: &mut TestAppContext) {
    let (field, cx) = open(cx, |_, cx| {
        TextField::new("name", NAME, cx).supporting("As on your card")
    });
    let help = node(&tree(cx), "As on your card");
    assert_eq!(help["role"], "Label");

    cx.update(|_, app| {
        field.update(app, |field, cx| {
            field.set_error(Some("Too short".into()), cx)
        });
    });
    draw(cx);

    let nodes = tree(cx);
    assert_eq!(node(&nodes, "Name, Too short")["role"], "TextInput");
    assert_eq!(node(&nodes, "Too short")["role"], "Label");
}

#[gpui::test]
fn a_search_bar_is_searched_from_the_keyboard(cx: &mut TestAppContext) {
    let submits = Count::default();
    let seen = submits.clone();
    let (_, cx) = open(cx, |_, cx| {
        let field = cx.new(|cx| TextField::search_bar("search", "Search mail", cx));
        cx.subscribe(&field, move |_: &mut Scrolled, _, event, _| {
            if *event == TextFieldEvent::Submitted {
                submits.add();
            }
        })
        .detach();
        Scrolled(field)
    });

    tap(cx, "search");
    cx.simulate_input("cap");
    press(cx, "enter");

    assert_eq!(seen.get(), 1);
    assert_eq!(probe::asked(), asked(false, TextInputAction::Search));
    let bar = node(&tree(cx), "Search mail");
    assert_eq!(
        (bar["role"].as_str(), bar["value"].as_str()),
        (Some("SearchInput"), Some("cap"))
    );
}

/// One field in a narrow box.
struct Narrow(Entity<TextField>);

impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(240.0)).flex().flex_col().child(self.0.clone())
    }
}

fn grows(cx: &mut TestAppContext, variant: Variant) {
    let label = "Rechercher dans les messages et les pièces jointes reçues";
    let (_, cx) = open(cx, |_, cx| {
        Narrow(cx.new(|cx| {
            TextField::new("long", label, cx)
                .variant(variant)
                .placeholder("Un exemple de saisie assez long")
        }))
    });
    let small = cx.debug_bounds("long").unwrap();

    cx.update(|window, _| window.set_rem_size(px(32.0)));
    draw(cx);
    let large = cx.debug_bounds("long").unwrap();

    assert!(large.right() <= px(240.0), "{large:?}");
    assert!(large.size.height > small.size.height, "{small:?} {large:?}");
    assert!(small.size.height >= px(TARGET), "{small:?}");
}

#[gpui::test]
fn a_filled_field_grows_with_the_text_size(cx: &mut TestAppContext) {
    grows(cx, Variant::Filled);
}

#[gpui::test]
fn an_outlined_field_grows_with_the_text_size(cx: &mut TestAppContext) {
    grows(cx, Variant::Outlined);
}

#[gpui::test]
fn a_search_bar_grows_with_the_text_size(cx: &mut TestAppContext) {
    grows(cx, Variant::Search);
}

/// A field in a dialog.
struct Asking {
    state: OverlayState,
    field: Entity<TextField>,
}

impl Render for Asking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dismiss = cx.listener(|this: &mut Self, _, window, cx| {
            this.state.close(window, cx);
            cx.notify();
        });
        OverlayHost::new(div()).overlay(Overlay::new(
            &self.state,
            "Rename",
            self.field.clone(),
            std::rc::Rc::new(dismiss),
        ))
    }
}

#[gpui::test]
fn in_a_dialog_back_closes_the_keyboard_then_the_dialog(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, |window, cx| {
        let mut state = OverlayState::new(cx);
        state.open(window, cx);
        let field = cx.new(|cx| TextField::new("name", NAME, cx));
        Asking { state, field }
    });
    tap(cx, "name");
    probe::set_up(true);

    press(cx, "back");
    assert!(view.read_with(cx, |view, _| view.state.is_open()));
    press(cx, "back");
    assert!(!view.read_with(cx, |view, _| view.state.is_open()));
}

#[gpui::test]
fn a_read_only_field_shows_the_start_of_its_text(cx: &mut TestAppContext) {
    let mut app = setup(cx);
    let field = app.field(0);
    let text = "a line much longer than the field ".repeat(8);
    app.cx.update(|window, app| {
        field.update(app, |field, cx| {
            field.set_read_only(true, cx);
            field.set_text(&text, window, cx);
        });
    });
    draw(app.cx);

    let scroll = app.cx.read(|app| field.read(app).scroll);
    assert_eq!(scroll.x, px(0.0));
}
