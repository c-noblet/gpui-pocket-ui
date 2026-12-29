//! Text fields and the search bar.

use gpui::{Context, Div, Entity, SharedString, div, prelude::*};
use gpui_pocket_ui::icon::{self, Icon};
use gpui_pocket_ui::material::text_field::{KeyboardType, Kind, Variant};
use gpui_pocket_ui::material::{MaterialTheme, TextField, TextFieldEvent};

use super::Router;

use crate::common::{column, section_label};

/// The shortest user name the page accepts.
const USER_NAME_MIN: usize = 3;

/// The fields of the page.
pub(crate) struct State {
    search: Entity<TextField>,
    plain: Vec<Entity<TextField>>,
    states: Vec<Entity<TextField>>,
    /// What was last submitted, never a secret.
    submitted: Option<SharedString>,
}

impl State {
    pub(crate) fn new(cx: &mut Context<Router>) -> Self {
        Self {
            search: search(cx),
            plain: plain(cx),
            states: states(cx),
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
    let name =
        cx.new(|cx| TextField::new("field-name", "Full name", cx).placeholder("Ada Lovelace"));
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
    let note = cx.new(|cx| TextField::new("field-note", "Note", cx).kind(Kind::Multiline));
    let password = cx.new(|cx| {
        TextField::new("field-password", "Password", cx)
            .variant(Variant::Outlined)
            .kind(Kind::Secret)
    });
    let query = cx.new(|cx| {
        let field = cx.weak_entity();
        TextField::new("field-clear", "With icons", cx)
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

fn user_error(name: &str) -> Option<SharedString> {
    (name.chars().count() < USER_NAME_MIN).then(|| "The user name is too short".into())
}

/// The page.
pub(crate) fn render(state: &State, theme: MaterialTheme) -> Div {
    let submitted = state
        .submitted
        .as_ref()
        .map(|name| div().child(SharedString::from(format!("Submitted: {name}"))));
    column()
        .child(section_label("Search bar", theme))
        .child(state.search.clone())
        .child(section_label("Kinds and looks", theme))
        .children(state.plain.clone())
        .children(submitted)
        .child(section_label("States", theme))
        .children(state.states.clone())
}
