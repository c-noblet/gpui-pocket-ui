//! The keys of the field, and the commands of the bar over a selection.

use gpui::{
    App, ClipboardItem, Context, Div, KeyBinding, Stateful, Window, actions, point, prelude::*, px,
};

use super::{Kind, TextField, TextFieldEvent, keyboard};

actions!(
    pocket_field,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        Up,
        Down,
        SelectUp,
        SelectDown,
        Home,
        End,
        SelectHome,
        SelectEnd,
        Enter,
        SelectAll,
        Copy,
        Cut,
        Paste,
        /// Back while the field has the focus: the keyboard goes first.
        Close
    ]
);

const KEY_CONTEXT: &str = "TextField";

pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("ctrl-left", WordLeft, context),
        KeyBinding::new("ctrl-right", WordRight, context),
        KeyBinding::new("ctrl-shift-left", SelectWordLeft, context),
        KeyBinding::new("ctrl-shift-right", SelectWordRight, context),
        KeyBinding::new("shift-up", SelectUp, context),
        KeyBinding::new("shift-down", SelectDown, context),
        KeyBinding::new("shift-home", SelectHome, context),
        KeyBinding::new("shift-end", SelectEnd, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("enter", Enter, context),
        KeyBinding::new("ctrl-a", SelectAll, context),
        KeyBinding::new("ctrl-c", Copy, context),
        KeyBinding::new("ctrl-x", Cut, context),
        KeyBinding::new("ctrl-v", Paste, context),
        KeyBinding::new("back", Close, context),
        KeyBinding::new("escape", Close, context),
    ]);
}

/// A command, as a button of the bar or a key runs it.
pub(super) type Command = fn(&mut TextField, &mut Window, &mut Context<TextField>);

impl TextField {
    pub(super) fn copy(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let selected = self.editor.selected_text();
        if !self.is_secret() && !selected.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(selected.to_owned()));
        }
        self.close_overlay();
        cx.notify();
    }

    pub(super) fn cut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() || self.is_secret() || self.editor.selection().is_empty() {
            return;
        }
        self.copy(window, cx);
        self.editor.insert("");
        self.typed(window, cx);
    }

    pub(super) fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        let Some(mut text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        if self.is_secret() {
            // A copied key often ends with a line break.
            text.truncate(text.trim_end_matches(['\n', '\r']).len());
        }
        self.editor.insert(&text);
        self.typed(window, cx);
    }

    pub(super) fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.unmark();
        self.editor.select_all();
        self.bar = true;
        self.handles = true;
        self.moved(window, cx);
    }

    pub(super) fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.kind == Kind::Multiline {
            if self.editable() {
                self.editor.insert("\n");
                self.typed(window, cx);
            }
            return;
        }
        self.editor.unmark();
        cx.emit(TextFieldEvent::Submitted);
        // As with Done in other Android apps, the keyboard goes once the text is sent.
        if !self.keeps_keyboard && keyboard::visible(window) {
            keyboard::hide(window);
        }
    }

    /// One visual line up or down.
    fn vertical(&mut self, lines: f32, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        let shaped = &self.frame.shaped;
        let at = shaped.position(self.to_drawn(self.editor.caret()));
        let height = f32::from(shaped.line_height);
        let target = point(at.x, px(f32::from(at.y) + height * (lines + 0.5)));
        let offset = self.offset_of_drawn(shaped.offset_at(target));
        self.editor.move_to(offset, extend);
        self.close_overlay();
        self.moved(window, cx);
    }

    /// Back and escape close the keyboard, then the bar, then go on to what is around.
    fn close(&mut self, _: &Close, window: &mut Window, cx: &mut Context<Self>) {
        if keyboard::visible(window) {
            keyboard::hide(window);
        } else if self.bar || self.handles {
            self.close_overlay();
            cx.notify();
        } else {
            cx.propagate();
        }
    }

    fn delete(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        if forward {
            self.editor.delete_forward();
        } else {
            self.editor.delete_backward();
        }
        self.typed(window, cx);
    }

    /// Move or extend the selection; a plain move also closes the bar.
    fn caret_to(
        &mut self,
        step: fn(&mut super::Editor, bool),
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        step(&mut self.editor, extend);
        if !extend {
            self.close_overlay();
        }
        self.moved(window, cx);
    }

    /// Wires the keys that edit.
    pub(super) fn edit_keys(element: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        element
            .key_context(KEY_CONTEXT)
            .on_action(cx.listener(|field, _: &Backspace, w, cx| field.delete(false, w, cx)))
            .on_action(cx.listener(|field, _: &Delete, w, cx| field.delete(true, w, cx)))
            .on_action(cx.listener(|field, _: &Enter, w, cx| field.enter(w, cx)))
            .on_action(cx.listener(|field, _: &SelectAll, w, cx| field.select_all(w, cx)))
            .on_action(cx.listener(|field, _: &Copy, w, cx| field.copy(w, cx)))
            .on_action(cx.listener(|field, _: &Cut, w, cx| field.cut(w, cx)))
            .on_action(cx.listener(|field, _: &Paste, w, cx| field.paste(w, cx)))
            .on_action(cx.listener(Self::close))
    }

    /// Wires the keys that move or select by grapheme and line.
    pub(super) fn arrow_keys(element: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        element
            .on_action(
                cx.listener(|f, _: &Left, w, cx| f.caret_to(super::Editor::left, false, w, cx)),
            )
            .on_action(
                cx.listener(|f, _: &Right, w, cx| f.caret_to(super::Editor::right, false, w, cx)),
            )
            .on_action(
                cx.listener(|f, _: &SelectLeft, w, cx| {
                    f.caret_to(super::Editor::left, true, w, cx)
                }),
            )
            .on_action(cx.listener(|f, _: &SelectRight, w, cx| {
                f.caret_to(super::Editor::right, true, w, cx)
            }))
            .on_action(cx.listener(|f, _: &Up, w, cx| f.vertical(-1.0, false, w, cx)))
            .on_action(cx.listener(|f, _: &Down, w, cx| f.vertical(1.0, false, w, cx)))
            .on_action(cx.listener(|f, _: &SelectUp, w, cx| f.vertical(-1.0, true, w, cx)))
            .on_action(cx.listener(|f, _: &SelectDown, w, cx| f.vertical(1.0, true, w, cx)))
    }

    /// Wires the keys that move or select by word and end.
    pub(super) fn jump_keys(element: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        element
            .on_action(cx.listener(|f, _: &WordLeft, w, cx| {
                f.caret_to(super::Editor::word_left, false, w, cx);
            }))
            .on_action(cx.listener(|f, _: &WordRight, w, cx| {
                f.caret_to(super::Editor::word_right, false, w, cx);
            }))
            .on_action(cx.listener(|f, _: &SelectWordLeft, w, cx| {
                f.caret_to(super::Editor::word_left, true, w, cx);
            }))
            .on_action(cx.listener(|f, _: &SelectWordRight, w, cx| {
                f.caret_to(super::Editor::word_right, true, w, cx);
            }))
            .on_action(cx.listener(|f, _: &Home, w, cx| f.caret_to(to_start, false, w, cx)))
            .on_action(cx.listener(|f, _: &End, w, cx| f.caret_to(to_end, false, w, cx)))
            .on_action(cx.listener(|f, _: &SelectHome, w, cx| f.caret_to(to_start, true, w, cx)))
            .on_action(cx.listener(|f, _: &SelectEnd, w, cx| f.caret_to(to_end, true, w, cx)))
    }
}

fn to_start(editor: &mut super::Editor, extend: bool) {
    editor.move_to(0, extend);
}

fn to_end(editor: &mut super::Editor, extend: bool) {
    editor.move_to(usize::MAX, extend);
}
