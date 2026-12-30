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
// gives them as the whole block. One that gives an optional gives a null pointer, and no
// block, for nothing, and for something the block of the value, as it would give it.
//
// JavaScript writes the blocks it passes straight into the wasm memory, in blocks it
// makes with `penta_web_buffer_alloc`, which may grow the memory, and frees them after
// the call. The memory also grows while a call runs, so JavaScript looks at it again
// after every call that may.
//
// # Objects
//
// An object is an `Arc<T>` of the core. The runtime keeps the `Arc`s in a table and
// JavaScript holds a handle: a `u32` of the slot (counted from 1, so that 0 is no
// handle) and the generation of the slot, which changes whenever the slot is
// reused (counting in 12 bits, so a stale handle is caught unless its slot was
// reused a multiple of 4096 times; even then the type is checked). A handle that was given up, or of another type, is refused with a panic,
// which ends the app like any bug in the core, and never reaches memory: nothing here
// is `unsafe`. An object that crosses to JavaScript, as a result, in a field or in a
// list, is a new handle (the `Arc` is cloned), which JavaScript gives up with the
// object's release function exactly once (`free()`, or its finalizer if it is
// forgotten). An object that JavaScript passes is cloned by the core if it keeps it, and
// a method works on a clone for the call, so that a release during it cannot free it.
// JavaScript refuses a call into an object that is in use further up its stack.

use std::any::Any;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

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

/// How many bits of a handle are the slot; the rest is its generation.
const SLOT_BITS: u32 = 20;

struct Slot {
    generation: u32,
    object: Option<Arc<dyn Any + Send + Sync>>,
}

struct Objects {
    slots: Vec<Slot>,
    free: Vec<u32>,
}

static OBJECTS: Mutex<Objects> = Mutex::new(Objects {
    slots: Vec::new(),
    free: Vec::new(),
});

fn objects() -> std::sync::MutexGuard<'static, Objects> {
    OBJECTS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The slot and generation of `handle`.
fn parts(handle: u32) -> (usize, u32) {
    let slot = (handle & ((1 << SLOT_BITS) - 1)) as usize;
    (slot.wrapping_sub(1), handle >> SLOT_BITS)
}

/// The handle of a new reference to `object`, for the client to give up with `release`.
pub fn handle_of<T: Any + Send + Sync>(object: &Arc<T>) -> u32 {
    let object: Arc<dyn Any + Send + Sync> = object.clone();
    let mut objects = objects();
    let index = match objects.free.pop() {
        Some(index) => index,
        None => {
            assert!(
                objects.slots.len() < (1 << SLOT_BITS) - 1,
                "too many objects are alive"
            );
            objects.slots.push(Slot {
                generation: 0,
                object: None,
            });
            (objects.slots.len() - 1) as u32
        }
    };
    let slot = &mut objects.slots[index as usize];
    slot.object = Some(object);
    (slot.generation << SLOT_BITS) | (index + 1)
}

/// A reference of its own to the object of `handle`, for the time of a call.
pub fn share<T: Any + Send + Sync>(handle: u32) -> Arc<T> {
    let (index, generation) = parts(handle);
    let object = {
        let objects = objects();
        (objects.slots.get(index))
            .filter(|slot| slot.generation == generation)
            .and_then(|slot| slot.object.clone())
    };
    object
        .expect("an object is used only while it is alive")
        .downcast::<T>()
        .unwrap_or_else(|_| panic!("a handle is used as the type it was made for"))
}

/// Gives up the reference that `handle` stands for; the client calls this exactly once for each
/// handle it got.
pub fn release(handle: u32) {
    let (index, generation) = parts(handle);
    let object = {
        let mut objects = objects();
        let slot = (objects.slots.get_mut(index))
            .filter(|slot| slot.generation == generation && slot.object.is_some())
            .expect("an object is given up only once");
        slot.generation = (slot.generation + 1) & ((1 << (32 - SLOT_BITS)) - 1);
        let object = slot.object.take();
        objects.free.push(index as u32);
        object
    };
    // Dropped outside the lock: the core's `Drop` may drop objects of its own.
    drop(object);
}

/// A new reference, for JavaScript to give up.
impl<T: Any + Send + Sync> Encode for Arc<T> {
    fn encode(&self, writer: &mut Writer) {
        handle_of(self).encode(writer);
    }
}

impl<'a, T: Any + Send + Sync> Decode<'a> for Arc<T> {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {
        Ok(share(reader.read()?))
    }
}
