//! A Task's Due date: a calendar day with an optional time of day.
//!
//! Stored as one front-matter value, `2025-06-03` or, with a Due time,
//! `2025-06-03T14:00+02:00`: the time keeps the UTC offset it was set in, so
//! it stays one moment wherever the Device is. As one value it merges as one
//! (ADR-0021), date and time together. A time without a date can't be built.

use std::fmt;

/// A calendar day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    #[test]
    fn the_api_refuses_what_parse_would() {
        assert!(!due(2025, 2, 30, None).is_valid());
        assert!(!due(2025, 6, 3, Some((25, 0, 0))).is_valid());
        assert!(due(2025, 6, 3, Some((23, 59, -720))).is_valid());
    }
}
