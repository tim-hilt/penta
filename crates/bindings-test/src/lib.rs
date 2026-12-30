//! The Rust side of the generator's test interface (`interface/*.bind`): types
//! that cover every kind of value, and functions that give back what they get
//! or fail as told. Allocations are counted, so that the tests can tell that
//! nothing leaks.

pub mod bench;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

uniffi::setup_scaffolding!("pentaBench");

mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated.rs"));
}

/// The system's allocator, counting what is alive.
struct Counting;

static ALIVE: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALIVE.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        ALIVE.fetch_sub(1, Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

pub fn live_allocations() -> u64 {
    ALIVE.load(Ordering::Relaxed)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scalars {
    pub flag: bool,
    pub tiny: u8,
    pub small: u16,
    pub medium: u32,
    pub large: u64,
    pub signed_tiny: i8,
    pub signed_small: i16,
    pub signed_medium: i32,
    pub signed_large: i64,
    pub narrow: f32,
    pub wide: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unit {}

#[derive(Clone, Debug, PartialEq)]
pub struct Inner {
    pub name: String,
    pub data: Vec<u8>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outer {
    pub id: u64,
    pub inner: Inner,
    pub maybe: Option<Inner>,
    pub items: Vec<Option<Inner>>,
    pub shape: Shape,
    pub shapes: Vec<Shape>,
    pub matrix: Vec<Vec<u32>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Optionals {
    pub flag: Option<bool>,
    pub tiny: Option<u8>,
    pub small: Option<u16>,
    pub medium: Option<u32>,
    pub large: Option<u64>,
    pub signed_tiny: Option<i8>,
    pub signed_small: Option<i16>,
    pub signed_medium: Option<i32>,
    pub signed_large: Option<i64>,
    pub narrow: Option<f32>,
    pub wide: Option<f64>,
    pub text: Option<String>,
    pub data: Option<Vec<u8>>,
    pub inner: Option<Inner>,
    pub shape: Option<Shape>,
    pub list: Option<Vec<String>>,
    pub twice: Option<Option<u8>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Empty,
    Circle {
        radius: f64,
    },
    Labeled {
        label: String,
        tags: Vec<Option<String>>,
    },
    Group {
        members: Vec<Shape>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    NotFound,
    Invalid { message: String, code: i32 },
    Nested { inner: Option<Inner> },
}

pub fn echo<T>(value: T) -> T {
    value
}

pub fn echo_str(value: &str) -> String {
    value.to_owned()
}

pub fn echo_slice(value: &[u8]) -> Vec<u8> {
    value.to_vec()
}

pub fn echo_strs(value: Vec<&str>) -> Vec<String> {
    value.into_iter().map(str::to_owned).collect()
}

pub fn echo_optional_str(value: Option<&str>) -> Option<String> {
    value.map(str::to_owned)
}

#[allow(clippy::type_complexity)]
pub fn echo_nested(value: Vec<Option<Vec<Option<&str>>>>) -> Vec<Option<Vec<Option<String>>>> {
    let own = |list: Vec<Option<&str>>| list.into_iter().map(|s| s.map(str::to_owned)).collect();
    value.into_iter().map(|list| list.map(own)).collect()
}

pub fn mixed(a: u8, text: &str, b: i64, data: &[u8], c: bool) -> String {
    format!("{a} {text} {b} {} {c}", data.len())
}

pub fn nothing() {}

pub fn fail_unless(ok: bool, message: &str) -> Result<String, Failure> {
    if ok {
        Ok(message.to_owned())
    } else {
        Err(Failure::Invalid {
            message: message.to_owned(),
            code: 3,
        })
    }
}

pub fn fail_with(which: u8) -> Result<(), Failure> {
    match which {
        0 => Err(Failure::NotFound),
        1 => Err(Failure::Invalid {
            message: "invalid ✗".to_owned(),
            code: -1,
        }),
        2 => Err(Failure::Nested {
            inner: Some(Inner {
                name: "n".to_owned(),
                data: vec![1, 2, 3],
                tags: vec!["t".to_owned()],
            }),
        }),
        _ => Ok(()),
    }
}

pub fn fail_number(ok: bool) -> Result<u32, Failure> {
    if ok { Ok(7) } else { Err(Failure::NotFound) }
}

#[cfg(test)]
mod tests {
    use super::generated::*;
    use super::*;
    use runtime::{Buffer, Decode, Reader, Writer};

    fn args<T: runtime::Encode>(value: &T) -> Vec<u8> {
        let mut writer = Writer::new();
        value.encode(&mut writer);
        writer.finish().into_bytes()
    }

    fn read<T: for<'a> Decode<'a>>(buffer: Buffer) -> T {
        T::decode(&mut Reader::new(&buffer.into_bytes())).unwrap()
    }

    #[test]
    fn a_function_reads_its_arguments_and_writes_its_result() {
        let inner = Inner {
            name: "é".to_owned(),
            data: vec![1],
            tags: vec![],
        };
        let wire = args(&inner);
        let buffer = penta_echo_inner(wire.as_ptr(), wire.len() as u64);
        assert_eq!(read::<Inner>(buffer), inner);
    }

    #[test]
    fn text_and_bytes_are_the_whole_buffer() {
        let wire = args(&"x".to_owned());
        let buffer = penta_echo_string(wire.as_ptr(), wire.len() as u64);
        assert_eq!(buffer.into_bytes(), b"x");
        let wire = args(&vec![1u8, 2]);
        let buffer = penta_echo_bytes(wire.as_ptr(), wire.len() as u64);
        assert_eq!(buffer.into_bytes(), [1, 2]);
    }

    #[test]
    fn an_error_is_written_after_a_one() {
        let bytes = penta_fail_number(false).into_bytes();
        assert_eq!(bytes[0], 1);
        let mut reader = Reader::new(&bytes[1..]);
        assert_eq!(Failure::decode(&mut reader), Ok(Failure::NotFound));
    }

    #[test]
    fn a_result_is_written_after_a_zero() {
        let bytes = penta_fail_number(true).into_bytes();
        assert_eq!(bytes, [0, 7, 0, 0, 0]);
    }
}
