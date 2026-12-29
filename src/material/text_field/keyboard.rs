//! What the field asks of the soft keyboard. Host tests read it back.

use gpui::{TextInputAction, Window, px};
use gpui_pocket::KeyboardType;

/// Tell the keyboard what the field about to take the focus wants. `secure` keeps it from
/// learning or suggesting anything.
pub(super) fn configure(kind: KeyboardType, secure: bool, action: TextInputAction) {
    #[cfg(test)]
    probe::configured(kind, secure, action);
    gpui_pocket::set_keyboard_input(kind, secure, action);
}

/// Whether a soft keyboard covers part of the window. Never on iOS, where gpui-pocket
/// gives gpui no insets.
pub(super) fn visible(window: &Window) -> bool {
    #[cfg(test)]
    if probe::up() {
        return true;
    }
    window.insets().ime.bottom > px(0.0)
}

/// Close the keyboard. The focus stays, so that Back still reaches an overlay around the field.
pub(super) fn hide(window: &Window) {
    #[cfg(test)]
    probe::set_up(false);
    window.dismiss_virtual_keyboard();
}

/// The test window of gpui has no keyboard: tests say whether one is up, and see what was asked.
#[cfg(test)]
pub(super) mod probe {
    use std::cell::Cell;

    use super::{KeyboardType, TextInputAction};

    type Traits = (KeyboardType, bool, TextInputAction);

    thread_local! {
        static UP: Cell<bool> = const { Cell::new(false) };
        static ASKED: Cell<Option<Traits>> = const { Cell::new(None) };
    }

    pub(in super::super) fn set_up(up: bool) {
        UP.set(up);
    }

    pub(in super::super) fn up() -> bool {
        UP.get()
    }

    pub(super) fn configured(kind: KeyboardType, secure: bool, action: TextInputAction) {
        ASKED.set(Some((kind, secure, action)));
    }

    pub(in super::super) fn asked() -> Option<Traits> {
        ASKED.get()
    }
}
