// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Slider and Range Slider.

use gpui::{Hsla, MouseButton, MouseDownEvent, Window, div, prelude::*, px, rgb};

use super::controls::ClickHandler;
use super::theme::{MaterialTheme, color};

// Slider
const SLIDER_TRACK_HEIGHT: f32 = 4.0;
const SLIDER_TRACK_HEIGHT_ACTIVE: f32 = 4.0;
const SLIDER_THUMB_SIZE: f32 = 20.0;
const SLIDER_TOTAL_HEIGHT: f32 = 44.0;

// ═══════════════════════════════════════════════════════════════════════════════
//  Slider
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **Slider**.
///
/// A continuous (or discrete) value selector that displays a track with
/// a thumb indicator. The thumb position represents the current value
/// within a range (default 0.0–1.0).
///
/// **Note:** Since GPUI does not have built-in drag gesture handling,
/// this slider is rendered as a visual representation. For interactive
/// use, wrap it in a view that handles `MouseMoveEvent` to update the
/// value based on horizontal drag position.
///
/// # Layout
///
/// ```text
/// ┌─────────────────────────────────────┐
/// │ ━━━━━━━━━━━━━━━●─────────────────── │
/// │                ↑ thumb at 40%        │
/// └─────────────────────────────────────┘
/// ```
///
/// ## Discrete steps
///
/// When `steps` is set, the slider snaps to evenly spaced positions
/// and tick marks are shown on the track.
pub struct Slider {
    theme: MaterialTheme,
    /// Current value in the range 0.0..=1.0.
    value: f32,
    /// Optional label displayed above or beside the slider.
    label: Option<String>,
    /// Number of discrete steps (0 = continuous).
    steps: u32,
    disabled: bool,
    /// Whether to show the value label tooltip above the thumb.
    show_value_label: bool,
    /// Custom minimum label (e.g. "0").
    min_label: Option<String>,
    /// Custom maximum label (e.g. "100").
    max_label: Option<String>,
    id: Option<gpui::ElementId>,
    on_change: Option<ClickHandler>,
}

impl Slider {
    /// Create a new slider with a default value of 0.0.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            value: 0.0,
            label: None,
            steps: 0,
            disabled: false,
            show_value_label: false,
            min_label: None,
            max_label: None,
            id: None,
            on_change: None,
        }
    }

    /// Set the current value (clamped to 0.0..=1.0).
    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
        self
    }

    /// Set an optional label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set the number of discrete steps (0 = continuous, the default).
    pub fn steps(mut self, steps: u32) -> Self {
        self.steps = steps;
        self
    }

    /// Mark as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show a value label above the thumb.
    pub fn show_value_label(mut self, show: bool) -> Self {
        self.show_value_label = show;
        self
    }

    /// Set min/max labels displayed at the ends of the track.
    pub fn range_labels(
        mut self,
        min_label: impl Into<String>,
        max_label: impl Into<String>,
    ) -> Self {
        self.min_label = Some(min_label.into());
        self.max_label = Some(max_label.into());
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set a click handler (tapped position for approximate value selection).
    pub fn on_change(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl IntoElement for Slider {
    type Element = <gpui::Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(
        clippy::cast_possible_truncation,
        clippy::too_many_lines,
        reason = "baseline"
    )]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let active_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.38)
        } else {
            color(t.primary)
        };

        let inactive_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.12)
        } else {
            color(t.surface_container_highest)
        };

        let thumb_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.38)
        } else {
            color(t.primary)
        };

        let label_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.38)
        } else {
            color(t.on_surface)
        };

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("slider".into()));

        // We simulate the slider track using two divs:
        // - Active portion (left, filled)
        // - Inactive portion (right, subdued)
        // The thumb is positioned as absolute element.

        // Percentage for layout (integer for readability)
        let pct = (self.value * 100.0).round() as i32;
        let pct_f = self.value;

        let mut container = div()
            .id(elem_id)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .w_full()
            .cursor_pointer();

        // Label
        if let Some(label_text) = self.label {
            container = container.child(div().text_sm().text_color(label_color).child(label_text));
        }

        // Track row (min_label + track + max_label)
        let mut track_row = div().flex().flex_row().items_center().gap(px(8.0)).w_full();

        // Min label
        if let Some(ref min_text) = self.min_label {
            track_row = track_row.child(
                div()
                    .text_xs()
                    .text_color(rgb(t.on_surface_variant))
                    .child(min_text.clone()),
            );
        }

        // The track itself — a horizontal bar with active and inactive portions.
        // We use a relative container and position the thumb as absolute.
        let mut track_container = div()
            .flex_1()
            .h(px(SLIDER_TOTAL_HEIGHT))
            .flex()
            .flex_row()
            .items_center()
            .relative();

        // Track background (inactive — full width)
        track_container = track_container.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(SLIDER_TRACK_HEIGHT))
                .rounded(px(SLIDER_TRACK_HEIGHT / 2.0))
                .bg(inactive_color),
        );

        // Track active portion (from left to thumb position)
        // We approximate the width using a percentage. Since GPUI doesn't have
        // percentage-based widths natively, we render the active track
        // as part of the flex layout.
        track_container = track_container.child(
            div()
                .absolute()
                .left_0()
                .h(px(SLIDER_TRACK_HEIGHT_ACTIVE))
                .rounded(px(SLIDER_TRACK_HEIGHT_ACTIVE / 2.0))
                .bg(active_color)
                // We use a proportional width. Since we can't do % in GPUI,
                // we put this as a child that extends from the left. The parent
                // container's width is dynamic, so the absolute positioning
                // provides an approximation. For the demo, we use a fixed
                // width based on a standard track size.
                .w(gpui::relative(pct_f)),
        );

        // Tick marks for discrete sliders
        if self.steps > 1 {
            let mut ticks = div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(SLIDER_TRACK_HEIGHT))
                .flex()
                .flex_row()
                .items_center()
                .justify_between();

            for i in 0..=self.steps {
                let tick_active = (i as f32 / self.steps as f32) <= self.value;
                let tick_color: Hsla = if tick_active {
                    color(t.on_primary)
                } else {
                    color(t.on_surface_variant)
                };
                ticks = ticks.child(div().size(px(4.0)).rounded_full().bg(tick_color));
            }

            track_container = track_container.child(ticks);
        }

        // Thumb — rendered as a circle centered on the track.
        // We position it using left percentage.
        let mut thumb = div()
            .absolute()
            .top(px((SLIDER_TOTAL_HEIGHT - SLIDER_THUMB_SIZE) / 2.0))
            .left(gpui::relative(pct_f))
            // Offset to center the thumb on the value position
            .ml(px(-(SLIDER_THUMB_SIZE / 2.0)))
            .size(px(SLIDER_THUMB_SIZE))
            .rounded_full()
            .bg(thumb_color);

        // Value label tooltip above the thumb
        if self.show_value_label && !self.disabled {
            thumb = thumb.child(
                div()
                    .absolute()
                    .bottom(px(SLIDER_THUMB_SIZE + 4.0))
                    .left(px(-4.0))
                    .min_w(px(28.0))
                    .h(px(28.0))
                    .px(px(6.0))
                    .rounded(px(14.0))
                    .bg(rgb(t.primary))
                    .text_color(rgb(t.on_primary))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.0))
                    .child(format!("{}", pct)),
            );
        }

        track_container = track_container.child(thumb);

        track_row = track_row.child(track_container);

        // Max label
        if let Some(ref max_text) = self.max_label {
            track_row = track_row.child(
                div()
                    .text_xs()
                    .text_color(rgb(t.on_surface_variant))
                    .child(max_text.clone()),
            );
        }

        container = container.child(track_row);

        // Click handler
        if let Some(handler) = self.on_change {
            if !self.disabled {
                container = container.on_mouse_down(MouseButton::Left, handler);
            }
        }

        container.into_element()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
//  RangeSlider
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **Range Slider**.
///
/// A two-thumb slider for selecting a range of values. The active track
/// portion extends between the two thumbs.
///
/// Like the single-thumb [`Slider`], this component provides a visual
/// representation. Interactive drag handling requires wrapping in a view
/// that processes `MouseMoveEvent`.
///
/// # Layout
///
/// ```text
/// ┌─────────────────────────────────────┐
/// │ ──────●━━━━━━━━━━━━●─────────────── │
/// │       ↑ start      ↑ end            │
/// └─────────────────────────────────────┘
/// ```
pub struct RangeSlider {
    theme: MaterialTheme,
    /// Start value in the range 0.0..=1.0.
    start: f32,
    /// End value in the range 0.0..=1.0.
    end: f32,
    /// Optional label displayed above the slider.
    label: Option<String>,
    /// Number of discrete steps (0 = continuous).
    steps: u32,
    disabled: bool,
    id: Option<gpui::ElementId>,
}

impl RangeSlider {
    /// Create a new range slider with default range 0.0–1.0.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            start: 0.0,
            end: 1.0,
            label: None,
            steps: 0,
            disabled: false,
            id: None,
        }
    }

    /// Set the selected range (values clamped to 0.0..=1.0).
    ///
    /// If `start > end`, they will be swapped automatically.
    pub fn range(mut self, start: f32, end: f32) -> Self {
        let s = start.clamp(0.0, 1.0);
        let e = end.clamp(0.0, 1.0);
        self.start = s.min(e);
        self.end = s.max(e);
        self
    }

    /// Set an optional label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set discrete steps (0 = continuous).
    pub fn steps(mut self, steps: u32) -> Self {
        self.steps = steps;
        self
    }

    /// Mark as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl IntoElement for RangeSlider {
    type Element = <gpui::Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(
        clippy::cast_possible_truncation,
        clippy::too_many_lines,
        reason = "baseline"
    )]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let active_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.38)
        } else {
            color(t.primary)
        };

        let inactive_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.12)
        } else {
            color(t.surface_container_highest)
        };

        let thumb_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.38)
        } else {
            color(t.primary)
        };

        let label_color: Hsla = if self.disabled {
            gpui::hsla(0.0, 0.0, 0.5, 0.38)
        } else {
            color(t.on_surface)
        };

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("range-slider".into()));

        let mut container = div().id(elem_id).flex().flex_col().gap(px(4.0)).w_full();

        // Label
        if let Some(label_text) = self.label {
            container = container.child(div().text_sm().text_color(label_color).child(label_text));
        }

        // Track container
        let mut track_container = div()
            .flex_1()
            .h(px(SLIDER_TOTAL_HEIGHT))
            .flex()
            .flex_row()
            .items_center()
            .relative()
            .w_full();

        // Full inactive track
        track_container = track_container.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(SLIDER_TRACK_HEIGHT))
                .rounded(px(SLIDER_TRACK_HEIGHT / 2.0))
                .bg(inactive_color),
        );

        // Active portion (between start and end)
        track_container = track_container.child(
            div()
                .absolute()
                .left(gpui::relative(self.start))
                .w(gpui::relative(self.end - self.start))
                .h(px(SLIDER_TRACK_HEIGHT_ACTIVE))
                .rounded(px(SLIDER_TRACK_HEIGHT_ACTIVE / 2.0))
                .bg(active_color),
        );

        // Tick marks for discrete sliders
        if self.steps > 1 {
            let mut ticks = div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(SLIDER_TRACK_HEIGHT))
                .flex()
                .flex_row()
                .items_center()
                .justify_between();

            for i in 0..=self.steps {
                let pos = i as f32 / self.steps as f32;
                let in_range = pos >= self.start && pos <= self.end;
                let tick_color: Hsla = if in_range {
                    color(t.on_primary)
                } else {
                    color(t.on_surface_variant)
                };
                ticks = ticks.child(div().size(px(4.0)).rounded_full().bg(tick_color));
            }

            track_container = track_container.child(ticks);
        }

        // Start thumb
        track_container = track_container.child(
            div()
                .absolute()
                .top(px((SLIDER_TOTAL_HEIGHT - SLIDER_THUMB_SIZE) / 2.0))
                .left(gpui::relative(self.start))
                .ml(px(-(SLIDER_THUMB_SIZE / 2.0)))
                .size(px(SLIDER_THUMB_SIZE))
                .rounded_full()
                .bg(thumb_color),
        );

        // End thumb
        track_container = track_container.child(
            div()
                .absolute()
                .top(px((SLIDER_TOTAL_HEIGHT - SLIDER_THUMB_SIZE) / 2.0))
                .left(gpui::relative(self.end))
                .ml(px(-(SLIDER_THUMB_SIZE / 2.0)))
                .size(px(SLIDER_THUMB_SIZE))
                .rounded_full()
                .bg(thumb_color),
        );

        container = container.child(track_container);

        // Range labels below
        let start_pct = (self.start * 100.0).round() as i32;
        let end_pct = (self.end * 100.0).round() as i32;
        container = container.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .text_xs()
                .text_color(rgb(t.on_surface_variant))
                .child(format!("{}%", start_pct))
                .child(format!("{}%", end_pct)),
        );

        container.into_element()
    }
}
