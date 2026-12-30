//! The Rust side of `interface-web/hosted.bind`: what the core asks JavaScript for.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Direction;

/// What JavaScript implements; see the callback `Measure` in the interface.
pub trait Measure: Send + Sync {
    fn width(&self, text: String, direction: Direction, size: f64) -> f64;
    fn note(&self, count: u64, small: u8, ok: bool);
    fn flipped(&self, direction: Direction, flip: bool) -> Direction;
    fn positive(&self, value: i32) -> bool;
    fn nothing(&self);
}

/// Keeps a measure.
pub struct Holder(Arc<dyn Measure>);

impl Holder {
    pub fn new(measure: Arc<dyn Measure>) -> Holder {
        Holder(measure)
    }

    pub fn width(&self, text: &str) -> f64 {
        self.0.width(text.to_owned(), Direction::North, 1.0)
    }
}

pub fn measure_with(measure: Arc<dyn Measure>, text: &str) -> f64 {
    measure.width(text.to_owned(), Direction::East, 2.5)
}

/// Calls every method, and says what came back.
pub fn measure_everything(measure: Arc<dyn Measure>) -> String {
    measure.note(u64::MAX, 255, true);
    measure.nothing();
    format!(
        "{:?} {:?} {} {}",
        measure.flipped(Direction::North, true),
        measure.flipped(Direction::East, false),
        measure.positive(-3),
        measure.positive(i32::MAX),
    )
}

static STARTED_AT: AtomicU64 = AtomicU64::new(0);

/// Runs when the module loads.
pub fn started() {
    STARTED_AT.store(crate::generated::clock().to_bits(), Ordering::Relaxed);
}

pub fn clock_now() -> f64 {
    crate::generated::clock()
}

pub fn started_at() -> f64 {
    f64::from_bits(STARTED_AT.load(Ordering::Relaxed))
}

pub fn largest_of(a: u32, b: i16) -> u32 {
    crate::generated::largest(a, b)
}
