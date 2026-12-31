use super::*;
use crate::material::conformance::{check, node};
use crate::material::overlay_conformance::{self as overlay, Rules};
use crate::test_support::{press, tap, tree};
use gpui::TestAppContext;

#[gpui::test]
fn an_item_is_a_pressable(cx: &mut TestAppContext) {
    check(
        cx,
        "MenuItem",
        |id| id,
        |id, label, disabled, clicks| {
            MenuItem::new(id, label)
                .disabled(disabled)
                .on_click(move |_, _, _| clicks.add())
                .into_any_element()
        },
    );
}

#[gpui::test]
fn it_is_an_overlay(cx: &mut TestAppContext) {
    overlay::check(
        cx,
        Rules::anchored("Menu"),
        |state, anchor, clicks, dismiss| {
            let first = clicks.clone();
            Menu::new(state, anchor, "Edit", move |e, w, app| dismiss(e, w, app))
                .item(MenuItem::new("copy", "Copy").on_click(move |_, _, _| first.add()))
                .divider()
                .item(MenuItem::new(
                    "cut",
                    "Cut a very long selection of the whole page",
                ))
                .item(MenuItem::new("paste", "Paste").disabled(true))
                .into()
        },
    );
}

#[gpui::test]
fn arrows_move_between_items_and_state_is_spoken(cx: &mut TestAppContext) {
    let (clicks, cx) = overlay::show(cx, |state, anchor, clicks, dismiss| {
        let (first, second) = (clicks.clone(), clicks.clone());
        Menu::new(state, anchor, "Edit", move |e, w, app| dismiss(e, w, app))
            .item(
                MenuItem::new("copy", "Copy")
                    .trailing("Ctrl C")
                    .on_click(move |_, _, _| first.add()),
            )
            .item(
                MenuItem::new("wrap", "Wrap")
                    .checked(true)
                    .on_click(move |_, _, _| {
                        second.add();
                        second.add();
                    }),
            )
            .into()
    });

    press(cx, "down");
    press(cx, "enter");
    assert_eq!(clicks.get(), 1);
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(clicks.get(), 3);
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(clicks.get(), 4);
    tap(cx, "copy");
    assert_eq!(clicks.get(), 5);

    let nodes = tree(cx);
    node(&nodes, "Copy, Ctrl C");
    let wrap = node(&nodes, "Wrap");
    assert_eq!(wrap["role"], "MenuItemCheckBox");
    assert_eq!(wrap["toggled"], "True", "{wrap}");
}

#[gpui::test]
fn a_submenu_opens_under_its_item_and_says_so(cx: &mut TestAppContext) {
    let open = std::rc::Rc::new(std::cell::Cell::new(false));
    let kept = open.clone();
    let (clicks, cx) = overlay::show(cx, move |state, anchor, clicks, dismiss| {
        let kept = kept.clone();
        Menu::new(state, anchor, "Edit", move |e, w, app| dismiss(e, w, app))
            .header("Text")
            .submenu(
                Submenu::new("share", "Share", "expanded", "collapsed")
                    .expanded(kept.get())
                    .on_toggle(move |_, window, _| {
                        kept.set(!kept.get());
                        window.refresh();
                    })
                    .item(MenuItem::new("mail", "By mail").on_click(move |_, _, _| clicks.add())),
            )
            .into()
    });

    node(&tree(cx), "Share, collapsed");
    assert!(cx.debug_bounds("mail").is_none());

    tap(cx, "share");
    cx.run_until_parked();
    assert!(open.get());
    node(&tree(cx), "Share, expanded");
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn a_choice_is_spoken_as_one_of_several(cx: &mut TestAppContext) {
    let (_, cx) = overlay::show(cx, |state, anchor, _, dismiss| {
        Menu::new(state, anchor, "Size", move |e, w, app| dismiss(e, w, app))
            .item(MenuItem::new("small", "Small").choice(true))
            .into()
    });

    let small = node(&tree(cx), "Small");
    assert_eq!(small["role"], "MenuItemRadio");
    assert_eq!(small["toggled"], "True", "{small}");
}

#[test]
fn the_icons_of_an_item_take_the_icon_role_and_the_trailing_text_does_not() {
    let c = Colors::light();
    let role: fn(&Colors) -> gpui::Hsla = |colors| colors.tertiary;
    let resting = look(&c, role, false, false);
    assert_eq!(resting.icons, c.tertiary);
    assert_eq!(resting.trailing, c.on_surface_variant);
    assert_ne!(look(&c, role, true, false).icons, c.tertiary);
}

#[test]
fn a_destructive_item_is_in_the_error_colour_and_grey_when_disabled() {
    for c in [Colors::light(), Colors::dark()] {
        let icon = |colors: &Colors| colors.on_surface_variant;
        let item = || MenuItem::new("delete", "Delete").destructive();
        let red = item().look(&c, icon);
        assert_eq!([red.label, red.icons, red.trailing], [c.error; 3]);
        let off = item().disabled(true).look(&c, icon);
        let grey = c.on_surface.opacity(DISABLED);
        assert_eq!([off.label, off.icons, off.trailing], [grey; 3]);
    }
}
