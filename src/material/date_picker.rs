// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The Material 3 date picker: a month grid.
//!
//! ```rust,ignore
//! DatePicker::new("departure", "Departure", self.month, names.clone())
//!     .selected(self.date)
//!     .today(today)
//!     .on_select(cx.listener(|this, date, _, cx| this.set_date(*date, cx)))
//!     .on_month(cx.listener(|this, month, _, cx| this.set_month(*month, cx)));
//! ```
//!
//! The app gives the names, the first day of the week and the date of today, so that the
//! Component reads no clock and writes no word. The month turns with the two arrows; a swipe
//! over the grid scrolls the page. It is drawn in the page; put it in a [`BottomSheet`] to
//! show it over one.
//!
//! [`BottomSheet`]: super::bottom_sheet::BottomSheet
//!
//! <https://m3.material.io/components/date-pickers/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`DatePickerModalTokens`].
//!
//! [`DatePickerModalTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/DatePickerModalTokens.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, Div, ElementId, Hsla, SharedString, Stateful, Window, div, prelude::*, px, rems,
    transparent_black,
};

use super::button::Button;
pub use super::calendar::{Date, Month, Weekday};
use crate::a11y;
use crate::icon::{CHEVRON, CHEVRON_LEFT, Icon};
use crate::pressable::{CONTAINER, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Width of the grid and the room beside it.
const WIDTH: f32 = 360.0;
const PADDING: f32 = 12.0;
/// Side of the circle of a day.
const DAY: f32 = 40.0;
/// Size and line of the month, of the weekdays and days, in rems.
const TITLE: (f32, f32) = (0.875, 1.25);
const TEXT: (f32, f32) = (1.0, 1.5);
/// Opacity of a day out of bounds.
const DISABLED: f32 = 0.38;

/// The words of the picker, in the app's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateNames {
    /// January to December.
    pub months: [SharedString; 12],
    /// Monday to Sunday, in full.
    pub weekdays: [SharedString; 7],
    /// Monday to Sunday, as short as the column heads.
    pub short_weekdays: [SharedString; 7],
    /// The arrow to the month before.
    pub previous_month: SharedString,
    /// The arrow to the month after.
    pub next_month: SharedString,
    /// What is said after the date of today.
    pub today: SharedString,
}

/// Words said or shown for a month or a day.
type Words<T> = Rc<dyn Fn(T) -> SharedString>;
type OnDate = Rc<dyn Fn(&Date, &mut Window, &mut App)>;
type OnMonth = Rc<dyn Fn(&Month, &mut Window, &mut App)>;

/// One month, to pick a day of.
#[derive(IntoElement)]
pub struct DatePicker {
    id: SharedString,
    label: SharedString,
    month: Month,
    names: DateNames,
    first_day: Weekday,
    selected: Option<Date>,
    today: Option<Date>,
    bounds: (Option<Date>, Option<Date>),
    title: Option<Words<Month>>,
    spoken: Option<Words<Date>>,
    on_select: Option<OnDate>,
    on_month: Option<OnMonth>,
}

impl DatePicker {
    /// `label` names the picker to screen readers and `month` is the one shown. Day `d`
    /// has the id `{id}-{d}`, the arrows `{id}-previous` and `{id}-next`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        month: Month,
        names: DateNames,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            month,
            names,
            first_day: Weekday::Monday,
            selected: None,
            today: None,
            bounds: (None, None),
            title: None,
            spoken: None,
            on_select: None,
            on_month: None,
        }
    }

    /// The day at the start of each row; Monday by default.
    pub fn first_day(mut self, day: Weekday) -> Self {
        self.first_day = day;
        self
    }

    /// The day that is picked.
    pub fn selected(mut self, date: Option<Date>) -> Self {
        self.selected = date;
        self
    }

    /// The day to outline.
    pub fn today(mut self, date: Date) -> Self {
        self.today = Some(date);
        self
    }

    /// The first and the last day that can be picked.
    pub fn bounds(mut self, first: Option<Date>, last: Option<Date>) -> Self {
        self.bounds = (first, last);
        self
    }

    /// What heads the grid; the month's name then the year by default.
    pub fn title(mut self, title: impl Fn(Month) -> SharedString + 'static) -> Self {
        self.title = Some(Rc::new(title));
        self
    }

    /// What a screen reader says for a day; weekday, day, month and year by default.
    pub fn spoken(mut self, spoken: impl Fn(Date) -> SharedString + 'static) -> Self {
        self.spoken = Some(Rc::new(spoken));
        self
    }

    /// Runs on release with the day. The app changes what is selected.
    pub fn on_select(mut self, on_select: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }

    /// Runs with the month an arrow leads to. The app changes what is shown.
    pub fn on_month(mut self, on_month: impl Fn(&Month, &mut Window, &mut App) + 'static) -> Self {
        self.on_month = Some(Rc::new(on_month));
        self
    }

    fn month_name(&self, month: u8) -> SharedString {
        let index = usize::from(month.saturating_sub(1));
        self.names.months.get(index).cloned().unwrap_or_default()
    }

    fn name_of(&self, date: Date) -> SharedString {
        let said = match &self.spoken {
            Some(spoken) => spoken(date),
            None => {
                let weekday = &self.names.weekdays[date.weekday().index()];
                let month = self.month_name(date.month().month());
                format!("{weekday} {} {month} {}", date.day(), date.month().year()).into()
            }
        };
        if self.today == Some(date) {
            format!("{said}, {}", self.names.today).into()
        } else {
            said
        }
    }

    fn part(&self, name: impl std::fmt::Display) -> ElementId {
        ElementId::Name(format!("{}-{name}", self.id).into())
    }

    fn arrow(&self, name: &str, icon: Icon, to: Option<Month>) -> Button {
        // A month with no day in bounds is not gone to, nor any without a listener.
        let to = to.filter(|_| self.on_month.is_some()).filter(|month| {
            let (first, last) = self.bounds;
            first.is_none_or(|first| *month >= first.month())
                && last.is_none_or(|last| *month <= last.month())
        });
        let button = Button::icon(self.part(name), icon).disabled(to.is_none());
        match (self.on_month.clone(), to) {
            (Some(go), Some(month)) => button.on_click(move |_, window, cx| go(&month, window, cx)),
            _ => button,
        }
    }

    fn header(&self, colors: &Colors) -> Div {
        let title = match &self.title {
            Some(title) => title(self.month),
            None => format!(
                "{} {}",
                self.month_name(self.month.month()),
                self.month.year()
            )
            .into(),
        };
        let previous = Icon::new(CHEVRON_LEFT, self.names.previous_month.clone());
        let next = Icon::new(CHEVRON, self.names.next_month.clone());
        div()
            .flex()
            .items_center()
            .child(
                a11y::text("month", title)
                    .flex_1()
                    .min_w_0()
                    .pl(px(PADDING))
                    .text_size(rems(TITLE.0))
                    .line_height(rems(TITLE.1))
                    .text_color(colors.on_surface_variant),
            )
            .child(self.arrow("previous", previous, self.month.previous()))
            .child(self.arrow("next", next, self.month.next()))
    }

    fn weekday_row(&self, colors: &Colors) -> Div {
        let first = self.first_day.index();
        let names = self.names.short_weekdays.iter().cycle().skip(first).take(7);
        div().flex().children(names.map(|name| {
            cell()
                .text_size(rems(TEXT.0))
                .line_height(rems(TEXT.1))
                .text_color(colors.on_surface)
                .child(name.clone())
        }))
    }

    fn day(&self, date: Date, colors: &Colors) -> Stateful<Div> {
        let (first, last) = self.bounds;
        let disabled =
            first.is_some_and(|first| date < first) || last.is_some_and(|last| date > last);
        let selected = self.selected == Some(date);
        let today = self.today == Some(date);
        let (fill, ink) = day_colors(selected, today, disabled, colors);
        let drawn = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .max_w(px(DAY))
            .min_h(px(CONTAINER))
            .rounded_full()
            .when_some(fill, |element, fill| element.bg(fill))
            .border_1()
            .border_color(if today && !disabled {
                colors.primary
            } else {
                transparent_black()
            })
            .text_size(rems(TEXT.0))
            .line_height(rems(TEXT.1))
            .text_color(ink)
            .when(!disabled, |element| element.child(state_layer(ink)))
            .child(date.day().to_string());
        let on_click = self.on_select.clone().map(|select| {
            Rc::new(move |_: &_, w: &mut Window, cx: &mut App| select(&date, w, cx)) as _
        });
        pressable(
            self.part(date.day()),
            Role::Button,
            self.name_of(date),
            disabled,
            colors.primary,
            on_click,
        )
        .w_full()
        // Seven targets of 48 dp fit from 360 dp of window; narrower, they shrink.
        .min_w_0()
        .aria_selected(selected)
        .child(drawn)
    }
}

/// A column of the grid that holds no day.
fn cell() -> Div {
    div().flex().flex_1().min_w_0().justify_center()
}

fn day_colors(selected: bool, today: bool, disabled: bool, c: &Colors) -> (Option<Hsla>, Hsla) {
    if disabled {
        let grey = c.on_surface.opacity(DISABLED);
        (selected.then(|| c.on_surface.opacity(0.12)), grey)
    } else if selected {
        (Some(c.primary), c.on_primary)
    } else if today {
        (None, c.primary)
    } else {
        (None, c.on_surface)
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let cells = self.month.grid(self.first_day);
        let weeks = cells.chunks(7).map(|week| {
            div().flex().children(week.iter().map(|day| {
                match day.and_then(|day| self.month.date(day)) {
                    Some(date) => cell().child(self.day(date, &colors)).into_any_element(),
                    None => cell().into_any_element(),
                }
            }))
        });
        let weeks: Vec<Div> = weeks.collect();
        let selector = self.id.clone();
        div()
            .id(ElementId::Name(self.id.clone()))
            .debug_selector(move || selector.to_string())
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .max_w(px(WIDTH))
            .px(px(PADDING))
            .child(self.header(&colors))
            .child(self.weekday_row(&colors))
            .children(weeks)
    }
}

#[cfg(test)]
mod tests;
