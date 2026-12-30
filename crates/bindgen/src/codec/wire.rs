// The part of the Rust runtime that every backend shares (ADR-0049): the wire
// layout, and reading and writing values in it. A backend's runtime follows it
// in the same module, and adds what only it needs: how bytes cross the
// boundary, and objects and callbacks. This file has no inner documentation, as
// tests include it.
//
// # Wire layout
//
// Everything is little-endian and packed, with no padding:
//
// | Type | Layout |
// | --- | --- |
// | `bool` | one byte, 0 or 1 |
// | integers, `f32`, `f64` | their width; floats as their bits, so that NaN stays what it was |
// | `string` | `u32` length in bytes, UTF-8; as the whole of what a function gives back, just the UTF-8 |
// | `bytes`, `[T]` | `u32` count, the bytes or the elements; as the whole of what a function gives back, just the bytes of `bytes` |
// | `T?` | one byte, 0 (nothing) or 1, then the value |
// | record | its fields in the order of declaration |
// | enum, error | `u32` index of the variant in the order of declaration, then its fields |
//
// The functions of the core get `string` and `bytes` parameters borrowed from
// the bytes they are read from, also in optionals and lists, so that long ones
// are not copied.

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
    /// Whether the strings in the bytes are known to be UTF-8, as those of a client's are.
    utf8: bool,
    /// Whether an object in the bytes is a reference that the client retained for Rust,
    /// as in the result of a callback; else it is one that the client keeps.
    adopts: bool,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader {
            rest: bytes,
            utf8: false,
            adopts: false,
        }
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

    /// The next argument, which the generated client code wrote: a panic if it didn't.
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

/// Collects what is written.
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

    /// Everything written.
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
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

/// An enum without fields, which crosses as a number: the index of its variant in the order of
/// declaration, a function's parameter or result being it directly, not in a buffer.
pub trait Plain: Sized {
    /// The variant of `index`; the client only gives the index of one.
    fn from_index(index: u32) -> Self;

    fn index(&self) -> u32;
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
            // SAFETY: the reader says the strings are UTF-8, and the bytes of this one are a whole string.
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
