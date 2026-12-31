// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 navigation drawer: the destinations of an app, standing beside the page
//! or over it.
//!
//! ```rust,ignore
//! let drawer = NavigationDrawer::new("mail", "Mail")
//!     .item(DrawerItem::new("inbox", "Inbox").selected(true).badge("24").on_click(inbox))
//!     .divider()
//!     .item(DrawerItem::new("sent", "Sent").on_click(sent));
//! // Standing, in a row beside the page:
//! div().flex().size_full().child(drawer).child(page);
//! // Or modal, closed by Back, escape and the scrim:
//! OverlayHost::new(page).overlay(drawer.modal(&self.drawer, cx.listener(Self::close)));
//! ```
//!
//! A standing drawer is 360 dp wide, and narrower when its parent is.
//!
//! A modal drawer follows a swipe towards its edge, begun on it or on the scrim, and
//! closes past half its width or when flung. Back, escape and the scrim close it too.
//!
//! <https://m3.material.io/components/navigation-drawer/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`NavigationDrawerTokens`] and [`NavigationDrawer.kt`].
//!
//! [`NavigationDrawerTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationDrawerTokens.kt
//! [`NavigationDrawer.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/NavigationDrawer.kt

use std::rc::Rc;
use std::time::Instant;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, DismissEvent, DispatchPhase, ElementId, Entity, Hsla, Pixels, ScrollEvent,
    SharedString, Window, canvas, div, prelude::*, px, rems,
};

use super::badge::{BadgeVariant, mark};
use super::row::{Look, Row};
use crate::a11y;
use crate::overlay::{OnDismiss, Overlay, OverlayState, Placement};
use crate::sideways::{Sideways, Step};
use crate::theme::{Colors, Theme};

/// The widest drawer.
const WIDTH: f32 = 360.0;
/// Corner radius of the far side of a modal drawer.
const RADIUS: f32 = 16.0;
/// Room beside the destinations.
const PADDING: f32 = 12.0;
/// Height of a destination, and of a headline.
const ITEM: f32 = 56.0;
/// Padding inside a destination.
const ITEM_START: f32 = 16.0;
const ITEM_END: f32 = 24.0;
/// Room between the icon and the label.
const ICON_GAP: f32 = 12.0;
/// Label and headline size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.875, 1.25);
/// How far of its width a swipe takes a modal drawer before it closes, or how fast it
/// goes in dp a second: `DrawerPositionalThreshold` and `DrawerVelocityThreshold`.
const CLOSE_AT: f32 = 0.5;
const FLING: f32 = 400.0;

/// What a modal drawer keeps between frames.
#[derive(Default)]
struct Swipe {
    swipe: Sideways,
    /// How far towards the start edge it is drawn.
    offset: Pixels,
    width: Pixels,
    /// When the swipe began, and where it was then.
    since: Option<(Instant, Pixels)>,
}

impl Swipe {
    /// Take one step, and say whether it closes the drawer.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "lengths and times in floats"
    )]
    fn follow(&mut self, step: Step, now: Instant) -> bool {
        let to = (-step.by).max(px(0.0));
        if step.first {
            self.since = Some((now, to));
        }
        self.offset = to;
        if !step.last {
            return false;
        }
        self.offset = px(0.0);
        let fast = self.since.take().is_some_and(|(then, from)| {
            let seconds = now.duration_since(then).as_secs_f32();
            seconds > 0.0 && f32::from(to - from) / seconds >= FLING
        });
        fast || to > self.width * CLOSE_AT
    }
}

/// Follows the sideways swipes while a modal drawer is open: the drawer and the scrim
/// beside it cover the whole window.
fn follow(state: Entity<Swipe>, on_dismiss: OnDismiss) -> impl IntoElement {
    canvas(
        {
            let state = state.clone();
            move |bounds, _, cx| state.update(cx, |state, _| state.width = bounds.size.width)
        },
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, app| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let now = app.background_executor().now();
                let closes = state.update(app, |state, cx| {
                    let step = state.swipe.step(event, |_| true)?;
                    cx.notify();
                    Some(state.follow(step, now))
                });
                let Some(closes) = closes else {
                    return;
                };
                app.stop_propagation();
                if closes {
                    on_dismiss(&DismissEvent, window, app);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// One destination of a [`NavigationDrawer`].
#[derive(IntoElement)]
pub struct DrawerItem {
    id: ElementId,
    row: Row,
    badge: Option<SharedString>,
    selected: bool,
}

impl DrawerItem {
    /// A destination that shows `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            row: Row::new(label),
            badge: None,
            selected: false,
        }
    }

    /// An SVG drawn before the label.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.row.icon = Some(path.into());
        self
    }

    /// A count at the end. It is spoken after the label.
    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(text.into());
        self
    }

    /// Whether it is where the app is.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Shown greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.row.disabled = disabled;
        self
    }

    /// Runs on release, by touch, enter, space or a screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.row.on_click = Some(Rc::new(on_click));
        self
    }
}

impl RenderOnce for DrawerItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let (label, fill) = if self.row.disabled {
            (colors.on_surface.opacity(0.38), None)
        } else if self.selected {
            (
                colors.on_secondary_container,
                Some(colors.secondary_container),
            )
        } else {
            (colors.on_surface_variant, None)
        };
        let look = Look {
            radius: ITEM / 2.0,
            height: ITEM,
            start: ITEM_START,
            end: ITEM_END,
            gap: ICON_GAP,
            text: TEXT,
            label,
            icons: label,
            trailing: label,
            fill,
            ring: colors.primary,
        };
        let mut row = self.row;
        row.badge = self.badge.map(|text| {
            let badge = mark(text.clone(), BadgeVariant::Alert, &colors);
            (text, Box::new(badge))
        });
        row.draw(self.id, Role::Button, &look)
            .aria_selected(self.selected)
    }
}

#[expect(
    clippy::large_enum_variant,
    reason = "a drawer holds a few destinations"
)]
enum Entry {
    Item(DrawerItem),
    Headline(SharedString),
    Divider,
}

/// The destinations of an app.
#[derive(IntoElement)]
pub struct NavigationDrawer {
    id: ElementId,
    label: SharedString,
    entries: Vec<Entry>,
    /// Set for a modal one.
    on_dismiss: Option<OnDismiss>,
    fill: Option<fn(&Colors) -> Hsla>,
}

impl NavigationDrawer {
    /// `label` names it to screen readers.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            entries: Vec::new(),
            on_dismiss: None,
            fill: None,
        }
    }

    /// Add a title over a group of destinations.
    pub fn headline(mut self, text: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Headline(text.into()));
        self
    }

    /// Add a destination.
    pub fn item(mut self, item: DrawerItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// Add a line between two groups.
    pub fn divider(mut self) -> Self {
        self.entries.push(Entry::Divider);
        self
    }

    /// The role behind the entries: `surface` without it, or `surface container low`
    /// over the page.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// The same drawer over the page. `on_dismiss` runs for Back, escape and the scrim,
    /// and closes `state`.
    pub fn modal(
        mut self,
        state: &OverlayState,
        on_dismiss: impl Fn(&DismissEvent, &mut Window, &mut App) + 'static,
    ) -> Overlay {
        let on_dismiss: OnDismiss = Rc::new(on_dismiss);
        self.on_dismiss = Some(on_dismiss.clone());
        let label = self.label.clone();
        Overlay::new(state, label, self, on_dismiss).placement(Placement::Start)
    }
}

impl RenderOnce for NavigationDrawer {
    #[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let entries = self
            .entries
            .into_iter()
            .enumerate()
            .map(|(index, entry)| match entry {
                Entry::Item(item) => item.into_any_element(),
                Entry::Headline(text) => div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .min_h(px(ITEM))
                    .px(px(ITEM_START))
                    .text_size(rems(TEXT.0))
                    .line_height(rems(TEXT.1))
                    .text_color(colors.on_surface_variant)
                    .child(a11y::text(("drawer-headline", index), text).min_w_0())
                    .into_any_element(),
                Entry::Divider => div()
                    .flex_none()
                    .h(px(1.0))
                    .mx(px(ITEM_START))
                    .my(px(PADDING))
                    .bg(colors.outline_variant)
                    .into_any_element(),
            });
        let drawer = div()
            .id(self.id)
            .debug_selector(|| "drawer".into())
            .flex()
            .flex_col()
            .min_h_0()
            .h_full()
            .max_w(px(WIDTH))
            .overflow_y_scroll()
            .p(px(PADDING))
            .children(entries);
        if let Some(on_dismiss) = self.on_dismiss {
            let swipe = window.use_keyed_state("drawer-swipe", cx, |_, _| Swipe::default());
            let offset = swipe.read(cx).offset;
            // The overlay has the role and the name.
            drawer
                .relative()
                .left(-offset)
                .child(follow(swipe, on_dismiss))
                .flex_1()
                .rounded_r(px(RADIUS))
                .bg(self
                    .fill
                    .map_or(colors.surface_container_low, |fill| fill(&colors)))
        } else {
            drawer
                .w(px(WIDTH))
                .role(Role::Navigation)
                .aria_label(self.label)
                .bg(self.fill.map_or(colors.surface, |fill| fill(&colors)))
        }
    }
}

#[cfg(test)]
mod tests;
