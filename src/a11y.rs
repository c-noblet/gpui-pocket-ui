//! Accessibility flags gpui 0.3.0 has no builder for.
//!
//! Its tree dump shows neither, so host tests read them off the node.

use gpui::{Div, Stateful, prelude::*};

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
