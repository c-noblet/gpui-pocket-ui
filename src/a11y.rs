//! Accessibility flags gpui 0.3.0 has no builder for, and the actions that only a screen
//! reader needs named: on an element's own node where the platform's adapter takes them,
//! else on a node of their own.
//!
//! The tree dump shows neither flag, so host tests read them off the node.

use std::panic::Location;
use std::sync::Arc;

use gpui::accesskit::{Action, Role};
use gpui::{App, ClickEvent, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px};
use gpui_pocket::a11y_actions::{A11yActions, A11yActionsExt};

use crate::pressable::OnClick;

/// Height of the node of a [`spoken_action`].
pub(crate) const SPOKEN: f32 = 4.0;

/// Whether the platform's adapter passes a long press and custom actions of a node to its
/// screen reader: `accesskit_android` of gpui-pocket does, `accesskit_ios` 0.1.2 does not.
pub(crate) fn actions_on_node() -> bool {
    #[cfg(test)]
    if let Some(on_node) = probe::platform() {
        return on_node;
    }
    cfg!(target_os = "android")
}

/// An action and its name.
pub(crate) type Named = (SharedString, OnClick);

/// Declares a long press and custom actions on the node of `element`, which needs a role.
/// Only where [`actions_on_node`]. It takes the element's one synthetic children closure,
/// so not for an element that is [`flag`]ged. `node` is what the element is called.
pub(crate) fn declare(
    element: Stateful<Div>,
    node: &SharedString,
    long_press: Option<Named>,
    actions: Vec<Named>,
) -> Stateful<Div> {
    #[cfg(test)]
    probe::declare(node, long_press.as_ref(), &actions);
    #[cfg(not(test))]
    let _ = node;
    let run = |run: OnClick| {
        move |window: &mut Window, cx: &mut App| run(&ClickEvent::default(), window, cx)
    };
    let mut declared = A11yActions::new();
    if let Some((label, on_long_press)) = long_press {
        declared = declared.long_press(label, run(on_long_press));
    }
    for (label, action) in actions {
        declared = declared.action(label, run(action));
    }
    element.a11y_actions(declared)
}

/// A button that only a screen reader finds, for an action that is otherwise a gesture and
/// that the platform's adapter cannot put on a node.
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

/// A text of the app's on a node of its own: gpui gives none to a text in a plain `div`,
/// so a screen reader would not find it. Not for a text that its parent's name already says.
pub(crate) fn text(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text: SharedString = text.into();
    div()
        .id(id)
        .role(Role::Label)
        .aria_label(text.clone())
        .child(text)
}

/// Whether `name` has `text` in it as whole words: "12" does not say "1".
pub(crate) fn says(name: &str, text: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    name.match_indices(text).any(|(at, found)| {
        let (before, rest) = name.split_at(at);
        let after = rest.strip_prefix(found).unwrap_or_default();
        edge(before.chars().next_back()) && edge(after.chars().next())
    })
}

/// [`text`] for a function that is given no id: named after where it was called from, the
/// `field` it fills and the text. In a loop, `field` must tell the rows apart: two equal
/// ids stop a debug build while a screen reader is on. Two rows alike in every text need a
/// parent with an id of its own around each.
pub(crate) fn called_text(
    caller: &'static Location<'static>,
    field: &str,
    content: &str,
) -> Stateful<Div> {
    let at = Arc::new(ElementId::CodeLocation(*caller));
    let id = ElementId::NamedChild(at, format!("{field}:{content}").into());
    text(id, content.to_owned())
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
    use gpui::SharedString;
    use gpui::accesskit::{Node, Role};
    use std::cell::{Cell, RefCell};

    use super::Named;

    /// What [`super::declare`] was last given for one node.
    #[derive(Clone)]
    pub(crate) struct Declared {
        pub(crate) long_press: Option<Named>,
        pub(crate) actions: Vec<Named>,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub(crate) struct Flagged {
        pub(crate) role: Role,
        pub(crate) label: Option<String>,
        pub(crate) disabled: bool,
        pub(crate) hidden: bool,
    }

    thread_local! {
        static SEEN: RefCell<Vec<Flagged>> = const { RefCell::new(Vec::new()) };
        static DECLARED: RefCell<Vec<(SharedString, Declared)>> = const { RefCell::new(Vec::new()) };
        static PLATFORM: Cell<Option<bool>> = const { Cell::new(None) };
    }

    /// Puts the platform back when dropped, for tests that share a thread.
    pub(crate) struct Android;

    impl Drop for Android {
        fn drop(&mut self) {
            PLATFORM.set(None);
        }
    }

    /// The Components behave as on Android while the returned value lives.
    pub(crate) fn android() -> Android {
        PLATFORM.set(Some(true));
        DECLARED.take();
        Android
    }

    pub(super) fn platform() -> Option<bool> {
        PLATFORM.get()
    }

    pub(super) fn declare(node: &SharedString, long_press: Option<&Named>, actions: &[Named]) {
        let declared = Declared {
            long_press: long_press.cloned(),
            actions: actions.to_vec(),
        };
        DECLARED.with_borrow_mut(|all| {
            all.retain(|(name, _)| name != node);
            all.push((node.clone(), declared));
        });
    }

    /// What the node called `node` was last given.
    pub(crate) fn declared(node: &str) -> Option<Declared> {
        DECLARED.with_borrow(|all| {
            let found = all.iter().find(|(name, _)| name == node);
            found.map(|(_, declared)| declared.clone())
        })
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
