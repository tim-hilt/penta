//! The few system calls the crates need, declared once and safe to call
//! (ADR-0017). Apple's are declared here by hand, checked against the SDK's
//! `sys/fcntl.h`, `sys/qos.h` and `pthread/qos.h`.

use std::fs::File;
use std::io;

#[cfg(target_vendor = "apple")]
mod apple {
    use std::ffi::{c_int, c_uint};

    unsafe extern "C" {
        /// Variadic in the header: arm64 passes variadic arguments on the
        /// stack, so it must be declared so, not as a fixed `(int, int, int)`.
        pub fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
        /// Returns 0 or an errno value; it doesn't set `errno`.
        pub fn pthread_set_qos_class_self_np(class: c_uint, relative_priority: c_int) -> c_int;
    }

    /// `fsync` plus a barrier to the drive; takes no argument.
    pub const F_BARRIERFSYNC: c_int = 85;
    /// `QOS_CLASS_UTILITY`, an `unsigned int` enum.
    pub const QOS_CLASS_UTILITY: c_uint = 0x11;
}

/// Makes the bytes written to `file` reach the disk before any later write
/// does, e.g. the rename that puts it in place: a crash then leaves the old
/// file or the new one, never a torn one. Doesn't wait for the disk itself,
/// so the latest writes may be lost, which is far cheaper on Apple's
/// platforms (`F_BARRIERFSYNC` rather than `F_FULLFSYNC`). Elsewhere it is
/// `sync_data`. Fails with the system's error.
pub fn flush_ordered(file: &File) -> io::Result<()> {
    #[cfg(target_vendor = "apple")]
    {
        use std::os::fd::AsRawFd;
        barrier(file.as_raw_fd())
    }
    #[cfg(not(target_vendor = "apple"))]
    file.sync_data()
}

#[cfg(target_vendor = "apple")]
fn barrier(fd: std::ffi::c_int) -> io::Result<()> {
    // SAFETY: `fcntl` with a command that takes no further argument, on a
    // descriptor number; a bad one only makes it fail with `EBADF`.
    if unsafe { apple::fcntl(fd, apple::F_BARRIERFSYNC) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Lowers the calling thread's priority below the UI's, for work the user
/// didn't ask for. Best effort, and nothing where the system has no such
/// notion.
pub fn lower_thread_priority() {
    #[cfg(target_vendor = "apple")]
    // SAFETY: affects only the calling thread, takes values and no pointers.
    // A refusal (an errno) leaves the priority as it is, which is fine.
    unsafe {
        apple::pthread_set_qos_class_self_np(apple::QOS_CLASS_UTILITY, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[cfg(target_vendor = "apple")]
    mod apple_reads {
        use std::ffi::{c_int, c_uint, c_void};

        unsafe extern "C" {
            pub fn pthread_get_qos_class_np(
                thread: *mut c_void,
                class: *mut c_uint,
                relative_priority: *mut c_int,
            ) -> c_int;
            pub fn pthread_self() -> *mut c_void;
        }
    }

    #[test]
    fn a_file_is_flushed_after_a_write() {
        let path = std::env::temp_dir().join(format!("penta-flush-{}", std::process::id()));
        let mut file = File::create(&path).unwrap();
        file.write_all(b"durable").unwrap();
        flush_ordered(&file).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"durable");
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(target_vendor = "apple")]
    #[test]
    fn a_bad_descriptor_is_the_systems_error() {
        let error = barrier(-1).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(9)); // EBADF
    }

    #[cfg(target_vendor = "apple")]
    #[test]
    fn a_thread_runs_at_utility_priority_once_lowered() {
        let class = std::thread::spawn(|| {
            lower_thread_priority();
            let mut class = 0;
            let mut relative = 0;
            // SAFETY: the pointers are to locals; the thread is the caller's.
            let result = unsafe {
                apple_reads::pthread_get_qos_class_np(
                    apple_reads::pthread_self(),
                    &mut class,
                    &mut relative,
                )
            };
            assert_eq!(result, 0);
            class
        })
        .join()
        .unwrap();
        assert_eq!(class, apple::QOS_CLASS_UTILITY);
    }
}
