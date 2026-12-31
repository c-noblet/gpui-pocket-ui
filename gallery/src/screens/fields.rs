//! Text fields and the search bar.

use gpui::{App, ClickEvent, Context, Div, Entity, SharedString, Window, div, prelude::*};
use gpui_pocket_ui::icon::{self, Icon};
use gpui_pocket_ui::material::button;
use gpui_pocket_ui::material::text_field::{Autocapitalize, KeyboardType, Kind, Labels, Variant};
use gpui_pocket_ui::material::{Button, TextField, TextFieldEvent};

use super::Router;

use crate::common::{column, section_label};

/// The shortest user name the page accepts.
const USER_NAME_MIN: usize = 3;

/// The fields of the page.
pub(crate) struct State {
    search: Entity<TextField>,
    plain: Vec<Entity<TextField>>,
    states: Vec<Entity<TextField>>,
    compact: Compact,
    /// What was last submitted, never a secret.
    submitted: Option<SharedString>,
}

impl State {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Router>) -> Self {
        let mut plain = plain(cx);
        plain.push(again(window, cx));
        Self {
            search: search(cx),
            plain,
            states: states(cx),
            compact: compact(cx),
            submitted: None,
        }
    }
}

fn search(cx: &mut Context<Router>) -> Entity<TextField> {
    let search = cx.new(|cx| TextField::search_bar("field-search", "Search mail", cx));
    cx.subscribe(&search, |router, field, event, cx| {
        if *event == TextFieldEvent::Submitted {
            router.fields.submitted = Some(field.read(cx).text().to_owned().into());
            cx.notify();
        }
    })
    .detach();
    search
}

/// The kinds and looks of a field.
fn plain(cx: &mut Context<Router>) -> Vec<Entity<TextField>> {
    let name = cx.new(|cx| {
        TextField::new("field-name", "Full name", cx)
            .placeholder("Ada Lovelace")
            .autocapitalize(Autocapitalize::Words)
    });
    cx.subscribe(&name, |router, field, event, cx| {
        if *event == TextFieldEvent::Submitted {
            router.fields.submitted = Some(field.read(cx).text().to_owned().into());
            cx.notify();
        }
    })
    .detach();
    let email = cx.new(|cx| {
        TextField::new("field-email", "Email", cx)
            .variant(Variant::Outlined)
            .keyboard(KeyboardType::EmailAddress)
            .supporting("Outlined, with the email keyboard")
    });
    let note = cx.new(|cx| {
        TextField::new("field-note", "Note", cx)
            .kind(Kind::Multiline)
            .autocapitalize(Autocapitalize::Sentences)
    });
    let password = cx.new(|cx| {
        TextField::new("field-password", "Password", cx)
            .variant(Variant::Outlined)
            .kind(Kind::Secret)
    });
    let query = cx.new(|cx| {
        let field = cx.weak_entity();
        TextField::new("field-clear", "With icons", cx)
            .autocapitalize(Autocapitalize::Sentences)
            .leading_icon(icon::SEARCH)
            .trailing(Icon::new(icon::CLOSE, "Clear"), move |_, window, app| {
                // Gone with the page: nothing left to clear.
                field
                    .update(app, |this, field_cx| this.set_text("", window, field_cx))
                    .ok();
            })
    });
    vec![name, email, note, password, query]
}

/// Enter sends the text, empties the field and leaves the keyboard up.
fn again(window: &mut Window, cx: &mut Context<Router>) -> Entity<TextField> {
    let again = cx.new(|cx| {
        TextField::new("field-again", "Shopping item", cx)
            .supporting("Enter adds it and keeps the keyboard")
            .autocapitalize(Autocapitalize::Sentences)
            .keep_keyboard_on_submit()
    });
    cx.subscribe_in(&again, window, |router, field, event, window, cx| {
        if *event == TextFieldEvent::Submitted {
            router.fields.submitted = Some(field.read(cx).text().to_owned().into());
            field.update(cx, |field, cx| field.set_text("", window, cx));
            cx.notify();
        }
    })
    .detach();
    again
}

/// Error, disabled and read only.
fn states(cx: &mut Context<Router>) -> Vec<Entity<TextField>> {
    let user = cx.new(|cx| {
        TextField::new("field-user", "User name", cx)
            .with_text("ab")
            .supporting("At least 3 characters")
    });
    user.update(cx, |field, cx| field.set_error(user_error("ab"), cx));
    cx.subscribe(&user, |_, field, _, cx| {
        let error = user_error(field.read(cx).text());
        field.update(cx, |this, field_cx| this.set_error(error, field_cx));
    })
    .detach();
    let disabled = cx.new(|cx| {
        TextField::new("field-disabled", "Disabled", cx)
            .with_text("Cannot be edited")
            .disabled(true)
    });
    let read_only = cx.new(|cx| {
        TextField::new("field-read-only", "Read only", cx)
            .variant(Variant::Outlined)
            .with_text("Can be selected and copied")
            .read_only(true)
    });
    vec![user, disabled, read_only]
}

/// Filled, without a drawn label, and lower than 56.
struct Compact {
    /// Beside a button of the same height.
    beside: Entity<TextField>,
    rest: Vec<Entity<TextField>>,
}

fn compact(cx: &mut Context<Router>) -> Compact {
    let beside = cx.new(|cx| {
        TextField::new("field-add", "New item", cx)
            .variant(Variant::Outlined)
            .placeholder("Label hidden, 48 high")
            .autocapitalize(Autocapitalize::Sentences)
            .fill(|colors| colors.surface_container_lowest)
            .hide_label()
            .height(48.0)
    });
    let low = cx.new(|cx| {
        TextField::new("field-low", "40 high, filled", cx)
            .variant(Variant::Outlined)
            .fill(|colors| colors.surface_container_high)
            .height(40.0)
    });
    let icons = cx.new(|cx| {
        TextField::new("field-low-icons", "40 high with icons", cx)
            .leading_icon(icon::SEARCH)
            .trailing(Icon::new(icon::CLOSE, "Clear"), |_, _, _| {})
            .height(40.0)
    });
    let long = cx.new(|cx| {
        TextField::new("field-long-hint", "Shop", cx)
            .placeholder("Name of the shop, or of the person who did the shopping")
            .hide_label()
            .height(48.0)
    });
    let bar =
        cx.new(|cx| TextField::search_bar("field-low-search", "Search, 40 high", cx).height(40.0));
    Compact {
        beside,
        rest: vec![low, icons, bar, long],
    }
}

/// Centred, so that the field and what the button draws line up. The button empties the
/// field and the suggestion replaces its text, also in the middle of a word.
fn beside_a_button(field: &Entity<TextField>) -> Div {
    let set = |text: &'static str| {
        let field = field.clone();
        move |_: &ClickEvent, window: &mut Window, app: &mut App| {
            field.update(app, |field, cx| field.set_text(text, window, cx));
        }
    };
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(div().flex_1().min_w_0().child(field.clone()))
        .child(
            Button::new("field-add-oat", "Oat milk")
                .variant(button::Variant::Text)
                .on_click(set("Oat milk")),
        )
        .child(
            Button::icon("field-add-go", Icon::new(icon::ADD, "Add"))
                .height(48.0)
                .on_click(set("")),
        )
}

fn user_error(name: &str) -> Option<SharedString> {
    (name.chars().count() < USER_NAME_MIN).then(|| "The user name is too short".into())
}

/// The texts of a field, changed while it is used.
fn language(field: &Entity<TextField>) -> Div {
    let button = |label: &'static str, texts: [&'static str; 2], words: Labels| {
        let field = field.clone();
        Button::new(label, label)
            .variant(button::Variant::Text)
            .on_click(move |_, _, app| {
                field.update(app, |field, cx| {
                    field.set_label(texts[0], cx);
                    field.set_placeholder(Some(texts[1].into()), cx);
                    field.set_labels(words.clone(), cx);
                });
            })
    };
    let french = Labels {
        cut: "Couper".into(),
        copy: "Copier".into(),
        paste: "Coller".into(),
        select_all: "Tout sélectionner".into(),
    };
    div()
        .flex()
        .gap_2()
        .child(button(
            "English",
            ["Full name", "Ada Lovelace"],
            Labels::default(),
        ))
        .child(button("Français", ["Nom complet", "Ada Lovelace"], french))
}

/// The page.
pub(crate) fn render(state: &State) -> Div {
    let submitted = state
        .submitted
        .as_ref()
        .map(|name| div().child(SharedString::from(format!("Submitted: {name}"))));
    column()
        .child(section_label("Search bar"))
        .child(state.search.clone())
        .child(section_label("Kinds and looks"))
        .children(state.plain.clone())
        .children(state.plain.first().map(language))
        .children(submitted)
        .child(section_label("Compact and filled"))
        .child(beside_a_button(&state.compact.beside))
        .children(state.compact.rest.clone())
        .child(section_label("States"))
        .children(state.states.clone())
}
