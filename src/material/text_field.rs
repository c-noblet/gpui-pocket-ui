//! Material 3 text field: one line, several lines or a secret, filled or outlined, and the
//! search bar. It is an entity, because the keyboard, the selection and a long press need one.
//!
//! ```rust,ignore
//! let name = cx.new(|cx| TextField::new("name", "Name", cx).supporting("As on your card"));
//! let search = cx.new(|cx| TextField::search_bar("search", "Search", cx));
//! cx.subscribe(&search, |this, field, event: &TextFieldEvent, cx| match event {
//!     TextFieldEvent::Changed => this.filter(field.read(cx).text(), cx),
//!     TextFieldEvent::Submitted => {}
//! })
//! .detach();
//! ```
//!
//! Give the search bar or the field a parent with a width: it takes all of it.
//!
//! **Options.** `fill` gives the box a background role, for an outlined field on a grey page.
//! `hide_label` keeps the label for screen readers only. `height` lowers or raises the box
//! from 56 dp, down to 40; the field keeps a touch area of 48 dp.
//!
//! ```rust,ignore
//! let amount = cx.new(|cx| {
//!     TextField::new("amount", "Amount", cx)
//!         .variant(Variant::Outlined)
//!         .fill(|colors| colors.surface_container_lowest)
//!         .hide_label()
//!         .height(48.0)
//! });
//! ```
//!
//! Next to a [`Button`](crate::material::Button) of the same height, centre the row
//! (`items_center`): the button keeps 4 dp of target around what it draws.
//!
//! **Enter.** In a field of one line, Enter and the keyboard's action key send
//! [`TextFieldEvent::Submitted`] and close the keyboard.
//! [`TextField::keep_keyboard_on_submit`] leaves it up, with the focus, for a field that is
//! filled again and again.
//!
//! **Words.** A double tap, a long press and ctrl+arrows go by words. Without the crate's
//! `word-dictionaries` feature, a run of Japanese, Chinese, Thai, Khmer, Lao or Burmese is
//! taken as one word.
//!
//! <https://m3.material.io/components/text-fields/specs>
//! <https://m3.material.io/components/search/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0): the tokens
//! [`FilledTextFieldTokens`], [`OutlinedTextFieldTokens`], [`SearchBarTokens`] and
//! [`TextFieldDefaults`].
//!
//! [`FilledTextFieldTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/FilledTextFieldTokens.kt
//! [`OutlinedTextFieldTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/OutlinedTextFieldTokens.kt
//! [`SearchBarTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SearchBarTokens.kt
//! [`TextFieldDefaults`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/TextFieldDefaults.kt
//!
//! Nothing here logs, and a secret is drawn as marks: it reaches neither the accessibility
//! tree nor the clipboard. Copy and paste use the system clipboard of gpui-pocket.

mod commands;
mod gestures;
mod ime;
mod keyboard;
mod layout;
pub(crate) mod model;
#[cfg(test)]
mod option_tests;
pub(crate) mod overlay;
#[cfg(test)]
mod placeholder_tests;
#[cfg(test)]
mod tests;
mod view;

use std::ops::Range;
use std::rc::Rc;

pub use gpui::Autocapitalize;
use gpui::{
    App, Bounds, ClickEvent, Context, ElementId, EventEmitter, FocusHandle, Focusable, Hsla,
    Pixels, Point, SharedString, Task, TextInputAction, Window,
};
pub use gpui_pocket::KeyboardType;

use crate::icon::{self, Icon};
use crate::pressable::OnClick;
use crate::theme::Colors;

use gestures::{Drag, Handle};
use layout::Frame;
use model::Editor;

pub(crate) use commands::bind_keys;
pub(crate) use layout::AROUND;

/// Height of the box unless [`TextField::height`] says otherwise (`TextFieldDefaults.MinHeight`,
/// `SearchBarTokens.ContainerHeight`).
pub(crate) const HEIGHT: f32 = 56.0;
/// The lowest box: a line of text with room around it.
pub(crate) const MIN_HEIGHT: f32 = 40.0;

/// What the field takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    /// One line; Enter submits.
    #[default]
    Line,
    /// Several lines; Enter breaks the line.
    Multiline,
    /// One masked line that nothing can read back.
    Secret,
}

/// How the field looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    /// A filled box with a line under it, the label above.
    #[default]
    Filled,
    /// An outlined box, the label above.
    Outlined,
    /// The search bar: a pill that shows the label while empty.
    Search,
}

/// What the app hears from a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFieldEvent {
    /// The user changed the text.
    Changed,
    /// Enter, or the action key of the keyboard, in a field of one line.
    Submitted,
}

/// The names of the buttons over a selection, in the app's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// Move the selection to the clipboard.
    pub cut: SharedString,
    /// Copy the selection.
    pub copy: SharedString,
    /// Replace the selection with the clipboard.
    pub paste: SharedString,
    /// Select the whole text.
    pub select_all: SharedString,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            cut: "Cut".into(),
            copy: "Copy".into(),
            paste: "Paste".into(),
            select_all: "Select all".into(),
        }
    }
}

/// A button at the end of the field.
struct Trailing {
    icon: Icon,
    on_click: OnClick,
}

/// A text field or a search bar. Make one with `cx.new`.
pub struct TextField {
    id: ElementId,
    label: SharedString,
    kind: Kind,
    variant: Variant,
    keyboard: KeyboardType,
    capitalize: Autocapitalize,
    placeholder: Option<SharedString>,
    supporting: Option<SharedString>,
    error: Option<SharedString>,
    leading: Option<SharedString>,
    trailing: Option<Trailing>,
    labels: Labels,
    fill: Option<fn(&Colors) -> Hsla>,
    label_hidden: bool,
    height: f32,
    disabled: bool,
    read_only: bool,
    /// Submitting leaves the keyboard up.
    keeps_keyboard: bool,
    editor: Editor,
    focus: FocusHandle,
    frame: Frame,
    scroll: Point<Pixels>,
    /// The caret must be scrolled into view at the next frame.
    reveal: bool,
    /// It had the focus at the last frame.
    focused: bool,
    bar: bool,
    handles: bool,
    /// Where the overlay drew the start and end handles, and the bar.
    handles_shown: [Option<Handle>; 2],
    bar_bounds: Option<Bounds<Pixels>>,
    drag: Option<Drag>,
    /// The word a long press took, while the finger is down.
    word: Option<Range<usize>>,
    /// Where the mouse was pressed, while it is down.
    pressed: Option<Point<Pixels>>,
    hold: Task<()>,
    /// The keyboard has been told what this field wants since it took the focus.
    configured: bool,
}

impl EventEmitter<TextFieldEvent> for TextField {}

impl Focusable for TextField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextField {
    /// A filled field of one line. `label` names it on screen and to screen readers.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: Kind::Line,
            variant: Variant::Filled,
            keyboard: KeyboardType::Default,
            capitalize: Autocapitalize::None,
            placeholder: None,
            supporting: None,
            error: None,
            leading: None,
            trailing: None,
            labels: Labels::default(),
            fill: None,
            label_hidden: false,
            height: HEIGHT,
            disabled: false,
            read_only: false,
            keeps_keyboard: false,
            editor: Editor::new(true),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            frame: Frame::default(),
            scroll: Point::default(),
            reveal: false,
            focused: false,
            bar: false,
            handles: false,
            handles_shown: [None; 2],
            bar_bounds: None,
            drag: None,
            word: None,
            pressed: None,
            hold: Task::ready(()),
            configured: false,
        }
    }

    /// The search bar, with a magnifying glass. `label` is shown while it is empty.
    pub fn search_bar(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new(id, label, cx)
            .variant(Variant::Search)
            .leading_icon(icon::SEARCH)
    }

    /// What it takes; one line by default.
    pub fn kind(mut self, kind: Kind) -> Self {
        let text = self.editor.text().to_owned();
        self.kind = kind;
        self.editor = Editor::new(kind != Kind::Multiline);
        self.editor.set_text(&text);
        self
    }

    /// How it looks.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Which keyboard it asks for.
    pub fn keyboard(mut self, keyboard: KeyboardType) -> Self {
        self.keyboard = keyboard;
        self
    }

    /// What shows while the field is empty. A field of one line keeps it on one line,
    /// ended by "…" when it does not fit; a multi-line field wraps it. A screen reader is
    /// given all of it.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// A line of help under the field.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// An SVG drawn before the text. It says nothing to screen readers.
    pub fn leading_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.leading = Some(path.into());
        self
    }

    /// A button at the end of the field.
    pub fn trailing(
        mut self,
        icon: Icon,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.trailing = Some(Trailing {
            icon,
            on_click: Rc::new(on_click),
        });
        self
    }

    /// The names of the buttons over a selection; English by default.
    pub fn labels(mut self, labels: Labels) -> Self {
        self.labels = labels;
        self
    }

    /// What the box is filled with, in every variant; an outlined one is transparent
    /// without it. Take a surface role: the text keeps its colour.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Do not draw the label above the box. It still names the field to screen readers, and
    /// a search bar shows it while empty as before.
    pub fn hide_label(mut self) -> Self {
        self.label_hidden = true;
        self
    }

    /// The smallest height of the box, in dp; 56 by default, 40 at least. The room above and
    /// below the text follows, and large or multiline text still makes it taller.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(MIN_HEIGHT);
        self
    }

    /// The text it starts with.
    pub fn with_text(mut self, text: &str) -> Self {
        self.replace_text(text);
        self
    }

    /// Greyed, and neither focused nor read.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Focused, selected and copied, but not changed.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        if read_only {
            self.editor.place(0);
        }
        self
    }

    /// Which letters the soft keyboard makes capitals by itself; none by default. It follows
    /// the text and the caret, and the user can still turn its shift key off. A secret and
    /// any [`TextField::keyboard`] but the default one get no capitals.
    pub fn autocapitalize(mut self, capitalize: Autocapitalize) -> Self {
        self.capitalize = capitalize;
        self
    }

    /// Enter sends [`TextFieldEvent::Submitted`] and leaves the keyboard and the focus
    /// where they are. A multiline field submits nothing, so it changes nothing there.
    pub fn keep_keyboard_on_submit(mut self) -> Self {
        self.keeps_keyboard = true;
        self
    }

    /// What is typed. For a secret, this is the only way to read it.
    pub fn text(&self) -> &str {
        self.editor.text()
    }

    fn replace_text(&mut self, text: &str) {
        self.editor.set_text(text);
        if self.read_only {
            // A text to read shows its start.
            self.editor.place(0);
        }
    }

    /// Replace the text, caret at the end, or at the start of a read-only field.
    /// [`TextFieldEvent::Changed`] is not sent.
    pub fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text(text);
        self.edited(window, cx);
    }

    /// Show `error` in place of the supporting text and add it to what names the field.
    pub fn set_error(&mut self, error: Option<SharedString>, cx: &mut Context<Self>) {
        self.error = error;
        cx.notify();
    }

    /// Rename the field, for an app whose language changes while it runs. Like the other
    /// texts, this keeps what is typed, the selection, the focus and the keyboard.
    pub fn set_label(&mut self, label: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.label = label.into();
        cx.notify();
    }

    /// See [`TextField::placeholder`].
    pub fn set_placeholder(&mut self, placeholder: Option<SharedString>, cx: &mut Context<Self>) {
        self.placeholder = placeholder;
        cx.notify();
    }

    /// See [`TextField::labels`].
    pub fn set_labels(&mut self, labels: Labels, cx: &mut Context<Self>) {
        self.labels = labels;
        cx.notify();
    }

    /// Change the line of help.
    pub fn set_supporting(&mut self, text: Option<SharedString>, cx: &mut Context<Self>) {
        self.supporting = text;
        cx.notify();
    }

    /// See [`TextField::disabled`].
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        self.close_overlay();
        cx.notify();
    }

    /// See [`TextField::read_only`].
    pub fn set_read_only(&mut self, read_only: bool, cx: &mut Context<Self>) {
        self.read_only = read_only;
        self.close_overlay();
        cx.notify();
    }

    /// Take the focus and bring the keyboard up, also after Back closed it.
    pub fn focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        // Before the focus: the platform opens the keyboard with what it was last told.
        self.configure_keyboard();
        window.focus(&self.focus, cx);
        if self.editable() {
            window.request_virtual_keyboard();
        }
    }

    /// [`TextField::focus`] with the text selected, for typing over it.
    pub(super) fn focus_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus(window, cx);
        self.editor.select_all();
        self.moved(window, cx);
    }

    fn editable(&self) -> bool {
        !self.disabled && !self.read_only
    }

    fn is_secret(&self) -> bool {
        self.kind == Kind::Secret
    }

    fn configure_keyboard(&mut self) {
        let action = match (self.variant, self.kind) {
            (Variant::Search, _) => TextInputAction::Search,
            (_, Kind::Line | Kind::Secret) => TextInputAction::Done,
            (_, Kind::Multiline) => TextInputAction::Enter,
        };
        keyboard::configure(self.keyboard, self.is_secret(), action);
        self.configured = true;
    }

    fn edited(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reveal = true;
        self.close_overlay();
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    /// [`TextField::edited`], by the user.
    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.edited(window, cx);
        cx.emit(TextFieldEvent::Changed);
    }

    fn moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reveal = true;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn close_overlay(&mut self) {
        self.bar = false;
        self.handles = false;
        self.drag = None;
        self.word = None;
        self.handles_shown = [None; 2];
        self.bar_bounds = None;
    }
}
