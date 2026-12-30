//! Markdown, read-only: headings, lists, emphasis, links, inline code and code blocks, quotes,
//! tables, rules and readings written `{base|reading}` (see [`Ruby`](crate::material::Ruby)).
//! With the `math` feature, `$formulas$` and `$$formulas$$` are typeset as KaTeX would, in the
//! background; one it cannot draw shows its source, and a screen reader reads the source with its
//! commands turned into characters.
//! With the `mermaid` feature, a ```` ```mermaid ```` block of a flowchart, sequence, class, state,
//! entity relationship, user journey, Gantt, pie, timeline, quadrant or git graph diagram is drawn
//! in the colors of the theme. It scrolls sideways when wide. Anything else stays code.
//! It is an entity: it keeps the parsed text and the selection.
//!
//! ```rust,ignore
//! let lesson = cx.new(|cx| Markdown::new("lesson", cx).with_text(&source));
//! // An answer that is being streamed:
//! lesson.update(cx, |lesson, cx| lesson.append(&piece, cx));
//! ```
//!
//! By default it takes the height of its text, for a page that scrolls. With
//! [`Markdown::scrolling`] it fills its parent, scrolls itself and lays out only the blocks in
//! view, which a long text needs.
//!
//! The text is not trusted. HTML is shown as text. Only `http`, `https` and `mailto` links are
//! links, the others stay text. An image is its alternative text, unless the app gives
//! [`Markdown::pictures`]. Reading stops at 512 KiB and nesting at 16 levels.
//!
//! A long press selects a word; the handles grow the selection over paragraphs and the bar
//! copies it as plain text. Dragging a handle does not scroll the page.
//!
//! Without the crate's `word-dictionaries` feature, a long press takes a whole run of
//! Japanese, Chinese, Thai, Khmer, Lao or Burmese, and a line of the last four breaks at
//! spaces (or, wider than the page, between characters).
//!
//! The type scale is that of androidx.compose.material3 (Apache-2.0), [`TypeScaleTokens`].
//! Large headings grow less than the text, as on Android 14.
//!
//! [`TypeScaleTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/TypeScaleTokens.kt

mod gestures;
mod leaf;
mod overlay;
mod parse;
mod select;
#[cfg(test)]
mod tests;
mod view;

use std::collections::BTreeMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, ElementId, FocusHandle, Focusable, KeyBinding,
    ListAlignment, ListState, Pixels, ScrollHandle, SharedString, Window, actions, canvas,
    deferred, div, list, prelude::*, px,
};

use gestures::{Drag, Handle};
use leaf::Laid;
use overlay::Overlay;
use parse::Document;
use select::{Pos, Selection};

actions!(
    pocket_markdown,
    [
        /// Copy the selection.
        Copy,
        /// Select the whole text.
        SelectAll,
        /// Drop the selection.
        Unselect
    ]
);

const KEY_CONTEXT: &str = "Markdown";
/// How far around the view of a scrolling text blocks are laid out.
const OVERDRAW: f32 = 200.0;
/// The family of code. Android and most Linux systems ship it.
const MONO: &str = if cfg!(target_os = "ios") {
    "Menlo"
} else {
    "Droid Sans Mono"
};

pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("ctrl-c", Copy, context),
        KeyBinding::new("cmd-c", Copy, context),
        KeyBinding::new("ctrl-a", SelectAll, context),
        KeyBinding::new("cmd-a", SelectAll, context),
        KeyBinding::new("escape", Unselect, context),
        KeyBinding::new("back", Unselect, context),
    ]);
}

/// The words a [`Markdown`] says or shows, in the app's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// Said after a heading, before its level.
    pub heading: SharedString,
    /// Said after a link.
    pub link: SharedString,
    /// Names a list, before its number of items.
    pub list: SharedString,
    /// Said before the text of an item of a bulleted list.
    pub bullet: SharedString,
    /// Said before the text of a done task.
    pub done: SharedString,
    /// Said before the text of a task to do.
    pub to_do: SharedString,
    /// Names a quote.
    pub quote: SharedString,
    /// Names a code block.
    pub code: SharedString,
    /// Names a Mermaid diagram, before its source.
    pub diagram: SharedString,
    /// Names a table, before its number of rows.
    pub table: SharedString,
    /// Copy the selection.
    pub copy: SharedString,
    /// Select the whole text.
    pub select_all: SharedString,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            heading: "heading level".into(),
            link: "link".into(),
            list: "list, items".into(),
            bullet: "bullet".into(),
            done: "done".into(),
            to_do: "to do".into(),
            quote: "quote".into(),
            code: "code".into(),
            diagram: "diagram".into(),
            table: "table, rows".into(),
            copy: "Copy".into(),
            select_all: "Select all".into(),
        }
    }
}

type OpenLink = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type LoadPicture = Rc<dyn Fn(&str, &str, &mut Window, &mut App) -> Option<AnyElement>>;

/// A run of text as last painted.
struct Drawn {
    layout: Laid,
    /// What the screen around it lets show.
    clip: Bounds<Pixels>,
}

/// A Markdown text. Make one with `cx.new`.
pub struct Markdown {
    id: ElementId,
    document: Document,
    labels: Labels,
    open_link: OpenLink,
    load_picture: Option<LoadPicture>,
    mono: SharedString,
    /// Set when it scrolls itself.
    list: Option<ListState>,
    focus: FocusHandle,
    selection: Option<Selection>,
    /// The runs painted in the last frame, by block and number.
    drawn: BTreeMap<(usize, usize), Drawn>,
    /// The sideways scroll of each code block and table.
    scrolls: BTreeMap<(usize, usize), ScrollHandle>,
    bar: bool,
    handles_shown: [Option<Handle>; 2],
    drag: Option<Drag>,
    /// The ends of the word a long press took, while the finger is down.
    word: Option<(Pos, Pos)>,
    /// What was rendered in the background and is shown.
    #[cfg(any(feature = "math", feature = "mermaid"))]
    held: crate::material::drawing::Held,
}

impl Focusable for Markdown {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Markdown {
    /// An empty text.
    pub fn new(id: impl Into<ElementId>, cx: &mut Context<Self>) -> Self {
        Self {
            id: id.into(),
            document: Document::default(),
            labels: Labels::default(),
            open_link: Rc::new(|url, _, app| app.open_url(url)),
            load_picture: None,
            mono: MONO.into(),
            list: None,
            focus: cx.focus_handle(),
            selection: None,
            drawn: BTreeMap::new(),
            scrolls: BTreeMap::new(),
            bar: false,
            handles_shown: [None; 2],
            drag: None,
            word: None,
            #[cfg(any(feature = "math", feature = "mermaid"))]
            held: Default::default(),
        }
    }

    /// The text it starts with.
    pub fn with_text(mut self, text: &str) -> Self {
        self.document.set(text);
        if let Some(list) = &self.list {
            list.reset(self.document.blocks.len());
        }
        self
    }

    /// Fill the parent and scroll, laying out only what is in view.
    pub fn scrolling(mut self) -> Self {
        let count = self.document.blocks.len();
        self.list = Some(ListState::new(count, ListAlignment::Top, px(OVERDRAW)));
        self
    }

    /// The words it says and shows; English by default.
    pub fn labels(mut self, labels: Labels) -> Self {
        self.labels = labels;
        self
    }

    /// What opening a link does; the system opens it by default. Only `http`, `https` and
    /// `mailto` links get here.
    pub fn on_link(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.open_link = Rc::new(open);
        self
    }

    /// Draw images. It is given the address and the alternative text, both untrusted, and
    /// decides whether to fetch anything. They are drawn under their paragraph; `None` leaves
    /// only the alternative text.
    pub fn pictures(
        mut self,
        load: impl Fn(&str, &str, &mut Window, &mut App) -> Option<AnyElement> + 'static,
    ) -> Self {
        self.load_picture = Some(Rc::new(load));
        self
    }

    /// The font family of code.
    pub fn mono_font(mut self, family: impl Into<SharedString>) -> Self {
        self.mono = family.into();
        self
    }

    /// The Markdown source, cut at 512 KiB.
    pub fn source(&self) -> &str {
        self.document.source()
    }

    /// Whether text was dropped for being over 512 KiB.
    pub fn is_truncated(&self) -> bool {
        self.document.truncated
    }

    /// The selected text, without formatting; empty when nothing is selected.
    pub fn selected_text(&self) -> String {
        self.selection
            .map(|selection| select::plain_text(&self.document.blocks, &selection))
            .unwrap_or_default()
    }

    /// Replace the whole text.
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.document.set(text);
        self.unselect();
        self.scrolls.clear();
        if let Some(list) = &self.list {
            list.reset(self.document.blocks.len());
        }
        cx.notify();
    }

    /// Add `text` at the end, parsing again only the end of the text. The selection stays when
    /// what it covers did not change.
    pub fn append(&mut self, text: &str, cx: &mut Context<Self>) {
        let selected = self.selected_text();
        let count = self.document.blocks.len();
        let from = self.document.append(text);
        if let Some(list) = &self.list {
            let added = self.document.blocks.len().saturating_sub(from);
            list.splice(from..count, added);
        }
        if self.selected_text() != selected {
            self.unselect();
        }
        cx.notify();
    }

    /// Drop the selection, its handles and its bar.
    pub fn unselect(&mut self) {
        self.selection = None;
        self.bar = false;
        self.drag = None;
        self.word = None;
        self.handles_shown = [None; 2];
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let text = self.selected_text();
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        self.unselect();
        cx.notify();
    }

    fn select_all(&mut self, cx: &mut Context<Self>) {
        let mut leaves = Vec::new();
        let Some((last, block)) = self.document.blocks.iter().enumerate().next_back() else {
            return;
        };
        block.node.leaves(&mut leaves);
        let end = leaves.last().map_or(Pos::default(), |leaf| Pos {
            block: last,
            leaf: leaf.id,
            offset: leaf.text.len(),
        });
        self.selection = Some(Selection {
            anchor: Pos::default(),
            head: end,
        });
        self.bar = true;
        cx.notify();
    }
}

impl Render for Markdown {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The runs painted this frame record themselves again.
        self.drawn.clear();
        #[cfg(any(feature = "math", feature = "mermaid"))]
        self.held.borrow_mut().clear();
        let view = cx.entity();
        let body = match self.list.clone() {
            Some(state) => list(state, {
                let view = view.clone();
                move |index, item_window, app| {
                    view.update(app, |this, item_cx| this.block(index, item_window, item_cx))
                }
            })
            .size_full()
            .into_any_element(),
            None => div()
                .flex()
                .flex_col()
                .children((0..self.document.blocks.len()).map(|i| self.block(i, window, cx)))
                .into_any_element(),
        };
        let hit = view.clone();
        div()
            .id(self.id.clone())
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Copy, _, cx| {
                if this.selection.is_none() {
                    cx.propagate();
                }
                this.copy(cx);
            }))
            .on_action(cx.listener(|this, _: &SelectAll, _, cx| this.select_all(cx)))
            .on_action(cx.listener(|this, _: &Unselect, _, cx| {
                if this.selection.is_none() {
                    cx.propagate();
                }
                this.unselect();
                cx.notify();
            }))
            .relative()
            .w_full()
            .min_w_0()
            .when(self.list.is_some(), |root| root.size_full())
            .child(
                canvas(
                    |bounds, prepainting, _| gestures::hitbox(bounds, prepainting),
                    move |_, hitbox, painting, _| gestures::listen(&hit, hitbox, painting),
                )
                .absolute()
                .size_full(),
            )
            .child(body)
            .when(self.selection.is_some(), |root| {
                root.child(deferred(Overlay::new(view)))
            })
    }
}
