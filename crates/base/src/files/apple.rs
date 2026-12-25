//! Listing a folder with its files' stamps in few system calls: Apple's
//! `getattrlistbulk` gives them for hundreds of files at once, where a `stat`
//! per file takes most of the time a store needs to see that nothing changed.

use super::{Listed, Stamp};
use std::ffi::{c_int, c_void};
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;

/// `struct attrlist` of `sys/attr.h`: which attributes to give.
#[repr(C)]
struct AttrList {
    bitmap_count: u16,
    reserved: u16,
    common: u32,
    volume: u32,
    directory: u32,
    file: u32,
    fork: u32,
}

unsafe extern "C" {
    fn getattrlistbulk(
        directory: c_int,
        wanted: *const AttrList,
        buffer: *mut c_void,
        size: usize,
        options: u64,
    ) -> c_int;
}

const ATTR_BIT_MAP_COUNT: u16 = 5;
const ATTR_CMN_NAME: u32 = 0x0000_0001;
const ATTR_CMN_OBJTYPE: u32 = 0x0000_0008;
const ATTR_CMN_MODTIME: u32 = 0x0000_0400;
const ATTR_CMN_RETURNED_ATTRS: u32 = 0x8000_0000;
const ATTR_FILE_DATALENGTH: u32 = 0x0000_0200;
/// Every wanted attribute has its place in an entry, even one a file lacks.
const FSOPT_PACK_INVAL_ATTRS: u64 = 0x0000_0008;
/// `enum vtype`: a regular file.
const VREG: u32 = 1;

static WANTED: AttrList = AttrList {
    bitmap_count: ATTR_BIT_MAP_COUNT,
    reserved: 0,
    // The kernel refuses to list without the first.
    common: ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME | ATTR_CMN_OBJTYPE | ATTR_CMN_MODTIME,
    volume: 0,
    directory: 0,
    file: ATTR_FILE_DATALENGTH,
    fork: 0,
};

/// Room for some 300 entries.
const BUFFER: usize = 32 * 1024;

/// The files directly in `folder`. Fails where the file system can't tell, or
/// answers in a form that isn't expected.
pub(super) fn list(folder: &Path) -> io::Result<Vec<Listed>> {
    let folder = File::open(folder)?;
    // Of `u64`, as the kernel wants the buffer aligned.
    let mut buffer = vec![0_u64; BUFFER / size_of::<u64>()];
    let mut listed = Vec::new();
    loop {
        // SAFETY: the descriptor is open, `WANTED` is a static, and the kernel
        // writes at most `BUFFER` bytes, all of which `buffer` owns.
        let count = unsafe {
            getattrlistbulk(
                folder.as_raw_fd(),
                &raw const WANTED,
                buffer.as_mut_ptr().cast(),
                BUFFER,
                FSOPT_PACK_INVAL_ATTRS,
            )
        };
        match count {
            0 => return Ok(listed),
            ..0 => return Err(io::Error::last_os_error()),
            _ => {}
        }
        // SAFETY: the same allocation, whose every byte is initialized.
        let mut entries =
            unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), BUFFER) };
        for _ in 0..count {
            let (entry, rest) = split_entry(entries).ok_or(io::ErrorKind::InvalidData)?;
            listed.extend(file_of(entry).ok_or(io::ErrorKind::InvalidData)?);
            entries = rest;
        }
    }
}

/// The first of `entries`, which starts with its length, and those after it.
fn split_entry(entries: &[u8]) -> Option<(&[u8], &[u8])> {
    let length = u32::from_ne_bytes(*entries.first_chunk()?);
    entries.split_at_checked(length as usize)
}

/// The file `entry` describes; the inner `None` for anything but a regular
/// file, and for one whose name or stamp can't be had. In an entry come, 4-byte
/// aligned: its length (`u32`), which attributes are valid (5 `u32`), where the
/// name is (offset from this field, length with its NUL), the type (`u32`), the
/// modification time (seconds, nanoseconds) and the size.
fn file_of(entry: &[u8]) -> Option<Option<Listed>> {
    const NAME: usize = 24;
    let u32_at = |at: usize| Some(u32::from_ne_bytes(*entry.get(at..)?.first_chunk()?));
    let i64_at = |at: usize| Some(i64::from_ne_bytes(*entry.get(at..)?.first_chunk()?));
    let (valid_common, valid_file) = (u32_at(4)?, u32_at(16)?);
    let start = NAME.checked_add(u32_at(NAME)? as usize)?;
    let end = start.checked_add((u32_at(NAME + 4)? as usize).checked_sub(1)?)?;
    let name = entry.get(start..end)?;
    let (kind, seconds, nanos, size) = (u32_at(32)?, i64_at(36)?, i64_at(44)?, i64_at(52)?);

    let wanted = WANTED.common & !ATTR_CMN_RETURNED_ATTRS;
    if kind != VREG || valid_common & wanted != wanted || valid_file & WANTED.file == 0 {
        return Some(None);
    }
    let stamp = || -> Option<Stamp> {
        let seconds = u128::try_from(seconds).ok()?;
        let nanos = u128::try_from(nanos).ok()?;
        Some((seconds * 1_000_000_000 + nanos, u64::try_from(size).ok()?))
    };
    Some((|| {
        Some(Listed {
            name: std::str::from_utf8(name).ok()?.to_owned(),
            stamp: stamp()?,
        })
    })())
}
