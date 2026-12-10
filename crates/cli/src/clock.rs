//! The current instant and zone, which Queries judge dates by.

use std::time::{SystemTime, UNIX_EPOCH};

use penta_tasks::Now;

/// Now, in the machine's zone (`TZ`, else the system's). UTC where the zone
/// can't be read.
pub(crate) fn now() -> Now {
    let unix_seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    Now {
        unix_seconds,
        offset_minutes: offset_minutes(unix_seconds).unwrap_or(0),
    }
}

/// Minutes east of UTC at `unix_seconds` in the machine's zone, by the C
/// library's `localtime_r`.
#[cfg(all(unix, target_pointer_width = "64"))]
fn offset_minutes(unix_seconds: i64) -> Option<i16> {
    use std::ffi::{c_char, c_int, c_long};

    /// `struct tm` as macOS, glibc and musl lay it out.
    #[repr(C)]
    struct Tm {
        _fields: [c_int; 9],
        gmtoff: c_long,
        _zone: *const c_char,
    }

    unsafe extern "C" {
        fn tzset();
        fn localtime_r(time: *const i64, tm: *mut Tm) -> *mut Tm;
    }

    let mut tm = Tm {
        _fields: [0; 9],
        gmtoff: 0,
        _zone: std::ptr::null(),
    };
    // SAFETY: `time_t` is 64 bits on these targets, and `tm` is a whole
    // `struct tm` for `localtime_r` to fill.
    let filled = unsafe {
        tzset();
        !localtime_r(&unix_seconds, &mut tm).is_null()
    };
    filled.then(|| i16::try_from(tm.gmtoff / 60).ok())?
}

#[cfg(not(all(unix, target_pointer_width = "64")))]
fn offset_minutes(_: i64) -> Option<i16> {
    None
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn the_offset_is_the_one_date_reports() {
        let now = now();
        let date = std::process::Command::new("date")
            .arg("+%z")
            .output()
            .unwrap();
        let text = String::from_utf8(date.stdout).unwrap();
        let (sign, digits) = text.trim().split_at(1);
        let minutes: i16 =
            digits[..2].parse::<i16>().unwrap() * 60 + digits[2..].parse::<i16>().unwrap();
        let expected = if sign == "-" { -minutes } else { minutes };
        assert_eq!(now.offset_minutes, expected);
    }
}
