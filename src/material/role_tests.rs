//! `Theme::roles`, on the outlines of fields and on the icons.

use gpui::{Context, Entity, Hsla, Render, TestAppContext, Window, div, prelude::*, px};

use crate::material::text_field::Variant;
use crate::material::{CodeInput, Select, TextField};
use crate::test_support::{bordered, open};
use crate::theme::{Appearance, Colors, Roles, Theme};

struct Page {
    fields: [Entity<TextField>; 2],
    code: Entity<CodeInput>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(320.0))
            .flex()
            .flex_col()
            .children(self.fields.clone())
            .child(self.code.clone())
            .child(Select::new("size", "Size"))
    }
}

/// Roles no Component draws a line with.
fn outline(colors: &Colors) -> Hsla {
    colors.tertiary
}

fn line(colors: &Colors) -> Hsla {
    colors.error_container
}

fn lines(cx: &mut TestAppContext, roles: Roles, appearance: Appearance, color: Hsla) -> usize {
    let (_, cx) = open(cx, |window, cx| {
        let mut theme = Theme::get(cx);
        theme.roles = roles;
        theme.appearance = appearance;
        cx.set_global(theme);
        Page {
            fields: [Variant::Outlined, Variant::Filled].map(|variant| {
                cx.new(|field| TextField::new("field", "Name", field).variant(variant))
            }),
            code: cx.new(|code| CodeInput::new("code", "Code", 4, window, code)),
        }
    });
    let mut at: Vec<_> = bordered(cx, color);
    // gpui may paint one border as several quads with its bounds.
    at.dedup();
    at.len()
}

#[gpui::test]
fn outlines_and_lines_take_the_roles_of_the_theme(cx: &mut TestAppContext) {
    let named = Roles {
        field_outline: outline,
        field_line: line,
        ..Roles::default()
    };
    for (appearance, colors) in [
        (Appearance::Light, Colors::light()),
        (Appearance::Dark, Colors::dark()),
    ] {
        // The outlined field, the four boxes of the code and the select.
        assert_eq!(lines(cx, named, appearance, outline(&colors)), 6);
        assert_eq!(lines(cx, named, appearance, line(&colors)), 1);
        let material = Roles::default();
        assert_eq!(lines(cx, material, appearance, colors.outline), 6);
        assert_eq!(
            lines(cx, material, appearance, colors.on_surface_variant),
            1
        );
    }
}
