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
//!
//! The host also applies Android's font size setting to everything in it, by multiplying
//! the rem the window has, the app's own included, by `gpui_pocket::font_scale()`. See
//! [`OverlayHost::ignore_system_font_scale`].

use std::cell::Cell;
use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, Bounds, DismissEvent, Div, Edges, FocusHandle, Hsla, Pixels, SharedString,
    Size, Stateful, Window, WindowInsets, canvas, div, prelude::*, px,
};

use crate::a11y::{Flag, flag};
use crate::focus::{Dismiss, FocusNext, FocusPrev, MENU_CONTEXT, OVERLAY_CONTEXT};
use crate::font_scale::FontScaled;
use crate::theme::{Colors, Theme};

/// Opacity of the scrim behind an overlay.
const SCRIM: f32 = 0.32;
/// Room around a centred overlay.
const MARGIN: f32 = 24.0;
/// Under this height of free room, in dp, an overlay that asks for the room is in a low
/// window: the keyboard is up on a phone held sideways.
const LOW_ROOM: f32 = 240.0;
/// Room around a centred overlay in a low window.
const LOW_MARGIN: f32 = 8.0;
/// Widest centred or bottom overlay.
const MAX_WIDTH: f32 = 560.0;
/// Widest overlay at the start edge.
const SIDE_WIDTH: f32 = 360.0;
/// Room left beside an overlay at the start edge, so that the scrim can be tapped:
/// `EndDrawerPadding` of androidx.compose.material's `Drawer.kt`.
const SIDE_REST: f32 = 56.0;
/// Room between an anchored overlay and the edges: `MenuHorizontalMargin` of
/// androidx.compose.material3's `Menu.kt`.
const ANCHOR_MARGIN: f32 = 8.0;

/// What an overlay asks of the app when the user wants it gone. `cx.listener(..)`
/// makes one.
pub type OnDismiss = Rc<dyn Fn(&DismissEvent, &mut Window, &mut App)>;

/// What the safe area and the keyboard leave of the window, written by the [`OverlayHost`]
/// for the content of an overlay to lay itself out in.
#[derive(Clone, Default)]
pub(crate) struct Room(Rc<Cell<Size<Pixels>>>);

impl Room {
    pub(crate) fn width(&self) -> Pixels {
        self.0.get().width
    }

    pub(crate) fn is_low(&self) -> bool {
        self.0.get().height < px(LOW_ROOM)
    }

    #[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
    fn measure(&self, viewport: Size<Pixels>, insets: &WindowInsets) {
        let clear = insets.effective();
        self.0.set(Size {
            width: viewport.width - clear.left - clear.right,
            height: viewport.height - clear.top - clear.bottom,
        });
    }
}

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
    /// Under or over a target given in window coordinates, the side with more room:
    /// a menu. The page is not dimmed. See [`AnchorState`].
    Anchored(Bounds<Pixels>),
    /// The whole window: a full screen dialog, a search view.
    Full,
}

/// Where the element an anchored overlay belongs to was last drawn. The app keeps one
/// per menu, wraps the element with [`AnchorState::wrap`] and places the overlay with
/// [`AnchorState::placement`].
#[derive(Clone, Default)]
pub struct AnchorState(Rc<Cell<Bounds<Pixels>>>);

impl AnchorState {
    /// An anchor that was not drawn yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// `target`, followed wherever it is drawn.
    pub fn wrap(&self, target: impl IntoElement) -> Div {
        let seen = self.0.clone();
        let follow = canvas(
            move |bounds, window, _| {
                // What is anchored here was placed with the old bounds.
                if seen.replace(bounds) != bounds {
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        );
        div()
            .relative()
            .flex()
            .flex_col()
            .child(target)
            .child(follow.absolute().inset_0())
    }

    /// Next to the wrapped element.
    pub fn placement(&self) -> Placement {
        Placement::Anchored(self.0.get())
    }
}

/// One overlay: what is drawn, and how it is closed.
pub struct Overlay {
    focus: FocusHandle,
    open: bool,
    label: SharedString,
    role: Role,
    placement: Placement,
    scrim_dismisses: bool,
    max_width: Option<f32>,
    backdrop: Option<fn(&Colors) -> Hsla>,
    room: Option<Room>,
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
            max_width: None,
            backdrop: None,
            room: None,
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

    /// The widest a centred, bottom or start overlay is drawn, in dp.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Tell `room` what is free at each frame. In a low window the margin around a
    /// centred overlay shrinks.
    pub(crate) fn room(mut self, room: Room) -> Self {
        self.room = Some(room);
        self
    }

    /// What is drawn behind it instead of the scrim.
    pub fn backdrop(mut self, color: fn(&Colors) -> Hsla) -> Self {
        self.backdrop = Some(color);
        self
    }
}

/// The root of a window: the page, and the overlays above it.
#[derive(IntoElement)]
pub struct OverlayHost {
    page: AnyElement,
    overlays: Vec<Overlay>,
    system_font_scale: bool,
    #[cfg(test)]
    insets: Option<WindowInsets>,
    #[cfg(test)]
    font_scale: Option<f32>,
}

impl OverlayHost {
    /// `page` is what the window shows without an overlay.
    pub fn new(page: impl IntoElement) -> Self {
        Self {
            page: page.into_any_element(),
            overlays: Vec::new(),
            system_font_scale: true,
            #[cfg(test)]
            insets: None,
            #[cfg(test)]
            font_scale: None,
        }
    }

    /// Keep the window's own rem whatever the system's font size says, for an app that
    /// applies the setting itself.
    pub fn ignore_system_font_scale(mut self) -> Self {
        self.system_font_scale = false;
        self
    }

    /// The system's font scale is always 1 outside Android.
    #[cfg(test)]
    pub(crate) fn font_scale(mut self, scale: f32) -> Self {
        self.font_scale = Some(scale);
        self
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
        let colors = Theme::colors(window, cx);
        let viewport = window.viewport_size();
        // gpui-pocket redraws the window when the setting changes.
        let scale = gpui_pocket::font_scale();
        #[cfg(test)]
        let scale = self.font_scale.unwrap_or(scale);
        let scale = if self.system_font_scale { scale } else { 1.0 };
        let count = self.overlays.len();

        let layers = self.overlays.into_iter().enumerate().map(|(i, overlay)| {
            let behind = behind(&overlay, &colors);
            let layer = layer(i, overlay, &insets, viewport, behind);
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

        FontScaled::wrap(
            div().relative().size_full().child(page).children(layers),
            scale,
        )
    }
}

/// What is drawn over the page, behind the overlay.
fn behind(overlay: &Overlay, colors: &Colors) -> Option<Hsla> {
    match overlay.placement {
        _ if overlay.backdrop.is_some() => overlay.backdrop.map(|color| color(colors)),
        Placement::Anchored(_) => None,
        Placement::Center | Placement::Bottom | Placement::Start | Placement::Full => {
            Some(colors.scrim.opacity(SCRIM))
        }
    }
}

/// What content keeps clear of: the safe area and the keyboard.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn padding(insets: &WindowInsets, placement: Placement, low: bool) -> Edges<Pixels> {
    let clear = insets.effective();
    let margin = match placement {
        Placement::Center if low => px(LOW_MARGIN),
        Placement::Center => px(MARGIN),
        Placement::Bottom | Placement::Start | Placement::Anchored(_) | Placement::Full => px(0.0),
    };
    let rest = match placement {
        Placement::Start => px(SIDE_REST),
        Placement::Center | Placement::Bottom | Placement::Anchored(_) | Placement::Full => px(0.0),
    };
    Edges {
        top: clear.top + margin,
        right: clear.right + margin + rest,
        bottom: clear.bottom + margin,
        left: clear.left + margin,
    }
}

fn layer(
    index: usize,
    overlay: Overlay,
    insets: &WindowInsets,
    viewport: Size<Pixels>,
    behind: Option<Hsla>,
) -> Stateful<Div> {
    if let Some(room) = &overlay.room {
        room.measure(viewport, insets);
    }
    let low = overlay.room.as_ref().is_some_and(Room::is_low);
    let clear = padding(insets, overlay.placement, low);
    let on_scrim = overlay.scrim_dismisses.then(|| overlay.on_dismiss.clone());

    let backdrop = div()
        .id("scrim")
        .debug_selector(|| "overlay-scrim".into())
        .absolute()
        .inset_0()
        .occlude()
        .when_some(behind, |element, color| element.bg(color))
        .when_some(on_scrim, |element, on_dismiss| {
            element.on_click(move |_, window, cx| on_dismiss(&DismissEvent, window, cx))
        });

    let layer = div()
        .id(("pocket-overlay", index))
        .role(Role::Group)
        .absolute()
        .inset_0()
        .flex()
        .child(backdrop);
    let placement = overlay.placement;
    if let Placement::Anchored(target) = placement {
        return layer.child(anchored(panel(overlay), target, clear, viewport));
    }
    let layer = layer
        .pt(clear.top)
        .pr(clear.right)
        .pb(clear.bottom)
        .pl(clear.left);
    let layer = match placement {
        Placement::Center => layer.items_center().justify_center(),
        Placement::Bottom => layer.items_end().justify_center(),
        Placement::Start => layer.items_stretch().justify_start(),
        Placement::Anchored(_) | Placement::Full => layer.items_stretch(),
    };
    layer.child(panel(overlay))
}

/// Put `panel` under or over `target`, clear of `clear` on every side.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn anchored(
    panel: Stateful<Div>,
    target: Bounds<Pixels>,
    clear: Edges<Pixels>,
    viewport: Size<Pixels>,
) -> Stateful<Div> {
    let margin = px(ANCHOR_MARGIN);
    let top = clear.top + margin;
    let bottom = viewport.height - clear.bottom - margin;
    let left = clear.left + margin;
    let right = viewport.width - clear.right - margin;

    let under = target.bottom().max(top);
    let over = target.top().min(bottom);
    let panel = panel.absolute();
    let panel = if bottom - under >= over - top {
        panel.top(under).max_h((bottom - under).max(px(0.0)))
    } else {
        panel
            .bottom(viewport.height - over)
            .max_h((over - top).max(px(0.0)))
    };
    // It opens towards the middle of the window.
    if target.center().x <= viewport.width / 2.0 {
        let start = target.left().max(left);
        panel.left(start).max_w((right - start).max(px(0.0)))
    } else {
        let end = target.right().min(right);
        panel
            .right(viewport.width - end)
            .max_w((end - left).max(px(0.0)))
    }
}

fn panel(overlay: Overlay) -> Stateful<Div> {
    let on_dismiss = overlay.on_dismiss;
    let next = overlay.focus.clone();
    let previous = overlay.focus.clone();

    let panel = div()
        .id("panel")
        .debug_selector(|| "overlay-panel".into())
        .role(overlay.role)
        .aria_label(overlay.label)
        .track_focus(&overlay.focus)
        .key_context(if overlay.role == Role::Menu {
            MENU_CONTEXT
        } else {
            OVERLAY_CONTEXT
        })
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
    let width = overlay.max_width;
    match overlay.placement {
        Placement::Center | Placement::Bottom => {
            panel.w_full().max_w(px(width.unwrap_or(MAX_WIDTH)))
        }
        Placement::Start => panel.w_full().max_w(px(width.unwrap_or(SIDE_WIDTH))),
        Placement::Anchored(_) => panel,
        Placement::Full => panel.size_full(),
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
