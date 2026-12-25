//! A Task's Due date: a calendar day with an optional time of day.
//!
//! Stored as one front-matter value, `2025-06-03` or, with a Due time,
//! `2025-06-03T14:00+02:00`: the time keeps the UTC offset it was set in, so
//! it stays one moment wherever the Device is. As one value it merges as one
//! (ADR-0021), date and time together. A time without a date can't be built.

use std::fmt;

/// A calendar day; days compare by the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: u16,
    /// 1 to 12.
    pub month: u8,
    pub day: u8,
}

/// A time of day, with the UTC offset it was set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeOfDay {
    /// 0 to 23.
    pub hour: u8,
    /// 0 to 59.
    pub minute: u8,
    /// Minutes east of UTC: +120 for Berlin in summer.
    pub offset_minutes: i16,
}

/// The day a Task is due, and the time of day if it has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Due {
    pub date: Day,
    pub time: Option<TimeOfDay>,
}

/// How a Due date reads in a row, for the client to word in its language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueLabel {
    pub name: DayName,
    /// The day it falls on in the client's zone.
    pub day: Day,
    /// The Due time in the client's zone, as `14:00`.
    pub time: Option<String>,
    pub urgency: Urgency,
}

/// What a day is called, seen from today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayName {
    Today,
    Tomorrow,
    /// Within the week ahead: its weekday says which one it is.
    Weekday,
    /// Any other: its day and month.
    Date,
}

/// How pressing a Due date is; colours it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Urgency {
    Overdue,
    Today,
    Later,
}

/// The current instant and the zone the client is in, which every date rule
/// is judged by: the core never reads the clock for these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    /// Seconds since 1970-01-01T00:00:00Z.
    pub unix_seconds: i64,
    /// Minutes east of UTC at that instant: +120 for Berlin in summer.
    pub offset_minutes: i16,
}

impl Now {
    /// The calendar day it is in the client's zone.
    pub fn today(&self) -> Day {
        day_at(self.unix_seconds, self.offset_minutes)
    }
}

/// A fixed instant for tests, 2025-06-03T10:00:00Z, in UTC.
#[cfg(test)]
pub(crate) const NOW: Now = Now {
    unix_seconds: 1_748_944_800,
    offset_minutes: 0,
};

const SECONDS_PER_DAY: i64 = 86_400;

/// The calendar day of the instant `unix_seconds` in a zone `offset_minutes`
/// east of UTC.
fn day_at(unix_seconds: i64, offset_minutes: i16) -> Day {
    let local = unix_seconds + i64::from(offset_minutes) * 60;
    Day::from_epoch_days(local.div_euclid(SECONDS_PER_DAY))
}

/// The instant, in seconds since 1970-01-01T00:00:00Z, that is `hour:minute`
/// on `date` in a zone `offset_minutes` east of UTC.
pub(crate) fn instant(date: Day, hour: u8, minute: u8, offset_minutes: i16) -> i64 {
    date.epoch_days() * SECONDS_PER_DAY + i64::from(hour) * 3600 + i64::from(minute) * 60
        - i64::from(offset_minutes) * 60
}

impl Day {
    /// The day `days` after day 0 (1970-01-01), by the civil-calendar
    /// algorithm of Howard Hinnant's `civil_from_days`.
    fn from_epoch_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let day_of_era = z.rem_euclid(146_097);
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self {
            year: u16::try_from(year).unwrap_or(u16::MAX),
            month: u8::try_from(month).unwrap_or(1),
            day: u8::try_from(day).unwrap_or(1),
        }
    }

    /// Days since 1970-01-01, the inverse of `from_epoch_days`.
    pub fn epoch_days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year.rem_euclid(400);
        let shifted_month = (i64::from(self.month) + 9) % 12;
        let day_of_year = (153 * shifted_month + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// The day after this one.
    #[must_use]
    pub fn next(self) -> Self {
        self.plus_days(1)
    }

    /// The day `days` later.
    #[must_use]
    pub(crate) fn plus_days(self, days: i64) -> Self {
        Self::from_epoch_days(self.epoch_days() + days)
    }

    /// The day of the week, Monday being 0 (1970-01-01 was a Thursday).
    pub(crate) fn weekday(self) -> u8 {
        (self.epoch_days() + 3).rem_euclid(7) as u8
    }
}

/// Offsets of real zones stay within ±14 hours.
const MAX_OFFSET: i16 = 14 * 60;

impl Due {
    /// Whether the day exists and the time, if any, is a time of day.
    pub fn is_valid(&self) -> bool {
        let Day { year, month, day } = self.date;
        let in_month = (1..=12).contains(&month) && (1..=days_in(year, month)).contains(&day);
        let on_clock =
            |c: &TimeOfDay| c.hour < 24 && c.minute < 60 && c.offset_minutes.abs() <= MAX_OFFSET;
        year <= 9999 && in_month && self.time.as_ref().is_none_or(on_clock)
    }

    /// The calendar day it falls on in a zone `offset_minutes` east of UTC: a
    /// date alone is the same day everywhere, a Due time is the day of that
    /// moment there (14:00 in Berlin is the same day in Tokyo, 23:30 the next).
    pub fn day_in(&self, offset_minutes: i16) -> Day {
        let Some(time) = self.time else {
            return self.date;
        };
        let at = instant(self.date, time.hour, time.minute, time.offset_minutes);
        day_at(at, offset_minutes)
    }

    /// How it reads in a row at `now`. A Due time already past is overdue, a
    /// date alone only once its day is. `offset_minutes` is the client's zone on
    /// the Due date, which differs from the one at `now` across a
    /// daylight-saving change.
    pub fn label(&self, now: Now, offset_minutes: i16) -> DueLabel {
        let at = (self.time).map(|t| instant(self.date, t.hour, t.minute, t.offset_minutes));
        let day = self.day_in(offset_minutes);
        let ahead = day.epoch_days() - now.today().epoch_days();
        DueLabel {
            name: match ahead {
                0 => DayName::Today,
                1 => DayName::Tomorrow,
                2..=6 => DayName::Weekday,
                _ => DayName::Date,
            },
            day,
            time: at.map(|at| {
                let local = at + i64::from(offset_minutes) * 60;
                let minutes = local.rem_euclid(SECONDS_PER_DAY) / 60;
                format!("{:02}:{:02}", minutes / 60, minutes % 60)
            }),
            urgency: if ahead < 0 || at.is_some_and(|at| at < now.unix_seconds) {
                Urgency::Overdue
            } else if ahead == 0 {
                Urgency::Today
            } else {
                Urgency::Later
            },
        }
    }

    /// The Due date a front-matter value holds; none if it is no valid one.
    pub fn parse(text: &str) -> Option<Self> {
        let (day, time) = match text.split_once('T') {
            Some((day, time)) => (day, Some(time)),
            None => (text, None),
        };
        let mut parts = day.split('-');
        let (year, month, d) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || [year.len(), month.len(), d.len()] != [4, 2, 2] {
            return None;
        }
        let date = Day {
            year: number(year)?,
            month: number(month)?,
            day: number(d)?,
        };
        let time = match time {
            Some(time) => Some(clock(time)?),
            None => None,
        };
        Some(Self { date, time }).filter(Self::is_valid)
    }
}

impl fmt::Display for Due {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Day { year, month, day } = self.date;
        write!(f, "{year:04}-{month:02}-{day:02}")?;
        if let Some(TimeOfDay {
            hour,
            minute,
            offset_minutes: o,
        }) = self.time
        {
            let sign = if o < 0 { '-' } else { '+' };
            let o = o.abs();
            write!(f, "T{hour:02}:{minute:02}{sign}{:02}:{:02}", o / 60, o % 60)?;
        }
        Ok(())
    }
}

fn days_in(year: u16, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Digits only: `str::parse` would take a leading `+`.
fn number<T: std::str::FromStr>(digits: &str) -> Option<T> {
    digits
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| digits.parse().ok())?
}

/// `14:00+02:00`, `14:00-05:00` or `14:00Z`.
fn clock(text: &str) -> Option<TimeOfDay> {
    let (time, offset) = text.split_at(text.find(['+', '-', 'Z'])?);
    let (hour, minute) = time.split_once(':')?;
    let offset_minutes = if offset == "Z" {
        0
    } else {
        let (hours, minutes) = offset[1..].split_once(':')?;
        let magnitude = i16::from(number::<u8>(hours)?) * 60 + i16::from(number::<u8>(minutes)?);
        if offset.starts_with('-') {
            -magnitude
        } else {
            magnitude
        }
    };
    Some(TimeOfDay {
        hour: number(hour)?,
        minute: number(minute)?,
        offset_minutes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn due(year: u16, month: u8, day: u8, time: Option<(u8, u8, i16)>) -> Due {
        Due {
            date: Day { year, month, day },
            time: time.map(|(hour, minute, offset_minutes)| TimeOfDay {
                hour,
                minute,
                offset_minutes,
            }),
        }
    }

    /// The label in Berlin on Tuesday 2025-06-03 at 10:00.
    fn label(text: &str) -> (DayName, Option<String>, Urgency) {
        let now = Now {
            unix_seconds: instant(Due::parse("2025-06-03").unwrap().date, 10, 0, 120),
            offset_minutes: 120,
        };
        let label = Due::parse(text).unwrap().label(now, 120);
        (label.name, label.time, label.urgency)
    }

    #[test]
    fn a_label_names_near_days_and_gives_the_others_as_dates() {
        for (text, name, urgency) in [
            ("2025-06-02", DayName::Date, Urgency::Overdue),
            ("2025-06-03", DayName::Today, Urgency::Today),
            ("2025-06-04", DayName::Tomorrow, Urgency::Later),
            ("2025-06-05", DayName::Weekday, Urgency::Later),
            ("2025-06-09", DayName::Weekday, Urgency::Later),
            ("2025-06-10", DayName::Date, Urgency::Later),
        ] {
            assert_eq!(label(text), (name, None, urgency), "{text}");
        }
    }

    #[test]
    fn a_due_time_is_overdue_once_past_and_shows_in_the_clients_zone() {
        let at = |time: &str| Some(time.to_owned());
        assert_eq!(
            label("2025-06-03T09:59+02:00"),
            (DayName::Today, at("09:59"), Urgency::Overdue)
        );
        assert_eq!(
            label("2025-06-03T10:00+02:00"),
            (DayName::Today, at("10:00"), Urgency::Today)
        );
        // 23:30 in New York is the next morning in Berlin.
        assert_eq!(
            label("2025-06-03T23:30-04:00"),
            (DayName::Tomorrow, at("05:30"), Urgency::Later)
        );
    }

    #[test]
    fn a_label_across_a_daylight_saving_change_takes_the_offset_of_the_due_date() {
        // Friday in summer time; due on Monday in winter time.
        let now = Now {
            unix_seconds: instant(Due::parse("2025-10-24").unwrap().date, 12, 0, 120),
            offset_minutes: 120,
        };
        let label = (Due::parse("2025-10-27T14:00+01:00").unwrap()).label(now, 60);
        assert_eq!(label.time.as_deref(), Some("14:00"));
        assert_eq!(label.name, DayName::Weekday);
    }

    #[test]
    fn a_date_and_a_time_with_its_offset_round_trip() {
        for (text, expected) in [
            ("2025-06-03", due(2025, 6, 3, None)),
            (
                "2025-06-03T14:00+02:00",
                due(2025, 6, 3, Some((14, 0, 120))),
            ),
            (
                "2025-06-03T08:05-05:30",
                due(2025, 6, 3, Some((8, 5, -330))),
            ),
        ] {
            assert_eq!(Due::parse(text), Some(expected), "{text}");
            assert_eq!(expected.to_string(), text);
        }
        assert_eq!(
            Due::parse("2025-06-03T14:00Z"),
            Some(due(2025, 6, 3, Some((14, 0, 0))))
        );
    }

    #[test]
    fn what_is_no_day_or_no_time_is_refused() {
        for text in [
            "",
            "T14:00+02:00",
            "2025-06-03T",
            "2025-13-01",
            "2025-02-29",
            "2025-04-31",
            "2025-6-3",
            "2025-06-03T24:00+00:00",
            "2025-06-03T14:60+00:00",
            "2025-06-03T14:00",
            "2025-06-03T14:00+15:00",
            "+025-06-03",
            "2025-06-03 ",
        ] {
            assert_eq!(Due::parse(text), None, "{text:?}");
        }
        assert!(Due::parse("2024-02-29").is_some());
        assert!(Due::parse("2000-02-29").is_some());
        assert_eq!(Due::parse("1900-02-29"), None);
    }

    fn day(year: u16, month: u8, day: u8) -> Day {
        Day { year, month, day }
    }

    #[test]
    fn now_says_the_day_in_its_zone() {
        // 2025-06-03T22:30:00Z
        let at = |offset_minutes| Now {
            unix_seconds: 1_748_989_800,
            offset_minutes,
        };
        assert_eq!(at(0).today(), day(2025, 6, 3));
        assert_eq!(at(120).today(), day(2025, 6, 4));
        assert_eq!(at(-300).today(), day(2025, 6, 3));
    }

    #[test]
    fn the_day_after_crosses_months_years_and_leap_days() {
        for (from, to) in [
            (day(2025, 6, 3), day(2025, 6, 4)),
            (day(2025, 6, 30), day(2025, 7, 1)),
            (day(2025, 12, 31), day(2026, 1, 1)),
            (day(2024, 2, 28), day(2024, 2, 29)),
            (day(2024, 2, 29), day(2024, 3, 1)),
            (day(2025, 2, 28), day(2025, 3, 1)),
        ] {
            assert_eq!(from.next(), to);
        }
    }

    #[test]
    fn a_date_alone_is_one_day_everywhere_and_a_time_moves_with_the_zone() {
        let alone = due(2025, 6, 3, None);
        assert_eq!(alone.day_in(-720), day(2025, 6, 3));
        assert_eq!(alone.day_in(840), day(2025, 6, 3));
        // 23:30 in Berlin (+02:00) is 06:30 the next day in Tokyo (+09:00).
        let late = due(2025, 6, 3, Some((23, 30, 120)));
        assert_eq!(late.day_in(120), day(2025, 6, 3));
        assert_eq!(late.day_in(540), day(2025, 6, 4));
        assert_eq!(late.day_in(-300), day(2025, 6, 3));
        // 00:30 in Berlin is the day before in New York.
        let early = due(2025, 6, 3, Some((0, 30, 120)));
        assert_eq!(early.day_in(-240), day(2025, 6, 2));
    }

    #[test]
    fn the_api_refuses_what_parse_would() {
        assert!(!due(2025, 2, 30, None).is_valid());
        assert!(!due(2025, 6, 3, Some((25, 0, 0))).is_valid());
        assert!(due(2025, 6, 3, Some((23, 59, -720))).is_valid());
    }
}
