//! Buttons, icon buttons and FABs.

use gpui::{Context, Div, div, prelude::*};
use gpui_pocket_ui::icon::{self, Icon};
use gpui_pocket_ui::material::{Button, Fab, FabColor, FabSize, Snackbar, SplitButton, Variant};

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
pub fn render(router: &Router, cx: &mut Context<Router>) -> Div {
    let favourite = router.favourite;
    column()
        .items_start()
        .child(section_label("Buttons"))
        .children(VARIANTS.map(|(name, variant)| Button::new(name, name).variant(variant)))
        .child(Button::new("with-icon", "With icon").leading_icon(icon::CHECK))
        .child(Button::new(
            "long",
            "Enregistrer les modifications et fermer la fenêtre",
        ))
        .child(section_label("Disabled"))
        .child(row().children(VARIANTS.map(|(name, variant)| {
            Button::new(("disabled", variant as usize), format!("{name} off"))
                .variant(variant)
                .disabled(true)
        })))
        .child(section_label("Icon buttons"))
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
        .child(section_label("Content colour"))
        .child(
            row()
                .child(
                    Button::new("content-text", "Skip for now")
                        .variant(Variant::Text)
                        .content(|colors| colors.on_surface_variant),
                )
                .child(
                    Button::icon("content-icon", Icon::new(icon::CLOSE, "Close the tip"))
                        .content(|colors| colors.tertiary),
                ),
        )
        .child(section_label("Destructive"))
        .child(destructive(favourite))
        .child(section_label(
            "Full width, filled outline, height, long press",
        ))
        .child(options(cx))
        .child(section_label("Floating action buttons"))
        .child(fabs())
}

fn destructive(on: bool) -> Div {
    row()
        .children(VARIANTS.map(|(name, variant)| {
            Button::new(("destructive", variant as usize), format!("Delete, {name}"))
                .variant(variant)
                .destructive()
        }))
        .children(VARIANTS.map(|(name, variant)| {
            let label = format!("Delete icon, {name}");
            Button::icon(
                ("destructive-icon", variant as usize),
                Icon::new(icon::CLOSE, label),
            )
            .variant(variant)
            .destructive()
            .selected(on)
        }))
        .child(SplitButton::new("destructive-split", "Delete", "More ways to delete").destructive())
}

/// Say in a snackbar what ran.
fn say(router: &mut Router, message: &'static str, cx: &mut Context<Router>) {
    router
        .snackbars
        .update(cx, |host, cx| host.show(Snackbar::new(message), cx));
}

fn options(cx: &mut Context<Router>) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap_2()
        .child(Button::new("wide", "Full width").full_width())
        .child(
            Button::new("wide-filled", "Filled outline, 56 high")
                .variant(Variant::Outlined)
                .fill(|colors| colors.surface_container_high)
                .full_width()
                .height(56.0),
        )
        .child(
            row()
                .child(Button::new("low", "32 high").height(32.0))
                .child(
                    Button::icon("big", Icon::new(icon::CHECK, "Big check"))
                        .variant(Variant::Filled)
                        .height(56.0),
                )
                .child(
                    Button::new("hold", "Hold me")
                        .variant(Variant::Tonal)
                        .on_click(cx.listener(|this, _, _, cx| say(this, "Clicked", cx)))
                        .on_long_press(
                            "report a hold",
                            cx.listener(|this, _, _, cx| say(this, "Held", cx)),
                        ),
                ),
        )
}

fn fabs() -> Div {
    let sizes = [
        ("Small", FabSize::Small),
        ("Regular", FabSize::Regular),
        ("Large", FabSize::Large),
    ];
    let colors = [
        ("Primary", FabColor::Primary),
        ("Secondary", FabColor::Secondary),
        ("Tertiary", FabColor::Tertiary),
        ("Surface", FabColor::Surface),
    ];
    row()
        .children(sizes.map(|(name, size)| {
            let label = format!("{name} action");
            Fab::new(name, Icon::new(icon::CHECK, label)).size(size)
        }))
        .children(colors.map(|(name, color)| {
            Fab::extended(name, format!("{name} extended"))
                .leading_icon(icon::CHECK)
                .color(color)
        }))
        .child(Fab::extended("lowered", "Lowered").lowered(true))
}
