//! The stores and Quick Add fields that the functions still bound by `wasm-bindgen` take (the
//! Command Menu) as the generated bindings give them: JavaScript passes `bridgeHandle(store)`, a number.
//! One function serves every store. Ticket 35 removes it, with the last of those functions.

use std::any::Any;
use std::sync::Arc;

/// The store behind a handle that `bridgeHandle` gave; the caller keeps the JavaScript object
/// alive for the call. A handle that isn't a live `T`'s ends the app, like any bug.
pub fn store<T: Any + Send + Sync>(handle: u32) -> Arc<T> {
    crate::generated::runtime::share(handle)
}
