// The runtime of objects, which a module has if its interface declares any: a handle
// is the `u32` that `web/runtime.rs` gives for an object of the core (ADR-0049). The
// generated class holds it, and it is given up exactly once, by `free()` or, if the
// object is forgotten, by its finalizer. After that the object is refused with an
// error, as is one called from within one of its own calls (Rust never sees either).

const HANDLE = Symbol("handle");
const BUSY = Symbol("busy");

/** Gives up the handle of an object that was collected without `free()`. */
const finalizer = new FinalizationRegistry(({ kind, handle }) => kind.release(handle));

/** Makes `object`, which `kind.Class` made, the holder of `handle`. */
function adopt(object, handle, kind) {
  object[HANDLE] = handle;
  object[BUSY] = false;
  finalizer.register(object, { kind, handle }, object);
  return object;
}

function inUse(kind) {
  return new Error(`${kind.name} is in use: it can't be called from within one of its own calls`);
}

/** The handle of `object`, which is passed to a call; it must be a live object of the class. */
function handleOf(object, kind) {
  if (!(object instanceof kind.Class)) throw new TypeError(`expected a ${kind.name}`);
  const handle = object[HANDLE];
  if (!handle) throw new Error(`${kind.name} is freed and can't be used`);
  return handle;
}

/** The handle of `object`, which a method is called on: it is in use until `leave`. */
function enter(object, kind) {
  const handle = handleOf(object, kind);
  if (object[BUSY]) throw inUse(kind);
  object[BUSY] = true;
  return handle;
}

function leave(object) {
  object[BUSY] = false;
}

/** Gives the object up at once. */
function freeObject(object, kind) {
  if (!(object instanceof kind.Class)) throw new TypeError(`expected a ${kind.name}`);
  const handle = object[HANDLE];
  if (!handle) throw new Error(`${kind.name} is freed already`);
  if (object[BUSY]) throw inUse(kind);
  object[HANDLE] = 0;
  finalizer.unregister(object);
  kind.release(handle);
}

/**
 * The handle of an object, for the functions that `wasm-bindgen` still binds and that take a
 * store. The caller keeps the object alive for the call. Ticket 35 removes it.
 */
export function bridgeHandle(object) {
  const handle = object[HANDLE];
  if (!handle) throw new Error("a freed object can't be used");
  return handle;
}
