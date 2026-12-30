//! The Rust runtime of the web backend (ADR-0049): the one place with `unsafe`
//! code on this side. The generated glue is included next to it and only calls
//! what is public here.
//!
//! # Wire layout
//!
//! Numbers and booleans are passed to a function and given back as they are
//! (wasm numbers; `u64` and `i64` are `BigInt` in JavaScript). Every other
//! parameter is written, in the order of declaration, into one block that the
//! function gets as a pointer; what a function gives back that is not a number
//! or boolean comes in one block, which JavaScript frees with
//! `penta_web_buffer_free` exactly once. The values are laid out as the Apple
//! backend does (little-endian, packed, no padding, floats as their bits; see
//! `apple/runtime.rs`): a boolean is one byte, 0 or 1, a record its fields in
//! the order of declaration.
//!
//! A block is `u32` length of the bytes, then the bytes. JavaScript makes the
//! blocks it passes with `penta_web_buffer_alloc` and frees them after the call.

/// What is wrong with bytes that don't decode.
#[derive(Debug, PartialEq, Eq)]
pub enum Malformed {
    /// The bytes end before the value does.
    Truncated,
    /// A boolean that isn't 0 or 1.
    BadTag,
}

/// Reads values from the front of bytes; every read is checked against the end.
pub struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { rest: bytes }
    }

    /// The reader of the block at `block`, which a client passed with a call.
    /// Nothing is read after the call, so that it may be freed after it.
    pub fn of_block(block: *const u8) -> Reader<'a> {
        // SAFETY: the generated JavaScript passes a block that `penta_web_buffer_alloc`
        // made and has not freed, as the layout says; the call returns before it is freed.
        Reader::new(unsafe { block_bytes(block) })
    }

    pub fn remaining(&self) -> usize {
        self.rest.len()
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Malformed> {
        let (taken, rest) = self.rest.split_at_checked(N).ok_or(Malformed::Truncated)?;
        self.rest = rest;
        Ok(taken.try_into().expect("N bytes were taken"))
    }

    pub fn read<T: Decode>(&mut self) -> Result<T, Malformed> {
        T::decode(self)
    }

    /// The next argument, which the generated JavaScript wrote: a panic if it didn't.
    pub fn arg<T: Decode>(&mut self) -> T {
        self.read()
            .expect("the arguments are as the interface says")
    }
}

/// Collects what is written, to become a block.
#[derive(Default)]
pub struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    pub fn new() -> Writer {
        Writer::default()
    }

    pub fn write<T: Encode>(&mut self, value: &T) {
        value.encode(self);
    }

    /// The block of what was written, which the client frees.
    pub fn give(self) -> *mut u8 {
        give(&self.bytes)
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// A value that is written to the wire.
pub trait Encode {
    fn encode(&self, writer: &mut Writer);
}

/// A value that is read from the wire.
pub trait Decode: Sized {
    fn decode(reader: &mut Reader) -> Result<Self, Malformed>;
}

macro_rules! numbers {
    ($($ty:ty),*) => {$(
        impl Encode for $ty {
            fn encode(&self, writer: &mut Writer) {
                writer.bytes.extend_from_slice(&self.to_le_bytes());
            }
        }

        impl Decode for $ty {
            fn decode(reader: &mut Reader) -> Result<Self, Malformed> {
                Ok(<$ty>::from_le_bytes(reader.array()?))
            }
        }
    )*};
}

numbers!(u8, u16, u32, u64, i8, i16, i32, i64, f32, f64);

impl Encode for bool {
    fn encode(&self, writer: &mut Writer) {
        writer.bytes.push(u8::from(*self));
    }
}

impl Decode for bool {
    fn decode(reader: &mut Reader) -> Result<Self, Malformed> {
        match reader.read::<u8>()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Malformed::BadTag),
        }
    }
}

/// How many bytes the length of a block takes.
const PREFIX: usize = size_of::<u32>();

/// A block of `len` bytes for the client to write into, which it passes with a call and frees.
#[unsafe(no_mangle)]
pub extern "C" fn penta_web_buffer_alloc(len: u32) -> *mut u8 {
    let mut block = vec![0u8; PREFIX + len as usize];
    block[..PREFIX].copy_from_slice(&len.to_le_bytes());
    Box::into_raw(block.into_boxed_slice()) as *mut u8
}

/// Frees a block that was made by `penta_web_buffer_alloc` or that a function gave back; the
/// client calls it once for each.
#[unsafe(no_mangle)]
pub extern "C" fn penta_web_buffer_free(block: *mut u8) {
    // SAFETY: a block is made by `give`, as a boxed slice of the length that it starts with,
    // and the client frees it only once.
    unsafe {
        let len = PREFIX + block_bytes(block).len();
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
            block, len,
        )));
    }
}

/// The block of `bytes`, which the client frees with `penta_web_buffer_free`.
pub fn give(bytes: &[u8]) -> *mut u8 {
    let len = u32::try_from(bytes.len()).expect("a block has fewer than 2^32 bytes");
    let block = penta_web_buffer_alloc(len);
    // SAFETY: `penta_web_buffer_alloc` made room for the length and `len` bytes.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), block.add(PREFIX), bytes.len()) };
    block
}

/// The bytes of a block.
///
/// # Safety
///
/// `block` is one that was made by `penta_web_buffer_alloc` and not freed yet.
unsafe fn block_bytes<'a>(block: *const u8) -> &'a [u8] {
    // SAFETY: the block starts with its length, followed by that many bytes.
    unsafe {
        let len = u32::from_le_bytes(std::ptr::read_unaligned(block as *const [u8; PREFIX]));
        std::slice::from_raw_parts(block.add(PREFIX), len as usize)
    }
}
