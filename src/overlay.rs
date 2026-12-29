//! What dialogs, sheets, drawers and menus share.
//!
//! The app keeps an [`OverlayState`] per overlay and puts an [`OverlayHost`] at
//! the root of its window, around the page:
//!
//! ```rust,ignore
//! OverlayHost::new(page).overlay(
//!     Dialog::new(&self.dialog, "Discard draft?", cx.listener_for(..)),
//! )
//! ```
//!
//! While an overlay is open the page takes no touch and is hidden from screen
//! readers, the focus stays inside, and Back, escape and a tap on the scrim ask
//! the app to close it.

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, DismissEvent, Edges, FocusHandle, Pixels, SharedString, Stateful, Window,
    WindowInsets, div, prelude::*, px,
};

use crate::a11y::{Flag, flag};
use crate::focus::{Dismiss, FocusNext, FocusPrev, OVERLAY_CONTEXT};
use crate::theme::Theme;

/// Opacity of the scrim behind an overlay.
const SCRIM: f32 = 0.32;
/// Room around a centred overlay.
const MARGIN: f32 = 24.0;
/// Widest centred or bottom overlay.
const MAX_WIDTH: f32 = 560.0;
/// Widest overlay at the start edge.
const SIDE_WIDTH: f32 = 360.0;

/// What an overlay asks of the app when the user wants it gone. `cx.listener(..)`
/// makes one.
pub type OnDismiss = Rc<dyn Fn(&DismissEvent, &mut Window, &mut App)>;

/// Whether one overlay is open, and where the focus returns to.
pub struct OverlayState {
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    open: bool,
}

impl OverlayState {
    /// A closed overlay.
    pub fn new(cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle(),
            previous: None,
            open: false,
        }
    }

    /// Holds the focus while the overlay is open: what is inside it is tabbed to.
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// Whether the overlay is shown.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Show it and move the focus in. Call `cx.notify()` after.
    pub fn open(&mut self, window: &mut Window, cx: &mut App) {
        if self.open {
            return;
        }
        self.previous = window.focused(cx);
        self.open = true;
        window.focus(&self.focus, cx);
    }

    /// Hide it and give the focus back. Call `cx.notify()` after.
    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        if !self.open {
            return;
        }
        self.open = false;
        match self.previous.take() {
            Some(previous) => window.focus(&previous, cx),
            None => window.blur(cx),
        }
    }
}

/// Where an overlay sits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Placement {
    /// In the middle: a dialog.
    #[default]
    Center,
    /// Against the bottom edge: a sheet.
    Bottom,
    /// Against the left edge, over the full height: a drawer.
    Start,
}

/// One overlay: what is drawn, and how it is closed.
pub struct Overlay {
    focus: FocusHandle,
    open: bool,
    label: SharedString,
    role: Role,
    placement: Placement,
    scrim_dismisses: bool,
    on_dismiss: OnDismiss,
    content: AnyElement,
}

impl Overlay {
    /// `label` names it for screen readers. `on_dismiss` runs for Back, escape and
    /// the scrim; it closes the state, or does nothing to keep the overlay.
    pub fn new(
        state: &OverlayState,
        label: impl Into<SharedString>,
        content: impl IntoElement,
        on_dismiss: OnDismiss,
    ) -> Self {
        Self {
            focus: state.focus.clone(),
            open: state.open,
            label: label.into(),
            role: Role::Dialog,
            placement: Placement::Center,
            scrim_dismisses: true,
            on_dismiss,
            content: content.into_any_element(),
        }
    }

    /// The role of its node; a dialog by default.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// Where it sits; centred by default.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Whether a tap on the scrim dismisses it; it does by default.
    pub fn scrim_dismisses(mut self, dismisses: bool) -> Self {
        self.scrim_dismisses = dismisses;
        self
    }
}

/// The root of a window: the page, and the overlays above it.
#[derive(IntoElement)]
pub struct OverlayHost {
    page: AnyElement,
    overlays: Vec<Overlay>,
    #[cfg(test)]
    insets: Option<WindowInsets>,
}

impl OverlayHost {
    /// `page` is what the window shows without an overlay.
    pub fn new(page: impl IntoElement) -> Self {
        Self {
            page: page.into_any_element(),
            overlays: Vec::new(),
            #[cfg(test)]
            insets: None,
        }
    }

    /// Add an overlay; a closed one is not drawn. A later one is above.
    pub fn overlay(mut self, overlay: impl Into<Overlay>) -> Self {
        let overlay = overlay.into();
        if overlay.open {
            self.overlays.push(overlay);
        }
        self
    }

    /// The test window of gpui cannot be given insets from outside gpui.
    #[cfg(test)]
    pub(crate) fn insets(mut self, insets: WindowInsets) -> Self {
        self.insets = Some(insets);
        self
    }
}

impl RenderOnce for OverlayHost {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // gpui does not redraw on its own when the system turns light or dark.
        window.use_keyed_state("pocket-appearance", cx, |window, _| {
            window.observe_window_appearance(|window, _| window.refresh())
        });
        let insets = window.insets();
        #[cfg(test)]
        let insets = self.insets.unwrap_or(insets);
        let scrim = Theme::colors(window, cx).scrim.opacity(SCRIM);
        let count = self.overlays.len();

        let layers = self.overlays.into_iter().enumerate().map(|(i, overlay)| {
            let layer = layer(i, overlay, &insets, scrim);
            // Only the topmost one is reachable by a screen reader.
            if i < count.saturating_sub(1) {
                flag(layer, Flag::Hidden)
            } else {
                layer
            }
        });

        let page = div()
            .id("pocket-page")
            .role(Role::Group)
            .size_full()
            .flex()
            .flex_col()
            .child(self.page);
        let page = if count > 0 {
            flag(page, Flag::Hidden)
        } else {
            page
        };

        div().relative().size_full().child(page).children(layers)
    }
}

/// What content keeps clear of: the safe area and the keyboard.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn padding(insets: &WindowInsets, placement: Placement) -> Edges<Pixels> {
    let clear = insets.effective();
    let margin = match placement {
        Placement::Center => px(MARGIN),
        Placement::Bottom | Placement::Start => px(0.0),
    };
    Edges {
        top: clear.top + margin,
        right: clear.right + margin,
        bottom: clear.bottom + margin,
        left: clear.left + margin,
    }
}

fn layer(
    index: usize,
    overlay: Overlay,
    insets: &WindowInsets,
    scrim: gpui::Hsla,
) -> Stateful<gpui::Div> {
    let clear = padding(insets, overlay.placement);
    let on_scrim = overlay.scrim_dismisses.then(|| overlay.on_dismiss.clone());

    let backdrop = div()
        .id("scrim")
        .debug_selector(|| "overlay-scrim".into())
        .absolute()
        .inset_0()
        .occlude()
        .bg(scrim)
        .when_some(on_scrim, |element, on_dismiss| {
            element.on_click(move |_, window, cx| on_dismiss(&DismissEvent, window, cx))
        });

    let layer = div()
        .id(("pocket-overlay", index))
        .role(Role::Group)
        .absolute()
        .inset_0()
        .flex()
        .pt(clear.top)
        .pr(clear.right)
        .pb(clear.bottom)
        .pl(clear.left)
        .child(backdrop);
    let layer = match overlay.placement {
        Placement::Center => layer.items_center().justify_center(),
        Placement::Bottom => layer.items_end().justify_center(),
        Placement::Start => layer.items_stretch().justify_start(),
    };
    layer.child(panel(overlay))
}

fn panel(overlay: Overlay) -> Stateful<gpui::Div> {
    let on_dismiss = overlay.on_dismiss;
    let next = overlay.focus.clone();
    let previous = overlay.focus.clone();

    let panel = div()
        .id("panel")
        .debug_selector(|| "overlay-panel".into())
        .role(overlay.role)
        .aria_label(overlay.label)
        .track_focus(&overlay.focus)
        .key_context(OVERLAY_CONTEXT)
        .on_action(move |_: &Dismiss, window, cx| on_dismiss(&DismissEvent, window, cx))
        .on_action(move |_: &FocusNext, window, cx| {
            step_inside(&next, Window::focus_next, window, cx);
        })
        .on_action(move |_: &FocusPrev, window, cx| {
            step_inside(&previous, Window::focus_prev, window, cx);
        })
        .occlude()
        .flex()
        .flex_col()
        .max_h_full()
        .overflow_y_scroll()
        .child(overlay.content);
    match overlay.placement {
        Placement::Center | Placement::Bottom => panel.w_full().max_w(px(MAX_WIDTH)),
        Placement::Start => panel.w_full().max_w(px(SIDE_WIDTH)),
    }
}

/// Move the focus until it is inside `overlay` again.
fn step_inside(
    overlay: &FocusHandle,
    step: fn(&mut Window, &mut App),
    window: &mut Window,
    cx: &mut App,
) {
    let mut first = None;
    loop {
        step(window, cx);
        if overlay.contains_focused(window, cx) {
            return;
        }
        let now = window.focused(cx);
        if now.is_none() || now == first {
            break;
        }
        first = first.or(now);
    }
    // Nothing inside can be tabbed to.
    window.focus(overlay, cx);
}
