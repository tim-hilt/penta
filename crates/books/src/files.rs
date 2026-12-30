//! What the Library needs of files besides replacing them (`penta_base::files`).

use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

/// `time` in milliseconds since the Unix epoch.
pub(crate) fn millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// `result`, except that a missing file or folder (`NotFound`) is `Ok`: there
/// was nothing to do.
pub(crate) fn ignore_not_found(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_ignored_and_other_errors_are_not() {
        let missing = Err(io::Error::from(io::ErrorKind::NotFound));
        assert!(ignore_not_found(missing).is_ok());
        let denied = Err(io::Error::from(io::ErrorKind::PermissionDenied));
        assert!(ignore_not_found(denied).is_err());
    }
}
