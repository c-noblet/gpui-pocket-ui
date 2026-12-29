//! Buttons, icon buttons and FABs.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::icon::{self, Icon};
use gpui_pocket_ui::material::{Button, ExtendedFab, FloatingActionButton, MaterialTheme, Variant};

use super::Router;
use crate::common::{column, section_label};

const VARIANTS: [(&str, Variant); 5] = [
    ("Filled", Variant::Filled),
    ("Tonal", Variant::Tonal),
    ("Elevated", Variant::Elevated),
    ("Outlined", Variant::Outlined),
    ("Text", Variant::Text),
];

const ICONS: [(&str, &str); 8] = [
    ("Check", icon::CHECK),
    ("Close", icon::CLOSE),
    ("Back arrow", icon::ARROW_BACK),
    ("Drop down", icon::ARROW_DROP_DOWN),
    ("Chevron", icon::CHEVRON),
    ("Menu", icon::MENU),
    ("More", icon::MORE),
    ("Search", icon::SEARCH),
];

fn row() -> Div {
    div().flex().flex_row().flex_wrap().items_center().gap_2()
}

/// The page.
pub fn render(router: &Router, theme: MaterialTheme, cx: &mut Context<Router>) -> Div {
    let favourite = router.favourite;
    column()
        .items_start()
        .child(section_label("Buttons", theme))
        .children(VARIANTS.map(|(name, variant)| Button::new(name, name).variant(variant)))
        .child(Button::new("with-icon", "With icon").leading_icon(icon::CHECK))
        .child(Button::new(
            "long",
            "Enregistrer les modifications et fermer la fenêtre",
        ))
        .child(section_label("Disabled", theme))
        .child(row().children(VARIANTS.map(|(name, variant)| {
            Button::new(("disabled", variant as usize), format!("{name} off"))
                .variant(variant)
                .disabled(true)
        })))
        .child(section_label("Icon buttons", theme))
        .child(row().children(ICONS.map(|(name, path)| Button::icon(name, Icon::new(path, name)))))
        .child(row().children(VARIANTS.map(|(name, variant)| {
            let label = format!("Favourite, {name}");
            Button::icon(("toggle", variant as usize), Icon::new(icon::CHECK, label))
                .variant(variant)
                .selected(favourite)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.favourite = !this.favourite;
                    cx.notify();
                }))
        })))
        .child(section_label("Floating action buttons", theme))
        .child(fabs(theme))
}

fn fabs(theme: MaterialTheme) -> Div {
    row()
        .child(
            FloatingActionButton::new("+", theme)
                .small()
                .id("fab-small"),
        )
        .child(FloatingActionButton::new("+", theme).id("fab-regular"))
        .child(
            FloatingActionButton::new("+", theme)
                .large()
                .id("fab-large"),
        )
        .child(ExtendedFab::new("+", "Compose", theme))
}
