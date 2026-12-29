// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The little of the Gregorian calendar a month grid needs: years 1 to 9999.

/// The first and the last year.
const YEARS: std::ops::RangeInclusive<i32> = 1..=9999;

/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "the days of the week")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// The seven days, Monday first.
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// 0 for Monday to 6 for Sunday: its place in names listed from Monday.
    pub fn index(self) -> usize {
        match self {
            Self::Monday => 0,
            Self::Tuesday => 1,
            Self::Wednesday => 2,
            Self::Thursday => 3,
            Self::Friday => 4,
            Self::Saturday => 5,
            Self::Sunday => 6,
        }
    }
}

/// A month of a year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month {
    year: i32,
    month: u8,
}

/// A day. Dates compare in time order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    month: Month,
    day: u8,
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

impl Month {
    /// `None` outside years 1 to 9999 and months 1 to 12.
    pub fn new(year: i32, month: u8) -> Option<Self> {
        (YEARS.contains(&year) && (1..=12).contains(&month)).then_some(Self { year, month })
    }

    /// The year.
    pub fn year(self) -> i32 {
        self.year
    }

    /// 1 for January to 12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// How many days it has.
    pub fn days(self) -> u8 {
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 if is_leap(self.year) => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// The month before, unless this is the first one.
    pub fn previous(self) -> Option<Self> {
        match self.month {
            1 => Self::new(self.year.saturating_sub(1), 12),
            month => Self::new(self.year, month.saturating_sub(1)),
        }
    }

    /// The month after, unless this is the last one.
    pub fn next(self) -> Option<Self> {
        match self.month {
            12 => Self::new(self.year.saturating_add(1), 1),
            month => Self::new(self.year, month.saturating_add(1)),
        }
    }

    /// Day `day` of this month, if it has one.
    pub fn date(self, day: u8) -> Option<Date> {
        (1..=self.days())
            .contains(&day)
            .then_some(Date { month: self, day })
    }

    /// The days in rows of a week that starts on `first_day`: `None` where the row has no
    /// day of this month. The length is a multiple of 7.
    pub fn grid(self, first_day: Weekday) -> Vec<Option<u8>> {
        let before = self
            .date(1)
            .map_or(0, |first| first.weekday().index())
            .saturating_add(7)
            .saturating_sub(first_day.index())
            % 7;
        let mut cells: Vec<Option<u8>> = std::iter::repeat_n(None, before)
            .chain((1..=self.days()).map(Some))
            .collect();
        cells.resize(cells.len().div_ceil(7).saturating_mul(7), None);
        cells
    }
}

impl Date {
    /// `None` when there is no such day.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        Month::new(year, month)?.date(day)
    }

    /// The month it is in.
    pub fn month(self) -> Month {
        self.month
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u8 {
        self.day
    }

    /// Sakamoto's method.
    #[expect(clippy::arithmetic_side_effects, reason = "years are within 1 to 9999")]
    pub fn weekday(self) -> Weekday {
        const SHIFT: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let month = self.month.month;
        let year = self.month.year - i32::from(month < 3);
        let shift = SHIFT.get(usize::from(month.saturating_sub(1))).copied();
        let sum = year + year / 4 - year / 100 + year / 400 + shift.unwrap_or(0);
        // The sum counts from Sunday.
        let from_monday = (sum + i32::from(self.day) + 6).rem_euclid(7);
        let index = usize::try_from(from_monday).unwrap_or(0);
        Weekday::ALL.get(index).copied().unwrap_or(Weekday::Monday)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weekday(year: i32, month: u8, day: u8) -> Weekday {
        Date::new(year, month, day).unwrap().weekday()
    }

    #[test]
    fn leap_years_follow_the_three_rules() {
        let february = |year| Month::new(year, 2).unwrap().days();
        assert_eq!(february(2024), 29);
        assert_eq!(february(2026), 28);
        assert_eq!(february(1900), 28);
        assert_eq!(february(2000), 29);
        assert!(Date::new(2026, 2, 29).is_none());
        assert!(Date::new(2026, 13, 1).is_none());
        assert!(Date::new(0, 1, 1).is_none());
    }

    #[test]
    fn weekdays_of_known_dates() {
        assert_eq!(weekday(1, 1, 1), Weekday::Monday);
        assert_eq!(weekday(1970, 1, 1), Weekday::Thursday);
        assert_eq!(weekday(2000, 2, 29), Weekday::Tuesday);
        assert_eq!(weekday(2026, 12, 29), Weekday::Tuesday);
        assert_eq!(weekday(9999, 12, 31), Weekday::Friday);
    }

    #[test]
    fn the_grid_starts_on_the_first_day_of_the_week() {
        // 1 February 2026 is a Sunday.
        let month = Month::new(2026, 2).unwrap();
        let monday = month.grid(Weekday::Monday);
        assert_eq!(monday[..7], [None, None, None, None, None, None, Some(1)]);
        assert_eq!(monday.len(), 35);
        let sunday = month.grid(Weekday::Sunday);
        assert_eq!(sunday[0], Some(1));
        assert_eq!(sunday.len(), 28);
        assert_eq!(month.grid(Weekday::Saturday)[1], Some(1));
    }

    #[test]
    fn months_follow_each_other_across_years() {
        let december = Month::new(2026, 12).unwrap();
        assert_eq!(december.next(), Month::new(2027, 1));
        assert_eq!(Month::new(2027, 1).unwrap().previous(), Some(december));
        assert_eq!(Month::new(1, 1).unwrap().previous(), None);
        assert_eq!(Month::new(9999, 12).unwrap().next(), None);
    }
}
