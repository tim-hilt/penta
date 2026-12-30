// The Rust runtime of the Apple backend (ADR-0049): the one place with `unsafe`
// code on this side, after the part that every backend shares (`codec/wire.rs`,
// which documents the layout). The generated glue is included next to it and only
// calls what is public here. This file has no inner documentation, as tests include it.
//
// Numbers, booleans and enums without fields (as the `u32` index of the variant) are passed to a
// function as they are. Every other parameter is written, in the order of
// declaration, into one buffer that the function gets as pointer and length. What a
// function gives back that is not a number, boolean or enum without fields, or that may
// fail, comes in one [`Buffer`], which the client frees with `penta_buffer_free`
// exactly once. A function that may fail starts its buffer with a byte: 0 and the
// value, or 1 and the error. An object is a `u64` handle, a callback (a parameter) a
// `u64` handle, then the `u64` address of its vtable.
//
// # Objects
//
// An object is an `Arc<T>` of the core, which Swift holds as a handle: the
// address of the `Arc`'s value, counted as one reference. An object that
// crosses to Swift, as a result, in a field or in a list, is a new reference
// (the `Arc` is cloned), which Swift gives up with the object's release
// function, from `deinit`, exactly once. An object that Swift passes is
// cloned by the core if it keeps it. A method works on the object as it is,
// without counting. Swift keeps every object it passed, and the one a method
// is called on, alive until the call returns, so that no reference can go in
// the meantime; this is the only promise that the memory safety of a handle
// rests on, along with the handle being one the core gave.
//
// # Callbacks
//
// A callback is an interface that Swift implements and the core calls, from
// any thread. Swift passes it as a parameter: a handle (a retained box that
// holds its object) and the address of a vtable, a C struct of one function
// for each method, plus `release`, that Swift allocates once for the callback's
// kind and never frees. Rust makes a proxy of the two, which implements the
// core's trait, and calls `release` when the last `Arc` of it is dropped, so
// that Swift's object lives until then and is released exactly once.
//
// Every method of a callback gets one buffer of arguments (pointer and length,
// laid out as above, objects as new references that Swift gives up) and gives
// one [`Buffer`] back, which Swift makes with `penta_buffer_copy` and Rust
// frees. It holds the result as the layout says, with a byte before it (0 and the
// value, or 1 and the error) if the method may fail, and nothing for no value. An
// object that Swift gives back is a reference that Swift retained for Rust
// (`Reader::adopting` takes it over). Methods that may fail say so in Swift's
// types, so Swift cannot throw anything else; Rust cannot unwind into Swift, and a
// result that doesn't read as the interface says ends the app like a panic.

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

/// Gives the bytes to the client as a buffer that it can free with `penta_buffer_free`,
/// which is how Swift gives back what a callback returns.
#[unsafe(no_mangle)]
pub extern "C" fn penta_buffer_copy(ptr: *const u8, len: u64) -> Buffer {
    let bytes = if len == 0 || ptr.is_null() {
        &[]
    } else {
        // SAFETY: the generated Swift passes the pointer and length of a live array.
        unsafe { slice::from_raw_parts(ptr, len as usize) }
    };
    Buffer::of(bytes.to_vec())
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

/// Another reference to the object of `handle`, which Swift passes to Rust in
/// the result of a callback; [`adopt`] takes it over.
pub fn retain<T>(handle: u64) {
    // SAFETY: see `borrow`; Swift holds a reference, so the object is alive.
    unsafe { Arc::increment_strong_count(handle as usize as *const T) };
}

/// The reference that Swift [`retain`]ed for Rust, as an `Arc` of its own.
pub fn adopt<T>(handle: u64) -> Arc<T> {
    // SAFETY: see `borrow`; this takes over the one reference that `retain` added.
    unsafe { Arc::from_raw(handle as usize as *const T) }
}

/// Gives up the reference that Swift held; it calls this exactly once for each handle it got.
pub fn release<T>(handle: u64) {
    // SAFETY: see `borrow`; this is the one time that the reference is given up.
    drop(unsafe { Arc::from_raw(handle as usize as *const T) });
}

// What a reader needs that only this backend has.
impl<'a> Reader<'a> {
    /// The reader of what a callback gave back, whose objects are references
    /// that it retained for Rust.
    pub fn adopting(bytes: &'a [u8]) -> Reader<'a> {
        Reader {
            adopts: true,
            ..Reader::new(bytes)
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
        Reader {
            rest,
            utf8: true,
            adopts: false,
        }
    }
}

/// What a method of a callback is in the vtable that Swift gives: it is called
/// with the callback's handle and the buffer of its arguments.
pub type Method = extern "C" fn(handle: u64, args: *const u8, len: u64) -> Buffer;

/// Calls a method of a callback in Swift with `args`, and reads what it gave
/// back as `R`: the value, or a `Result` of it if the method may fail.
pub fn call<R: for<'a> Decode<'a>>(method: Method, handle: u64, args: Writer) -> R {
    let args = args.finish().into_bytes();
    let result = method(handle, args.as_ptr(), args.len() as u64).into_bytes();
    let mut reader = Reader::adopting(&result);
    let value = reader
        .read()
        .expect("a callback's result is as the interface says");
    assert_eq!(
        reader.remaining(),
        0,
        "a callback gave more than the interface says"
    );
    value
}

/// The vtable of a callback at the `address` that Swift passed.
pub fn vtable<T>(address: u64) -> &'static T {
    // SAFETY: the generated Swift passes the address of a vtable of the type that the
    // callback declares, which it allocates once and never frees.
    unsafe { &*(address as usize as *const T) }
}

impl Writer {
    /// What was written, as a [`Buffer`].
    pub fn finish(self) -> Buffer {
        Buffer::of(self.into_bytes())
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
        let handle = reader.read()?;
        Ok(if reader.adopts {
            adopt(handle)
        } else {
            share(handle)
        })
    }
}

impl<'a> Decode<'a> for () {
    fn decode(_: &mut Reader<'a>) -> Result<Self, Malformed> {
        Ok(())
    }
}

/// What a method that may fail gives back: 0 and the value, or 1 and the error.
impl<'a, T: Decode<'a>, E: Decode<'a>> Decode<'a> for Result<T, E> {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        match reader.read::<u8>()? {
            0 => Ok(Ok(reader.read()?)),
            1 => Ok(Err(reader.read()?)),
            _ => Err(Malformed::BadTag),
        }
    }
}
