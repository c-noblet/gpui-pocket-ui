//! Keyboard focus: tab moves it, and overlays are dismissed by Back and escape.

use gpui::{App, KeyBinding, Window, actions};

actions!(
    pocket_ui,
    [
        /// Move the focus to the next control.
        FocusNext,
        /// Move the focus to the previous control.
        FocusPrev,
        /// Close the overlay that holds the focus.
        Dismiss
    ]
);

/// The key context of an overlay, where Back and escape mean [`Dismiss`].
pub(crate) const OVERLAY_CONTEXT: &str = "Overlay";
/// The same for a menu, where the up and down arrows also move the focus.
pub(crate) const MENU_CONTEXT: &str = "Overlay Menu";

pub(crate) fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrev, None),
        // Android's Back is the key `back`.
        KeyBinding::new("back", Dismiss, Some(OVERLAY_CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(OVERLAY_CONTEXT)),
        KeyBinding::new("down", FocusNext, Some("Menu")),
        KeyBinding::new("up", FocusPrev, Some("Menu")),
    ]);
    cx.on_action(|_: &FocusNext, cx| in_active_window(cx, Window::focus_next));
    cx.on_action(|_: &FocusPrev, cx| in_active_window(cx, Window::focus_prev));
}

fn in_active_window(cx: &mut App, step: fn(&mut Window, &mut App)) {
    // gpui-pocket names no active window on Android, where there is only one.
    let only = || match cx.windows().as_slice() {
        [window] => Some(*window),
        _ => None,
    };
    let Some(handle) = cx.active_window().or_else(only) else {
        return;
    };
    cx.defer(move |cx| {
        // A window closed meanwhile has no focus to move.
        handle.update(cx, |_, window, cx| step(window, cx)).ok();
    });
}

#[cfg(test)]
mod tests {
    use crate::material::Button;
    use crate::theme::Theme;
    use gpui::{Context, IntoElement, Keystroke, Render, TestAppContext, Window, div, prelude::*};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .child(Button::new("first", "First"))
                .child(Button::new("second", "Second"))
        }
    }

    #[gpui::test]
    fn tab_moves_the_focus_when_the_platform_names_no_active_window(cx: &mut TestAppContext) {
        cx.update(|cx| crate::init(Theme::default(), cx));
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.run_until_parked();
        assert!(cx.update(|_, cx| cx.active_window()).is_none());

        cx.update(|window, app| {
            window.dispatch_keystroke(Keystroke::parse("tab").unwrap(), app);
        });
        cx.run_until_parked();

        assert!(cx.update(|window, cx| window.focused(cx)).is_some());
    }
}
