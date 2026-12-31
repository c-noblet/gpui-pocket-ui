//! The keyboard: what it reads of the field and what it writes.

use std::ops::Range;

use gpui::{
    Bounds, Context, EntityInputHandler, Pixels, Point, TextInputConfiguration, UTF16Selection,
    Window, px, size,
};

use super::layout::CARET_WIDTH;
use super::{Kind, TextField};

impl EntityInputHandler for TextField {
    fn text_input_configuration(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> TextInputConfiguration {
        TextInputConfiguration {
            autocapitalize: self.capitalize,
            ..TextInputConfiguration::default()
        }
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let inside = self.editor.range_from_utf16(&range);
        adjusted.replace(self.editor.range_to_utf16(&inside));
        Some(self.editor.text_utf16(&range, self.is_secret()))
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.editor.range_to_utf16(&self.editor.selection()),
            reversed: self.editor.is_reversed(),
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.editor
            .composing()
            .map(|range| self.editor.range_to_utf16(&range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.unmark();
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        // A keyboard's Enter arrives as a line break.
        let typed = text
            .strip_suffix('\n')
            .filter(|_| self.kind != Kind::Multiline);
        let submit = typed.is_some();
        let text = typed.unwrap_or(text);
        if self.editable() && !(submit && text.is_empty()) {
            self.editor.replace_utf16(range, text);
            self.typed(window, cx);
        }
        if submit {
            self.enter(window, cx);
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editable() {
            self.editor.compose_utf16(range, text, selected);
            self.typed(window, cx);
        }
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor.select_utf16(range);
        self.close_overlay();
        self.moved(window, cx);
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.editor.len_utf16())
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let at = self.window_position(self.editor.range_from_utf16(&range).start);
        Some(Bounds::new(
            at,
            size(px(CARET_WIDTH), self.frame.shaped.line_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let offset = self.offset_at(position);
        Some(self.editor.range_to_utf16(&(offset..offset)).start)
    }
}
