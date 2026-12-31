// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material 3 tooltips: the plain one, a few words over a control, and the rich one, with a
//! title and an action.
//!
//! ```rust,ignore
//! Tooltip::new("save-tip", "Save to favourites", Button::icon("save", Icon::new(path, "Save to favourites")));
//! ```
//!
//! The plain tooltip shows while a finger rests on its target or a mouse is over it, and
//! while the target has the focus of a keyboard. It is no part of the target's name: give
//! the target a label that says at least the same to screen readers.
//!
//! The rich tooltip is an overlay the app opens, from a button for instance:
//!
//! ```rust,ignore
//! let target = self.anchor.wrap(Button::new("why", "Why?").on_click(cx.listener(Self::open)));
//! OverlayHost::new(page).overlay(
//!     RichTooltip::new(&self.tip, &self.anchor, "Auto-delete", "After 30 days.", close)
//!         .action("Settings", settings),
//! )
//! ```
//!
//! <https://m3.material.io/components/tooltips/specs>
//!
//! The numbers come from the source of androidx.compose (Apache-2.0): [`PlainTooltipTokens`],
//! [`RichTooltipTokens`], [`Tooltip.kt`] and, for how long it stays, [`BasicTooltip.kt`].
//!
//! [`PlainTooltipTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/PlainTooltipTokens.kt
//! [`RichTooltipTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/RichTooltipTokens.kt
//! [`Tooltip.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Tooltip.kt
//! [`BasicTooltip.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/foundation/foundation/src/commonMain/kotlin/androidx/compose/foundation/BasicTooltip.kt

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Anchor, AnyElement, App, Bounds, ClickEvent, DismissEvent, DispatchPhase, ElementId, Entity,
    FocusHandle, Hitbox, HitboxBehavior, LongPressEvent, Pixels, SharedString, Task, TouchPhase,
    Window, anchored, canvas, deferred, div, point, prelude::*, px, rems,
};

use crate::a11y;
use crate::material::button::{Button, Variant};
use crate::overlay::{AnchorState, OnDismiss, Overlay, OverlayState};
use crate::pressable::OnClick;
use crate::theme::Theme;

/// How long a plain tooltip stays once the finger lifts.
const STAYS: Duration = Duration::from_millis(1500);
/// Room between a tooltip and its target.
const GAP: f32 = 4.0;
/// Room between a tooltip and the edge of the window.
const MARGIN: f32 = 8.0;

/// The plain tooltip.
const PLAIN_RADIUS: f32 = 4.0;
const PLAIN_PADDING: (f32, f32) = (8.0, 4.0);
const PLAIN_MIN: (f32, f32) = (40.0, 24.0);
const PLAIN_MAX_WIDTH: f32 = 200.0;
/// Size and line, in rems so that they follow the text size.
const PLAIN_TEXT: (f32, f32) = (0.75, 1.0);

/// The rich tooltip.
const RICH_RADIUS: f32 = 12.0;
const RICH_PADDING: (f32, f32) = (16.0, 12.0);
const RICH_MAX_WIDTH: f32 = 320.0;
const RICH_TEXT: (f32, f32) = (0.875, 1.25);

/// A few words shown over `target`.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    text: SharedString,
    target: AnyElement,
}

impl Tooltip {
    /// `target` is what the text is about. It keeps its own clicks.
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        target: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            target: target.into_any_element(),
        }
    }
}

/// What a plain tooltip remembers between two frames.
struct Shown {
    bounds: Bounds<Pixels>,
    held: bool,
    hovered: bool,
    focus: FocusHandle,
    hide: Task<()>,
}

impl Shown {
    fn new(cx: &mut App) -> Self {
        Self {
            bounds: Bounds::default(),
            held: false,
            hovered: false,
            focus: cx.focus_handle(),
            hide: Task::ready(()),
        }
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let shown = window.use_keyed_state(self.id.clone(), cx, |_, cx| Shown::new(cx));
        let state = shown.read(cx);
        let (bounds, focus) = (state.bounds, state.focus.clone());
        let visible = state.held
            // A finger that lifts leaves the pointer behind.
            || (state.hovered && !window.last_input_was_touch())
            || (window.last_input_was_keyboard() && focus.contains_focused(window, cx));

        let bubble = visible.then(|| {
            let bubble = div()
                .debug_selector(|| "tooltip".into())
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(PLAIN_MIN.0))
                .min_h(px(PLAIN_MIN.1))
                .max_w(px(PLAIN_MAX_WIDTH))
                .px(px(PLAIN_PADDING.0))
                .py(px(PLAIN_PADDING.1))
                .rounded(px(PLAIN_RADIUS))
                .bg(colors.inverse_surface)
                .text_color(colors.inverse_on_surface)
                .text_size(rems(PLAIN_TEXT.0))
                .line_height(rems(PLAIN_TEXT.1))
                .child(a11y::text("tooltip-text", self.text).min_w_0());
            deferred(
                anchored()
                    .anchor(Anchor::BottomCenter)
                    .attach(bounds, Anchor::TopCenter)
                    .offset(point(px(0.0), px(-GAP)))
                    .snap_to_window_with_margin(px(MARGIN))
                    .child(bubble),
            )
        });

        let hover = shown.clone();
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_col()
            .track_focus(&focus)
            .on_hover(move |hovered, _, app| {
                hover.update(app, |tip, ctx| {
                    tip.hovered = *hovered;
                    ctx.notify();
                });
            })
            .child(self.target)
            .child(long_press(shown))
            .children(bubble)
    }
}

/// Follow where the target is drawn and a finger that rests on it.
fn long_press(shown: Entity<Shown>) -> impl IntoElement {
    let seen = shown.clone();
    canvas(
        move |bounds, window, app| {
            seen.update(app, |state, _| state.bounds = bounds);
            window.insert_hitbox(bounds, HitboxBehavior::Normal)
        },
        move |_, hitbox, window, _| listen(shown, hitbox, window),
    )
    .absolute()
    .inset_0()
}

fn listen(shown: Entity<Shown>, hitbox: Hitbox, window: &mut Window) {
    window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        match event.phase {
            TouchPhase::Started if !window.default_prevented() && hitbox.is_hovered(window) => {
                // Claimed: the finger that lifts clicks nothing.
                window.prevent_default();
                cx.stop_propagation();
                shown.update(cx, |state, ctx| {
                    state.held = true;
                    state.hide = Task::ready(());
                    ctx.notify();
                });
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                shown.update(cx, hide_later);
            }
            TouchPhase::Started | TouchPhase::Moved => {}
        }
    });
}

fn hide_later(state: &mut Shown, cx: &mut gpui::Context<Shown>) {
    if !state.held {
        return;
    }
    state.hide = cx.spawn(async move |this, app| {
        app.background_executor().timer(STAYS).await;
        // The tooltip may be gone with its page.
        this.update(app, |tip, ctx| {
            tip.held = false;
            ctx.notify();
        })
        .ok();
    });
}

/// A title, a text and an action next to their target. Give it to an `OverlayHost`.
pub struct RichTooltip<'a> {
    state: &'a OverlayState,
    anchor: &'a AnchorState,
    content: Content,
    on_dismiss: OnDismiss,
}

#[derive(IntoElement)]
struct Content {
    title: SharedString,
    body: SharedString,
    action: Option<(SharedString, OnClick)>,
}

impl<'a> RichTooltip<'a> {
    /// `on_dismiss` runs for Back, escape and a tap outside, and closes `state`.
    pub fn new(
        state: &'a OverlayState,
        anchor: &'a AnchorState,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state,
            anchor,
            content: Content {
                title: title.into(),
                body: body.into(),
                action: None,
            },
            on_dismiss: Rc::new(on_dismiss),
        }
    }

    /// A button under the text.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.content.action = Some((label.into(), Rc::new(on_click)));
        self
    }
}

impl From<RichTooltip<'_>> for Overlay {
    fn from(tooltip: RichTooltip<'_>) -> Self {
        let title = tooltip.content.title.clone();
        Overlay::new(tooltip.state, title, tooltip.content, tooltip.on_dismiss)
            .placement(tooltip.anchor.placement())
    }
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let action = self.action.map(|(label, on_click)| {
            let mut button = Button::new("tooltip-action", label).variant(Variant::Text);
            button.set_on_click(on_click);
            div().flex().child(button)
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .max_w(px(RICH_MAX_WIDTH))
            .px(px(RICH_PADDING.0))
            .py(px(RICH_PADDING.1))
            .gap(px(GAP))
            .rounded(px(RICH_RADIUS))
            .bg(colors.surface_container)
            .shadow_md()
            .text_size(rems(RICH_TEXT.0))
            .line_height(rems(RICH_TEXT.1))
            .text_color(colors.on_surface_variant)
            .child(
                div()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(self.title),
            )
            .child(a11y::text("tooltip-body", self.body))
            .children(action)
    }
}

#[cfg(test)]
mod tests;
