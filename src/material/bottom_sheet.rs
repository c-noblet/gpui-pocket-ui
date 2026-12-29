// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! The Material 3 modal bottom sheet: what the app puts in it, under a drag handle.
//!
//! ```rust,ignore
//! OverlayHost::new(page).overlay(
//!     BottomSheet::new(&self.share, "Share", "Close", cx.listener(Self::keep))
//!         .child(Button::new("copy", "Copy the link")),
//! )
//! ```
//!
//! The handle closes it: by a tap, by a swipe down, from the keyboard or from a screen
//! reader. Back, escape and the scrim close it too. The sheet follows the finger that
//! holds the handle.
//!
//! [`BottomSheet::expandable`] opens it partly, over at most half the window, then full. A
//! swipe up on the handle or a tap on it shows the rest; a swipe down goes back a step.
//! The handle is then named after what a tap does, and Back closes the sheet. What does
//! not fit the partial sheet scrolls inside it.
//!
//! <https://m3.material.io/components/bottom-sheets/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`SheetBottomTokens`] and [`SheetDefaults.kt`].
//!
//! [`SheetBottomTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SheetBottomTokens.kt
//! [`SheetDefaults.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/SheetDefaults.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, DismissEvent, DispatchPhase, Entity, Hsla, IntoElement, Pixels, SharedString,
    TouchDragEvent, TouchPhase, Window, canvas, div, prelude::*, px,
};

use crate::overlay::{OnDismiss, Overlay, OverlayState, Placement};
use crate::pressable::{pressable, state_layer};
use crate::theme::Theme;

/// Corner radius of the top of the sheet.
const RADIUS: f32 = 28.0;
/// The widest sheet.
const MAX_WIDTH: f32 = 640.0;
/// The drag handle.
const HANDLE_WIDTH: f32 = 32.0;
const HANDLE_HEIGHT: f32 = 4.0;
/// Width of the target around the handle.
const TARGET_WIDTH: f32 = 96.0;
/// How far a swipe on the handle goes to change or close the sheet:
/// `BottomSheetDefaults.PositionalThreshold`.
const SWIPE: f32 = 56.0;
/// How far a finger may move and still tap.
const SLOP: f32 = 8.0;
/// Padding beside and under what the app puts in the sheet.
const PADDING: f32 = 24.0;
/// Height of the row of the handle.
const HANDLE_ROW: f32 = 48.0;

type OnExpand = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// What the handle does with where the finger or the key left it.
type OnRelease = Rc<dyn Fn(Release, &mut Window, &mut App)>;

/// A sheet that opens partly.
#[derive(Clone)]
struct Expandable {
    expanded: bool,
    more: SharedString,
    less: SharedString,
    on_change: OnExpand,
}

/// What the sheet keeps between frames.
#[derive(Default)]
struct State {
    /// How high it was last drawn, and how high what it holds is.
    height: Pixels,
    natural: Pixels,
    /// The height at the start of a drag, and how far down the finger went since.
    drag: Option<(Pixels, Pixels)>,
}

/// Where the sheet goes when the finger leaves its handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Release {
    Stay,
    Tap,
    Expand,
    Collapse,
    Close,
}

/// `down` is how far the finger went, `left` how high the sheet under it is now.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn release(expanded: Option<bool>, down: Pixels, left: Pixels, window_height: Pixels) -> Release {
    if down >= px(SWIPE) {
        // Far enough under the partial sheet, there is nothing to go back to.
        return if expanded == Some(true) && left > window_height / 4.0 {
            Release::Collapse
        } else {
            Release::Close
        };
    }
    if down <= px(-SWIPE) && expanded == Some(false) {
        return Release::Expand;
    }
    Release::Stay
}

/// A sheet from the bottom edge. Give it to an `OverlayHost`.
pub struct BottomSheet<'a> {
    state: &'a OverlayState,
    label: SharedString,
    content: Content,
}

#[derive(IntoElement)]
struct Content {
    handle: SharedString,
    on_dismiss: OnDismiss,
    expandable: Option<Expandable>,
    children: Vec<AnyElement>,
}

impl<'a> BottomSheet<'a> {
    /// `label` names the sheet and `handle` its drag handle, to screen readers.
    /// `on_dismiss` runs for the handle, Back, escape and the scrim, and closes `state`.
    pub fn new(
        state: &'a OverlayState,
        label: impl Into<SharedString>,
        handle: impl Into<SharedString>,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            label: label.into(),
            content: Content {
                handle: handle.into(),
                on_dismiss: Rc::new(on_dismiss),
                expandable: None,
                children: Vec::new(),
            },
        }
    }

    /// Open it partly unless `expanded`. `more` and `less` name the handle to screen
    /// readers while the sheet is partial and full. `on_change` runs with the new value,
    /// which the app stores.
    pub fn expandable(
        mut self,
        expanded: bool,
        more: impl Into<SharedString>,
        less: impl Into<SharedString>,
        on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.content.expandable = Some(Expandable {
            expanded,
            more: more.into(),
            less: less.into(),
            on_change: Rc::new(on_change),
        });
        self
    }

    /// Add something under the handle.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content.children.push(child.into_any_element());
        self
    }
}

impl From<BottomSheet<'_>> for Overlay {
    fn from(sheet: BottomSheet<'_>) -> Self {
        let on_dismiss = sheet.content.on_dismiss.clone();
        Overlay::new(sheet.state, sheet.label, sheet.content, on_dismiss)
            .placement(Placement::Bottom)
            .max_width(MAX_WIDTH)
    }
}

/// Keeps in the sheet's state how high what it is laid in is drawn.
fn measure(state: &Entity<State>, keep: fn(&mut State, Pixels)) -> impl IntoElement {
    let state = state.clone();
    canvas(
        move |bounds, _, cx| state.update(cx, |state, _| keep(state, bounds.size.height)),
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

impl RenderOnce for Content {
    #[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let state = window.use_keyed_state("sheet", cx, |_, _| State::default());
        let partial = self.expandable.as_ref().is_some_and(|e| !e.expanded);
        let dragged = state.read(cx).drag.map(|(from, down)| {
            (from - down)
                .max(px(0.0))
                .min(state.read(cx).natural + px(HANDLE_ROW))
        });
        let half = window.viewport_size().height / 2.0;
        let handle = handle(&self, &state, colors.on_surface_variant, colors.primary);

        div()
            .debug_selector(|| "sheet".into())
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_hidden()
            .rounded_t(px(RADIUS))
            .bg(colors.surface_container_low)
            .text_color(colors.on_surface)
            .when_some(dragged, |sheet, height| sheet.h(height).flex_none())
            .when(dragged.is_none() && partial, |sheet| sheet.max_h(half))
            .child(measure(&state, |state, height| state.height = height))
            .child(div().flex().flex_none().justify_center().child(handle))
            .child(
                div()
                    .id("sheet-body")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .px(px(PADDING))
                            .pb(px(PADDING))
                            .child(measure(&state, |state, height| state.natural = height))
                            .children(self.children),
                    ),
            )
    }
}

fn handle(content: &Content, state: &Entity<State>, color: Hsla, ring: Hsla) -> impl IntoElement {
    let on_dismiss = content.on_dismiss.clone();
    let expandable = content.expandable.clone();
    let label = match &expandable {
        None => content.handle.clone(),
        Some(e) if e.expanded => e.less.clone(),
        Some(e) => e.more.clone(),
    };
    let act: OnRelease = {
        let expandable = expandable.clone();
        Rc::new(move |release, window, cx| match (release, &expandable) {
            (Release::Stay, _) => {}
            (Release::Close, _) | (Release::Tap, None) => on_dismiss(&DismissEvent, window, cx),
            (Release::Tap, Some(e)) => (e.on_change)(&!e.expanded, window, cx),
            (Release::Expand, Some(e)) => (e.on_change)(&true, window, cx),
            (Release::Collapse, Some(e)) => (e.on_change)(&false, window, cx),
            (Release::Expand | Release::Collapse, None) => {}
        })
    };
    let tapped = act.clone();
    let drawn = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .w(px(TARGET_WIDTH))
        .h(px(40.0))
        .rounded_full()
        .child(state_layer(color))
        .child(
            div()
                .w(px(HANDLE_WIDTH))
                .h(px(HANDLE_HEIGHT))
                .rounded_full()
                .bg(color),
        )
        .child(drag_area(
            state.clone(),
            expandable.map(|e| e.expanded),
            act,
        ));
    pressable(
        "sheet-handle",
        Role::Button,
        label,
        false,
        ring,
        Some(Rc::new(move |_, window, cx| {
            tapped(Release::Tap, window, cx);
        })),
    )
    .child(drawn)
}

/// Follow a finger that goes down on this, and say where it left the sheet.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn drag_area(state: Entity<State>, expanded: Option<bool>, act: OnRelease) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &TouchDragEvent, phase, window, app| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let down = event.position.y - event.start_position.y;
                let held = state.read(app).drag.map(|(from, _)| from);
                match (event.phase, held) {
                    (TouchPhase::Started, _) if hitbox.is_hovered(window) => {
                        // The sheet does not scroll under this finger. It is no tap for
                        // gpui any more, so the end below handles one too.
                        window.prevent_default();
                        state.update(app, |state, _| {
                            state.drag = Some((state.height, px(0.0)));
                        });
                    }
                    (TouchPhase::Moved, Some(from)) => state.update(app, |state, cx| {
                        state.drag = Some((from, down));
                        cx.notify();
                    }),
                    (TouchPhase::Ended, Some(from)) => {
                        state.update(app, |state, cx| {
                            state.drag = None;
                            cx.notify();
                        });
                        let still = down.abs() < px(SLOP)
                            && (event.position.x - event.start_position.x).abs() < px(SLOP);
                        let to = if still {
                            Release::Tap
                        } else {
                            release(expanded, down, from - down, window.viewport_size().height)
                        };
                        act(to, window, app);
                    }
                    (TouchPhase::Cancelled, Some(_)) => state.update(app, |state, cx| {
                        state.drag = None;
                        cx.notify();
                    }),
                    _ => {}
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests;
