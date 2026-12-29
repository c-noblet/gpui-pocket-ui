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
//! reader. Back, escape and the scrim close it too.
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
    AnyElement, App, DismissEvent, DispatchPhase, Hsla, IntoElement, SharedString, TouchDragEvent,
    TouchPhase, Window, canvas, div, prelude::*, px,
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
/// How far down a swipe on the handle goes to close the sheet.
const SWIPE: f32 = 56.0;
/// How far a finger may move and still tap.
const SLOP: f32 = 8.0;
/// Padding beside and under what the app puts in the sheet.
const PADDING: f32 = 24.0;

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
                children: Vec::new(),
            },
        }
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

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let handle = handle(
            self.handle,
            self.on_dismiss,
            colors.on_surface_variant,
            colors.primary,
        );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .rounded_t(px(RADIUS))
            .bg(colors.surface_container_low)
            .text_color(colors.on_surface)
            .child(div().flex().flex_none().justify_center().child(handle))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .px(px(PADDING))
                    .pb(px(PADDING))
                    .children(self.children),
            )
    }
}

fn handle(label: SharedString, on_dismiss: OnDismiss, color: Hsla, ring: Hsla) -> impl IntoElement {
    let tapped = on_dismiss.clone();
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
        .child(swipe_down(on_dismiss));
    pressable(
        "sheet-handle",
        Role::Button,
        label,
        false,
        ring,
        Some(Rc::new(move |_, window, cx| {
            tapped(&DismissEvent, window, cx);
        })),
    )
    .child(drawn)
}

/// Run `on_dismiss` for a finger that goes down on this and lifts well under it.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn swipe_down(on_dismiss: OnDismiss) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |_, hitbox, window, cx| {
            let held = window.use_keyed_state("sheet-swipe", cx, |_, _| false);
            window.on_mouse_event(move |event: &TouchDragEvent, phase, window, app| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                match event.phase {
                    TouchPhase::Started => {
                        let on = hitbox.is_hovered(window);
                        held.update(app, |held, _| *held = on);
                        if on {
                            // The sheet does not scroll under this finger. It is no tap
                            // for gpui any more, so the end below handles one too.
                            window.prevent_default();
                        }
                    }
                    TouchPhase::Moved => {}
                    TouchPhase::Ended => {
                        let down = event.position.y - event.start_position.y;
                        let still = down.abs() < px(SLOP)
                            && (event.position.x - event.start_position.x).abs() < px(SLOP);
                        let held = held.update(app, |held, _| std::mem::take(held));
                        if held && (still || down >= px(SWIPE)) {
                            on_dismiss(&DismissEvent, window, app);
                        }
                    }
                    TouchPhase::Cancelled => held.update(app, |held, _| *held = false),
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests;
