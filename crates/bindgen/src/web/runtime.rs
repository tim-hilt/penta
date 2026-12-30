// The Rust runtime of the web backend (ADR-0049): the one place with `unsafe`
// code on this side, after the part that every backend shares (`codec/wire.rs`,
// which documents the layout). The generated glue is included next to it and only
// calls what is public here. This file has no inner documentation, as tests include it.
//
// # Calls
//
// Numbers, booleans and enums without fields (as the `u32` index of the variant) are
// passed to a function and given back as they are (wasm numbers; `u64` and `i64` are
// `BigInt` in JavaScript). Every other parameter is written, in the order of
// declaration, into one block that the function gets as a pointer and a length;
// what a function gives back that is not one of those, or that may fail, comes in one
// block, as a pointer, and its length is in the `u32` that `penta_web_result_length`
// gives the address of. JavaScript reads the block and frees it with
// `penta_web_buffer_free`, with the length, exactly once. A function that may fail
// starts its block with a byte: 0 and the value, or 1 and the message of the error,
// which JavaScript throws as an `Error`. A function that gives only a string or bytes
// gives them as the whole block.
//
// JavaScript writes the blocks it passes straight into the wasm memory, in blocks it
// makes with `penta_web_buffer_alloc`, which may grow the memory, and frees them after
// the call. The memory also grows while a call runs, so JavaScript looks at it again
// after every call that may.

use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicU32, Ordering};

/// The length of the block that the last function gave back.
static RESULT_LENGTH: AtomicU32 = AtomicU32::new(0);

/// The address of the length of the block that a function gave back, which JavaScript reads
/// after each call that gives one.
#[unsafe(no_mangle)]
pub extern "C" fn penta_web_result_length() -> *mut u32 {
    RESULT_LENGTH.as_ptr()
}

/// A block of `len` bytes for the client to write into, which it passes with a call and frees.
#[unsafe(no_mangle)]
pub extern "C" fn penta_web_buffer_alloc(len: u32) -> *mut u8 {
    Box::into_raw(Box::<[u8]>::new_uninit_slice(len as usize)) as *mut u8
}

/// Frees a block of `len` bytes that was made by `penta_web_buffer_alloc` or that a function
/// gave back; the client calls it once for each.
#[unsafe(no_mangle)]
pub extern "C" fn penta_web_buffer_free(block: *mut u8, len: u32) {
    // SAFETY: a block is a boxed slice of the length that the client keeps, made by
    // `penta_web_buffer_alloc` or `give`, and the client frees it only once.
    drop(unsafe {
        Box::from_raw(std::ptr::slice_from_raw_parts_mut(
            block as *mut MaybeUninit<u8>,
            len as usize,
        ))
    });
}

/// The block of `bytes`, which the client frees with `penta_web_buffer_free`.
pub fn give(bytes: Vec<u8>) -> *mut u8 {
    let bytes = bytes.into_boxed_slice();
    RESULT_LENGTH.store(
        u32::try_from(bytes.len()).expect("a block has fewer than 2^32 bytes"),
        Ordering::Relaxed,
    );
    Box::into_raw(bytes) as *mut u8
}

// What a reader and a writer need that only this backend has.
impl<'a> Reader<'a> {
    /// The reader of the `len` bytes at `block`, which a client passed with a call.
    /// Nothing is read after the call, so that it may be freed after it. The
    /// strings in it were written by JavaScript's `TextEncoder`, which gives
    /// UTF-8 only (a lone surrogate becomes U+FFFD), so they are not checked again.
    pub fn of_block(block: *const u8, len: u32) -> Reader<'a> {
        // SAFETY: the generated JavaScript passes a block that `penta_web_buffer_alloc` made, of
        // that length, that it wrote in full and has not freed; the call returns before it is freed.
        let rest = unsafe { std::slice::from_raw_parts(block, len as usize) };
        Reader {
            rest,
            utf8: true,
            adopts: false,
        }
    }
}

impl Writer {
    /// What was written, as a block that the client frees.
    pub fn give(self) -> *mut u8 {
        give(self.into_bytes())
    }
}
