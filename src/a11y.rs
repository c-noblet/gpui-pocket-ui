//! Accessibility flags gpui 0.3.0 has no builder for, and the node of an action that
//! only a screen reader needs named.
//!
//! The tree dump shows neither flag, so host tests read them off the node.

use gpui::accesskit::{Action, Role};
use gpui::{App, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px};

/// Height of the node of a [`spoken_action`].
pub(crate) const SPOKEN: f32 = 4.0;

/// A button that only a screen reader finds, for an action that is otherwise a gesture:
/// Android's adapter passes no long press and no custom action to it.
///
/// It has no click handler, focus or hitbox, so touches go through it. It lies along the
/// bottom of its parent, which keeps the controls under an exploring finger.
pub(crate) fn spoken_action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(SPOKEN))
        .on_a11y_action(Action::Click, move |_, window, cx| run(window, cx))
}

/// A flag set on an element's own accessibility node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flag {
    Disabled,
    /// Hides the element and everything under it from screen readers.
    Hidden,
}

/// Set `flag` on the node of `element`, which needs a role.
pub(crate) fn flag(element: Stateful<Div>, flag: Flag) -> Stateful<Div> {
    element.a11y_synthetic_children(move |tree| {
        let node = tree.parent_node();
        match flag {
            Flag::Disabled => node.set_disabled(),
            Flag::Hidden => node.set_hidden(),
        }
        #[cfg(test)]
        probe::record(node);
    })
}

#[cfg(test)]
pub(crate) mod probe {
    use gpui::accesskit::{Node, Role};
    use std::cell::RefCell;

    #[derive(Debug, PartialEq, Eq)]
    pub(crate) struct Flagged {
        pub(crate) role: Role,
        pub(crate) label: Option<String>,
        pub(crate) disabled: bool,
        pub(crate) hidden: bool,
    }

    thread_local! {
        static SEEN: RefCell<Vec<Flagged>> = const { RefCell::new(Vec::new()) };
    }

    pub(crate) fn record(node: &Node) {
        SEEN.with_borrow_mut(|seen| {
            seen.push(Flagged {
                role: node.role(),
                label: node.label().map(str::to_owned),
                disabled: node.is_disabled(),
                hidden: node.is_hidden(),
            });
        });
    }

    /// The nodes flagged since the last call.
    pub(crate) fn take() -> Vec<Flagged> {
        SEEN.take()
    }
}
