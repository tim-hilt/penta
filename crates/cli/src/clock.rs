//! The current instant and zone, which Queries judge dates by.

use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use penta_tasks::Now;

/// Now, in the zone the machine is in. Without a readable zone, UTC.
pub(crate) fn now() -> Now {
    let unix_seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let offset = Command::new("date").arg("+%z").output().ok();
    let offset_minutes = (offset.as_ref())
        .and_then(|o| std::str::from_utf8(&o.stdout).ok())
        .and_then(offset_minutes)
        .unwrap_or(0);
    Now {
        unix_seconds,
        offset_minutes,
    }
}

/// Minutes east of UTC for `date +%z` output such as `+0530` or `-0800`.
fn offset_minutes(text: &str) -> Option<i16> {
    let text = text.trim();
    let (sign, digits) = match text.split_at_checked(1)? {
        ("+", d) => (1, d),
        ("-", d) => (-1, d),
        _ => return None,
    };
    if digits.len() != 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (hours, minutes): (i16, i16) = (digits[..2].parse().ok()?, digits[2..].parse().ok()?);
    Some(sign * (hours * 60 + minutes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_offset_of_date_dash_z() {
        assert_eq!(offset_minutes("+0530\n"), Some(330));
        assert_eq!(offset_minutes("-0800"), Some(-480));
        assert_eq!(offset_minutes("+0000"), Some(0));
        assert_eq!(offset_minutes("CEST"), None);
        assert_eq!(offset_minutes(""), None);
    }
}
