// The runtime of callbacks, which a module has if its interface declares any (ADR-0049): the core
// calls a client's object by a handle, a `u32` that the module makes when the object is passed.
// Rust gives the handle up when it drops its last reference, with the callback's `release`.
//
// What a callback throws is not caught: it unwinds through the wasm to whoever called into the
// core, as the exception of any function that wasm imports does. The core is not unwound with it,
// so it should not be called again after one.

const callbackTable = new Map();
let callbackNext = 1;

/** The handle of `object`, the client's implementation of the callback `name`, which has all of `methods`. */
function registerCallback(object, name, methods) {
  for (const method of methods) {
    if (typeof object?.[method] !== "function") {
      throw new TypeError(`expected a ${name}: it has no ${method}`);
    }
  }
  const handle = callbackNext++;
  callbackTable.set(handle, object);
  return handle;
}
