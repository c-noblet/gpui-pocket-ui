// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The Material 3 time input: hours and minutes typed in two fields. It has no dial.
//!
//! It is an entity, because its two text fields are. Once two digits make an hour, the focus
//! goes to the minutes; four digits typed or pasted at once fill both.
//!
//! ```rust,ignore
//! let time = cx.new(|cx| TimeInput::new("alarm", "Alarm", labels, None, Time::new(7, 30), window, cx));
//! cx.subscribe(&time, |this, _, TimeInputEvent::Changed(time), cx| this.set(*time, cx))
//!     .detach();
//! ```
//!
//! <https://m3.material.io/components/time-pickers/specs>
//!
//! The width of a field is `TimeFieldContainerWidth` of [`TimeInputTokens`] from
//! androidx.compose.material3 (Apache-2.0). The fields are the outlined [`TextField`], whose
//! text is smaller than the specification's.
//!
//! [`TimeInputTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/TimeInputTokens.kt

use gpui::accesskit::Role;
use gpui::{
    Context, ElementId, Entity, EventEmitter, Focusable, SharedString, Window, div, prelude::*, px,
    rems,
};

use super::segmented::SegmentedButton;
use super::text_field::{KeyboardType, TextField, TextFieldEvent, Variant};
use crate::theme::Theme;

/// Digits of an hour, and of a minute.
const DIGITS: usize = 2;
/// Width of a field.
const FIELD: f32 = 96.0;
/// Room between the fields and the period.
const GAP: f32 = 12.0;
/// Size and line of the label, in rems.
const TEXT: (f32, f32) = (0.75, 1.0);

/// A time of day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    hour: u8,
    minute: u8,
}

impl Time {
    /// `hour` from 0 to 23, `minute` from 0 to 59, else `None`.
    pub fn new(hour: u8, minute: u8) -> Option<Self> {
        (hour < 24 && minute < 60).then_some(Self { hour, minute })
    }

    /// 0 to 23.
    pub fn hour(self) -> u8 {
        self.hour
    }

    /// 0 to 59.
    pub fn minute(self) -> u8 {
        self.minute
    }

    /// The hour of a 12 hour clock, and whether it is after noon.
    fn twelve(self) -> (u8, bool) {
        let hour = match self.hour % 12 {
            0 => 12,
            hour => hour,
        };
        (hour, self.hour >= 12)
    }
}

/// The words of the input, in the app's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeLabels {
    /// Names the hour field.
    pub hour: SharedString,
    /// Names the minute field.
    pub minute: SharedString,
    /// Under a field whose number is out of range.
    pub invalid: SharedString,
}

/// What the app hears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInputEvent {
    /// The user changed it: the time, or `None` while it is not one.
    Changed(Option<Time>),
}

/// Morning and afternoon, for a 12 hour clock.
struct Period {
    names: [SharedString; 2],
    after_noon: bool,
}

/// Two fields for a time. Make one with `cx.new`.
pub struct TimeInput {
    id: SharedString,
    label: SharedString,
    invalid: SharedString,
    hour: Entity<TextField>,
    minute: Entity<TextField>,
    period: Option<Period>,
}

impl EventEmitter<TimeInputEvent> for TimeInput {}

fn field(
    id: String,
    label: &SharedString,
    text: Option<String>,
    window: &mut Window,
    cx: &mut Context<TimeInput>,
) -> Entity<TextField> {
    let label = label.clone();
    let field = cx.new(|cx| {
        TextField::new(ElementId::Name(id.into()), label, cx)
            .variant(Variant::Outlined)
            .keyboard(KeyboardType::NumberPad)
            .with_text(&text.unwrap_or_default())
    });
    cx.subscribe_in(&field, window, |input, field, event, window, cx| {
        if *event == TextFieldEvent::Changed {
            input.typed(field, window, cx);
        }
    })
    .detach();
    field
}

/// What was typed, if it is a number of `from` to `to`.
fn number(text: &str, from: u8, to: u8) -> Option<u8> {
    let digits = (1..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    let number: u8 = text.parse().ok().filter(|_| digits)?;
    (from..=to).contains(&number).then_some(number)
}

impl TimeInput {
    /// `label` names the pair. `period` gives the names of morning and afternoon for a
    /// 12 hour clock; `None` makes a 24 hour one. The fields have the ids `{id}-hour` and
    /// `{id}-minute`, the period `{id}-period-0` and `{id}-period-1`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        words: TimeLabels,
        period: Option<[SharedString; 2]>,
        time: Option<Time>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let id = id.into();
        let shown = time.map(|time| match period {
            Some(_) => time.twelve(),
            None => (time.hour, false),
        });
        let hour = shown.map(|(hour, _)| hour.to_string());
        let minute = time.map(|time| format!("{:02}", time.minute));
        Self {
            hour: field(format!("{id}-hour"), &words.hour, hour, window, cx),
            minute: field(format!("{id}-minute"), &words.minute, minute, window, cx),
            period: period.map(|names| Period {
                names,
                after_noon: shown.is_some_and(|(_, after)| after),
            }),
            label: label.into(),
            invalid: words.invalid,
            id,
        }
    }

    /// The time typed, if it is one.
    pub fn time(&self, cx: &gpui::App) -> Option<Time> {
        let minute = number(self.minute.read(cx).text(), 0, 59)?;
        let hour = self.hour.read(cx).text();
        let hour = match &self.period {
            Some(period) => {
                (number(hour, 1, 12)? % 12).saturating_add(if period.after_noon { 12 } else { 0 })
            }
            None => number(hour, 0, 23)?,
        };
        Time::new(hour, minute)
    }

    /// The hours the clock has.
    fn hours(&self) -> (u8, u8) {
        match self.period {
            Some(_) => (1, 12),
            None => (0, 23),
        }
    }

    /// Keep two digits in each field, and go on to the minutes after a whole hour.
    fn typed(&mut self, edited: &Entity<TextField>, window: &mut Window, cx: &mut Context<Self>) {
        let typed = edited.read(cx).text().to_owned();
        let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
        // ASCII only: every byte is a digit.
        let (kept, rest) = digits.split_at(digits.len().min(DIGITS));
        if kept != typed {
            edited.update(cx, |field, cx| field.set_text(kept, window, cx));
        }
        if *edited == self.hour {
            let whole = rest.len() == DIGITS;
            if whole {
                self.minute
                    .update(cx, |field, cx| field.set_text(rest, window, cx));
            }
            let (from, to) = self.hours();
            let done = kept.len() == DIGITS && number(kept, from, to).is_some();
            if done && edited.read(cx).focus_handle(cx).is_focused(window) {
                self.minute
                    .update(cx, |field, cx| field.focus_all(window, cx));
            }
        }
        self.changed(cx);
    }

    /// Mark what is out of range, once something is typed, and tell the app.
    fn changed(&mut self, cx: &mut Context<Self>) {
        let hours = self.hours();
        for (field, (from, to)) in [(&self.hour, hours), (&self.minute, (0, 59))] {
            let invalid = self.invalid.clone();
            field.update(cx, |field, cx| {
                let wrong = !field.text().is_empty() && number(field.text(), from, to).is_none();
                field.set_error(wrong.then_some(invalid), cx);
            });
        }
        cx.emit(TimeInputEvent::Changed(self.time(cx)));
        cx.notify();
    }

    fn period(&self, cx: &mut Context<Self>) -> Option<SegmentedButton> {
        let period = self.period.as_ref()?;
        let [morning, afternoon] = period.names.clone();
        let chosen = usize::from(period.after_noon);
        Some(
            SegmentedButton::new(format!("{}-period", self.id), self.label.clone())
                .segment(morning)
                .segment(afternoon)
                .selected([chosen])
                .on_select(cx.listener(|input, index, _, cx| {
                    if let Some(now) = &mut input.period {
                        now.after_noon = *index == 1;
                    }
                    input.changed(cx);
                })),
        )
    }
}

impl Render for TimeInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let period = self.period(cx);
        let field =
            |entity: &Entity<TextField>| div().flex_none().w(px(FIELD)).child(entity.clone());
        div()
            .id(ElementId::Name(self.id.clone()))
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(GAP))
            .child(
                div()
                    .text_size(rems(TEXT.0))
                    .line_height(rems(TEXT.1))
                    .text_color(colors.on_surface_variant)
                    .child(self.label.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(GAP))
                    .child(field(&self.hour))
                    .child(field(&self.minute)),
            )
            .children(period)
    }
}

#[cfg(test)]
mod tests;
