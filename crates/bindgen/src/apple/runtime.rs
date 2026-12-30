//! The Rust runtime of the Apple backend (ADR-0049): the one place with `unsafe`
//! code on this side. The generated glue is included next to it and only
//! calls what is public here.
//!
//! # Wire layout
//!
//! Numbers and booleans are passed to a function as they are. Every other
//! parameter is written, in the order of declaration, into one buffer that the
//! function gets as pointer and length. What a function gives back that is not
//! a number or boolean, or that may fail, comes in one [`Buffer`], which the
//! client frees with `penta_buffer_free` exactly once. A function that may fail
//! starts its buffer with a byte: 0 and the value, or 1 and the error.
//!
//! Everything is little-endian and packed, with no padding:
//!
//! | Type | Layout |
//! | --- | --- |
//! | `bool` | one byte, 0 or 1 |
//! | integers, `f32`, `f64` | their width; floats as their bits, so that NaN stays what it was |
//! | `string` | `u32` length in bytes, UTF-8; as the whole of what a function gives back, just the UTF-8 |
//! | `bytes`, `[T]` | `u32` count, the bytes or the elements; as the whole of what a function gives back, just the bytes of `bytes` |
//! | `T?` | one byte, 0 (nothing) or 1, then the value |
//! | record | its fields in the order of declaration |
//! | enum, error | `u32` index of the variant in the order of declaration, then its fields |
//!
//! | object | `u64` handle |
//!
//! The functions of the core get `string` and `bytes` parameters borrowed from
//! the buffer, also in optionals and lists, so that long ones are not copied.
//!
//! # Objects
//!
//! An object is an `Arc<T>` of the core, which Swift holds as a handle: the
//! address of the `Arc`'s value, counted as one reference. An object that
//! crosses to Swift, as a result, in a field or in a list, is a new reference
//! (the `Arc` is cloned), which Swift gives up with the object's release
//! function, from `deinit`, exactly once. An object that Swift passes is
//! cloned by the core if it keeps it. A method works on the object as it is,
//! without counting. Swift keeps every object it passed, and the one a method
//! is called on, alive until the call returns, so that no reference can go in
//! the meantime; this is the only promise that the memory safety of a handle
//! rests on, along with the handle being one the core gave.

use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::slice;
use std::sync::Arc;

/// A buffer of bytes that crosses the boundary: what a `Vec<u8>` is made of.
#[repr(C)]
pub struct Buffer {
    ptr: *mut u8,
    len: u64,
    cap: u64,
}

impl Buffer {
    /// A buffer of the bytes, which are not copied.
    pub fn of(mut bytes: Vec<u8>) -> Buffer {
        let buffer = Buffer {
            ptr: bytes.as_mut_ptr(),
            len: bytes.len() as u64,
            cap: bytes.capacity() as u64,
        };
        std::mem::forget(bytes);
        buffer
    }

    /// The bytes, which are freed with the buffer.
    pub fn into_bytes(self) -> Vec<u8> {
        // SAFETY: a buffer is only made by `of`, from a `Vec`, and is taken by
        // value here, so that it is turned back into one only once.
        unsafe { Vec::from_raw_parts(self.ptr, self.len as usize, self.cap as usize) }
    }
}

/// Frees a buffer that a function gave back; the client calls it once for each.
#[unsafe(no_mangle)]
pub extern "C" fn penta_buffer_free(buffer: Buffer) {
    drop(buffer.into_bytes());
}

/// The object that a handle stands for, for the time of a call, without a
/// reference of its own.
pub struct Borrowed<T>(ManuallyDrop<Arc<T>>);

impl<T> Deref for Borrowed<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

/// The object of `handle`, which Swift keeps alive for the call.
pub fn borrow<T>(handle: u64) -> Borrowed<T> {
    // SAFETY: a handle is made by `Encode for Arc<T>`, from an `Arc<T>` of the
    // type that its object declares, and Swift gives it up only once, after the
    // call that borrows it. `ManuallyDrop` keeps the borrow from giving up a reference.
    Borrowed(ManuallyDrop::new(unsafe {
        Arc::from_raw(handle as usize as *const T)
    }))
}

/// A reference of its own to the object of `handle`, which Swift keeps alive for the call.
pub fn share<T>(handle: u64) -> Arc<T> {
    Arc::clone(&borrow::<T>(handle).0)
}

/// The handle of a new reference to `object`, for the client to give up with `release`.
pub fn handle_of<T>(object: &Arc<T>) -> u64 {
    Arc::into_raw(Arc::clone(object)) as usize as u64
}

/// Gives up the reference that Swift held; it calls this exactly once for each handle it got.
pub fn release<T>(handle: u64) {
    // SAFETY: see `borrow`; this is the one time that the reference is given up.
    drop(unsafe { Arc::from_raw(handle as usize as *const T) });
}

/// What is wrong with bytes that don't decode.
#[derive(Debug, PartialEq, Eq)]
pub enum Malformed {
    /// The bytes end before the value does.
    Truncated,
    /// A boolean, optional or variant that isn't one of the possible.
    BadTag,
    /// A string that isn't UTF-8.
    BadUtf8,
}

/// Reads values from the front of bytes; every read is checked against the end.
pub struct Reader<'a> {
    rest: &'a [u8],
    /// Whether the strings in the bytes are known to be UTF-8, as those of Swift are.
    utf8: bool,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader {
            rest: bytes,
            utf8: false,
        }
    }

    /// The reader of the `len` bytes at `ptr` that a client passed with a call.
    /// Nothing is read after the call, so that they may be freed after it. A
    /// Swift `String` is always valid UTF-8, so these strings are not checked
    /// again: the pointer, the length and the layout are trusted just as much.
    pub fn from_raw(ptr: *const u8, len: u64) -> Reader<'a> {
        let rest = if len == 0 || ptr.is_null() {
            &[]
        } else {
            // SAFETY: the generated functions get exactly one pointer and length from the
            // generated Swift, which passes those of a live array for the time of the call.
            unsafe { slice::from_raw_parts(ptr, len as usize) }
        };
        Reader { rest, utf8: true }
    }

    pub fn remaining(&self) -> usize {
        self.rest.len()
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], Malformed> {
        if count > self.rest.len() {
            return Err(Malformed::Truncated);
        }
        let (taken, rest) = self.rest.split_at(count);
        self.rest = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Malformed> {
        let taken = self.take(N)?;
        Ok(taken.try_into().expect("N bytes were taken"))
    }

    pub fn read<T: Decode<'a>>(&mut self) -> Result<T, Malformed> {
        T::decode(self)
    }

    /// The next argument, which the generated Swift wrote: a panic if it didn't.
    pub fn arg<T: Decode<'a>>(&mut self) -> T {
        self.read()
            .expect("the arguments are as the interface says")
    }

    fn length(&mut self) -> Result<usize, Malformed> {
        Ok(self.read::<u32>()? as usize)
    }

    /// The index of an enum's variant, below `count`.
    pub fn variant(&mut self, count: u32) -> Result<u32, Malformed> {
        match self.read::<u32>()? {
            index if index < count => Ok(index),
            _ => Err(Malformed::BadTag),
        }
    }
}

/// Collects what is written, to become a [`Buffer`].
pub struct Writer {
    bytes: Vec<u8>,
}

impl Default for Writer {
    fn default() -> Writer {
        Writer::new()
    }
}

impl Writer {
    pub fn new() -> Writer {
        Writer {
            bytes: Vec::with_capacity(64),
        }
    }

    pub fn finish(self) -> Buffer {
        Buffer::of(self.bytes)
    }

    fn raw(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    fn length(&mut self, length: usize) {
        let length = u32::try_from(length).expect("a string or list has fewer than 2^32 items");
        length.encode(self);
    }

    /// The index of an enum's variant.
    pub fn variant(&mut self, index: u32) {
        index.encode(self);
    }
}

pub trait Encode {
    fn encode(&self, writer: &mut Writer);

    /// How a list of these is written: the elements one after the other. Bytes are copied at once.
    fn encode_all(items: &[Self], writer: &mut Writer)
    where
        Self: Sized,
    {
        for item in items {
            item.encode(writer);
        }
    }
}

/// A value that is read from bytes, and may borrow from them, for `'a`.
pub trait Decode<'a>: Sized {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed>;

    /// A list of `count` of these. It never reserves more than the bytes left can hold.
    fn decode_all(reader: &mut Reader<'a>, count: usize) -> Result<Vec<Self>, Malformed> {
        let mut items = Vec::with_capacity(count.min(reader.remaining()));
        for _ in 0..count {
            items.push(Self::decode(reader)?);
        }
        Ok(items)
    }
}

macro_rules! number {
    ($($ty:ty),*) => {$(
        impl Encode for $ty {
            fn encode(&self, writer: &mut Writer) {
                writer.raw(&self.to_le_bytes());
            }
        }
        impl<'a> Decode<'a> for $ty {
            fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
                Ok(<$ty>::from_le_bytes(reader.array()?))
            }
        }
    )*};
}

number!(u16, u32, u64, i8, i16, i32, i64);

impl Encode for u8 {
    fn encode(&self, writer: &mut Writer) {
        writer.raw(&[*self]);
    }

    fn encode_all(items: &[u8], writer: &mut Writer) {
        writer.raw(items);
    }
}

impl<'a> Decode<'a> for u8 {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        Ok(reader.take(1)?[0])
    }

    fn decode_all(reader: &mut Reader<'a>, count: usize) -> Result<Vec<u8>, Malformed> {
        Ok(reader.take(count)?.to_vec())
    }
}

macro_rules! float {
    ($($ty:ty),*) => {$(
        impl Encode for $ty {
            fn encode(&self, writer: &mut Writer) {
                self.to_bits().encode(writer);
            }
        }
        impl<'a> Decode<'a> for $ty {
            fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
                Ok(<$ty>::from_bits(reader.read()?))
            }
        }
    )*};
}

float!(f32, f64);

impl Encode for bool {
    fn encode(&self, writer: &mut Writer) {
        u8::from(*self).encode(writer);
    }
}

impl<'a> Decode<'a> for bool {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        match reader.read::<u8>()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Malformed::BadTag),
        }
    }
}

impl Encode for () {
    fn encode(&self, _: &mut Writer) {}
}

impl Encode for String {
    fn encode(&self, writer: &mut Writer) {
        writer.length(self.len());
        writer.bytes.reserve(self.len());
        writer.raw(self.as_bytes());
    }
}

impl<'a> Decode<'a> for &'a str {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        let length = reader.length()?;
        let bytes = reader.take(length)?;
        if reader.utf8 {
            // SAFETY: `from_raw` says the strings are UTF-8, and the bytes of this one are a whole string.
            return Ok(unsafe { std::str::from_utf8_unchecked(bytes) });
        }
        std::str::from_utf8(bytes).map_err(|_| Malformed::BadUtf8)
    }
}

impl<'a> Decode<'a> for String {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        <&str>::decode(reader).map(str::to_owned)
    }
}

impl<'a> Decode<'a> for &'a [u8] {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        let length = reader.length()?;
        reader.take(length)
    }
}

/// A new reference, for Swift to give up.
impl<T> Encode for Arc<T> {
    fn encode(&self, writer: &mut Writer) {
        handle_of(self).encode(writer);
    }
}

impl<'a, T> Decode<'a> for Arc<T> {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        Ok(share(reader.read()?))
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode(&self, writer: &mut Writer) {
        match self {
            None => false.encode(writer),
            Some(value) => {
                true.encode(writer);
                value.encode(writer);
            }
        }
    }
}

impl<'a, T: Decode<'a>> Decode<'a> for Option<T> {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        Ok(match bool::decode(reader)? {
            false => None,
            true => Some(T::decode(reader)?),
        })
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn encode(&self, writer: &mut Writer) {
        writer.length(self.len());
        T::encode_all(self, writer);
    }
}

impl<'a, T: Decode<'a>> Decode<'a> for Vec<T> {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        let count = reader.length()?;
        T::decode_all(reader, count)
    }
}
