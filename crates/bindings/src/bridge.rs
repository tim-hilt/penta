//! The one way for what `uniffi` still binds to get an object that the
//! generated bindings (ADR-0049) own, such as a store: Swift passes its handle
//! (`Handled.withHandle`, which keeps the object alive for the call) and Rust
//! shares the object from it. Ticket 22 removes it, with the last such function.

use std::sync::Arc;

use crate::generated::runtime;

/// A reference of its own to the object of `handle`, which Swift keeps alive for the call.
pub fn object<T>(handle: u64) -> Arc<T> {
    runtime::share(handle)
}

/// A handle to `object` as Swift holds it, for the tests of what takes one; the
/// reference is given up when it is dropped.
#[cfg(test)]
pub struct Lent<T>(u64, std::marker::PhantomData<fn() -> T>);

#[cfg(test)]
impl<T> Lent<T> {
    pub fn new(object: &Arc<T>) -> Self {
        Self(runtime::handle_of(object), std::marker::PhantomData)
    }

    pub fn handle(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
impl<T> Drop for Lent<T> {
    fn drop(&mut self) {
        runtime::release::<T>(self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_comes_back_from_its_handle_as_a_reference_of_its_own() {
        let original = Arc::new(String::from("store"));
        let lent = Lent::new(&original);
        let shared = object::<String>(lent.handle());
        assert!(Arc::ptr_eq(&shared, &original));
        assert_eq!(Arc::strong_count(&original), 3);
        drop(lent);
        assert_eq!(Arc::strong_count(&original), 2);
    }
}
