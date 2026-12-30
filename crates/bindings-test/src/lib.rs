//! The Rust side of the generator's test interface (`interface/*.bind`, and `interface-apple/*.bind` for Apple): types
//! that cover every kind of value, and functions that give back what they get
//! or fail as told. Allocations are counted, so that the tests can tell that
//! nothing leaks.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

#[cfg(feature = "bench")]
mod bench;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated.rs"));
}

/// What JavaScript implements; see `interface-web`. Only the web has it.
#[cfg(target_arch = "wasm32")]
mod hosted;
#[cfg(target_arch = "wasm32")]
pub use hosted::*;

/// The system's allocator, counting what is alive.
struct Counting;

static ALIVE: AtomicU64 = AtomicU64::new(0);
static MADE: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALIVE.fetch_add(1, Ordering::Relaxed);
        MADE.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        ALIVE.fetch_sub(1, Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

pub fn total_allocations() -> u64 {
    MADE.load(Ordering::Relaxed)
}

pub fn live_allocations() -> u64 {
    ALIVE.load(Ordering::Relaxed)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scalars {
    pub flag: bool,
    pub tiny: u8,
    pub small: u16,
    pub medium: u32,
    pub large: u64,
    pub signed_tiny: i8,
    pub signed_small: i16,
    pub signed_medium: i32,
    pub signed_large: i64,
    pub narrow: f32,
    pub wide: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unit {}

#[derive(Clone, Debug, PartialEq)]
pub struct Inner {
    pub name: String,
    pub data: Vec<u8>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outer {
    pub id: u64,
    pub inner: Inner,
    pub maybe: Option<Inner>,
    pub items: Vec<Option<Inner>>,
    pub shape: Shape,
    pub shapes: Vec<Shape>,
    pub matrix: Vec<Vec<u32>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Optionals {
    pub flag: Option<bool>,
    pub tiny: Option<u8>,
    pub small: Option<u16>,
    pub medium: Option<u32>,
    pub large: Option<u64>,
    pub signed_tiny: Option<i8>,
    pub signed_small: Option<i16>,
    pub signed_medium: Option<i32>,
    pub signed_large: Option<i64>,
    pub narrow: Option<f32>,
    pub wide: Option<f64>,
    pub text: Option<String>,
    pub data: Option<Vec<u8>>,
    pub inner: Option<Inner>,
    pub shape: Option<Shape>,
    pub list: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Nested {
    pub twice: Option<Option<u8>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Empty,
    Circle {
        radius: f64,
    },
    Labeled {
        label: String,
        tags: Vec<Option<String>>,
    },
    Group {
        members: Vec<Shape>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Nothing,
    Number(u32),
    Named(String),
    Pair(Shape, Option<Vec<String>>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

pub fn turn(direction: Direction, quarters: u8) -> Direction {
    const ALL: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];
    ALL[(direction as usize + quarters as usize) % 4]
}

pub fn turn_failing(direction: Direction, ok: bool) -> Result<Direction, Failure> {
    match ok {
        true => Ok(turn(direction, 1)),
        false => Err(Failure::NotFound),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    NotFound,
    Invalid { message: String, code: i32 },
    Nested { inner: Option<Inner> },
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Failure::NotFound => write!(f, "not found"),
            Failure::Invalid { message, code } => write!(f, "invalid: {message} ({code})"),
            Failure::Nested { inner } => write!(f, "nested: {inner:?}"),
        }
    }
}

/// Holds `megabytes` of memory while it runs, so that the wasm memory grows during the call.
pub fn grow_while_running(text: &str, megabytes: u32) -> String {
    let held: Vec<Vec<u8>> = (0..megabytes).map(|_| vec![1u8; 1 << 20]).collect();
    std::hint::black_box(&held);
    text.to_owned()
}

pub fn echo<T>(value: T) -> T {
    value
}

pub fn echo_str(value: &str) -> String {
    value.to_owned()
}

pub fn echo_slice(value: &[u8]) -> Vec<u8> {
    value.to_vec()
}

pub fn echo_strs(value: Vec<&str>) -> Vec<String> {
    value.into_iter().map(str::to_owned).collect()
}

pub fn echo_optional_str(value: Option<&str>) -> Option<String> {
    value.map(str::to_owned)
}

#[allow(clippy::type_complexity)]
pub fn echo_nested(value: Vec<Option<Vec<Option<&str>>>>) -> Vec<Option<Vec<Option<String>>>> {
    let own = |list: Vec<Option<&str>>| list.into_iter().map(|s| s.map(str::to_owned)).collect();
    value.into_iter().map(|list| list.map(own)).collect()
}

pub fn mixed(a: u8, text: &str, b: i64, data: &[u8], c: bool) -> String {
    format!("{a} {text} {b} {} {c}", data.len())
}

pub fn nothing() {}

pub fn fail_unless(ok: bool, message: &str) -> Result<String, Failure> {
    if ok {
        Ok(message.to_owned())
    } else {
        Err(Failure::Invalid {
            message: message.to_owned(),
            code: 3,
        })
    }
}

pub fn fail_with(which: u8) -> Result<(), Failure> {
    match which {
        0 => Err(Failure::NotFound),
        1 => Err(Failure::Invalid {
            message: "invalid ✗".to_owned(),
            code: -1,
        }),
        2 => Err(Failure::Nested {
            inner: Some(Inner {
                name: "n".to_owned(),
                data: vec![1, 2, 3],
                tags: vec!["t".to_owned()],
            }),
        }),
        _ => Ok(()),
    }
}

pub fn fail_number(ok: bool) -> Result<u32, Failure> {
    if ok { Ok(7) } else { Err(Failure::NotFound) }
}

/// How many counters are alive.
static COUNTERS: AtomicU64 = AtomicU64::new(0);

pub fn live_counters() -> u64 {
    COUNTERS.load(Ordering::SeqCst)
}

/// Counts in a number that every thread shares.
pub struct Counter {
    value: AtomicI64,
    name: String,
}

impl Counter {
    pub fn new(start: i64, name: &str) -> Counter {
        COUNTERS.fetch_add(1, Ordering::SeqCst);
        Counter {
            value: AtomicI64::new(start),
            name: name.to_owned(),
        }
    }

    pub fn checked(start: i64) -> Result<Counter, Failure> {
        if start < 0 {
            return Err(Failure::Invalid {
                message: "negative".to_owned(),
                code: start as i32,
            });
        }
        Ok(Counter::new(start, "checked"))
    }

    pub fn add(&self, by: i64) -> i64 {
        self.value.fetch_add(by, Ordering::SeqCst) + by
    }

    pub fn require(&self, ok: bool) -> Result<(), Failure> {
        fail_unless(ok, &self.name).map(|_| ())
    }

    pub fn slow_value(&self, millis: u32) -> i64 {
        std::thread::sleep(Duration::from_millis(millis.into()));
        self.value()
    }

    pub fn is_same(&self, other: Arc<Counter>) -> bool {
        std::ptr::eq(self, &*other)
    }

    pub fn merged(&self, other: Arc<Counter>, name: &str) -> Arc<Counter> {
        Arc::new(Counter::new(self.value() + other.value(), name))
    }

    pub fn value(&self) -> i64 {
        self.value.load(Ordering::SeqCst)
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        COUNTERS.fetch_sub(1, Ordering::SeqCst);
    }
}

#[derive(Clone)]
pub struct Tagged {
    pub label: String,
    pub counter: Arc<Counter>,
}

/// Keeps counters.
#[derive(Default)]
pub struct Shelf {
    counters: Mutex<Vec<Arc<Counter>>>,
}

impl Shelf {
    pub fn new() -> Shelf {
        Shelf::default()
    }

    fn counters(&self) -> std::sync::MutexGuard<'_, Vec<Arc<Counter>>> {
        self.counters.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn put(&self, counter: Arc<Counter>) {
        self.counters().push(counter);
    }

    pub fn at(&self, index: u32) -> Option<Arc<Counter>> {
        self.counters().get(index as usize).cloned()
    }

    pub fn all(&self) -> Vec<Arc<Counter>> {
        self.counters().clone()
    }

    pub fn clear(&self) {
        self.counters().clear();
    }

    pub fn count(&self) -> u32 {
        self.counters().len() as u32
    }
}

pub fn total(counters: Vec<Arc<Counter>>) -> i64 {
    counters.iter().map(|c| c.value()).sum()
}

pub fn counters(count: u32) -> Vec<Arc<Counter>> {
    (0..count)
        .map(|n| Arc::new(Counter::new(n.into(), &n.to_string())))
        .collect()
}

/// What Swift implements; see the callback `Probe` in the interface.
pub trait Probe: Send + Sync {
    fn bump(&self, n: i64) -> i64;
    fn describe(
        &self,
        scalars: Scalars,
        shape: Shape,
        tags: Vec<Option<String>>,
        data: Vec<u8>,
        maybe: Option<u8>,
    ) -> String;
    fn echo_outer(&self, v: Outer) -> Outer;
    fn check(&self, ok: bool) -> Result<u32, Failure>;
    fn refuse(&self, which: u8) -> Result<(), Failure>;
    fn nothing(&self);
    fn counters(&self, counter: Arc<Counter>, all: Vec<Option<Arc<Counter>>>) -> Vec<Arc<Counter>>;
    fn add_to(&self, counter: Arc<Counter>, by: i64);
}

pub fn probe_bump(probe: Arc<dyn Probe>, n: i64) -> i64 {
    probe.bump(n)
}

pub fn probe_bump_threaded(probe: Arc<dyn Probe>, threads: u32, calls: u32) -> i64 {
    let workers: Vec<_> = (0..threads)
        .map(|_| {
            let probe = Arc::clone(&probe);
            std::thread::spawn(move || (0..calls).map(|n| probe.bump(n.into())).sum::<i64>())
        })
        .collect();
    workers
        .into_iter()
        .map(|worker| worker.join().expect("a worker does not panic"))
        .sum()
}

pub fn probe_describe(
    probe: Arc<dyn Probe>,
    scalars: Scalars,
    shape: Shape,
    tags: Vec<Option<&str>>,
    data: &[u8],
    maybe: Option<u8>,
) -> String {
    let tags = tags.into_iter().map(|t| t.map(str::to_owned)).collect();
    probe.describe(scalars, shape, tags, data.to_vec(), maybe)
}

pub fn probe_echo_outer(probe: Arc<dyn Probe>, v: Outer) -> Outer {
    probe.echo_outer(v)
}

pub fn probe_check(probe: Arc<dyn Probe>, ok: bool) -> Result<u32, Failure> {
    probe.check(ok)
}

pub fn probe_refuse(probe: Arc<dyn Probe>, which: u8) -> Result<(), Failure> {
    probe.refuse(which)
}

pub fn probe_nothing(probe: Arc<dyn Probe>) {
    probe.nothing();
}

pub fn probe_counters(
    probe: Arc<dyn Probe>,
    counter: Arc<Counter>,
    all: Vec<Option<Arc<Counter>>>,
) -> Vec<Arc<Counter>> {
    probe.counters(counter, all)
}

pub fn probe_add_to(probe: Arc<dyn Probe>, counter: Arc<Counter>, by: i64) {
    probe.add_to(counter, by);
}

pub fn probe_drop_elsewhere(probe: Arc<dyn Probe>) {
    std::thread::spawn(move || drop(probe))
        .join()
        .expect("dropping does not panic");
}

/// Keeps probes.
#[derive(Default)]
pub struct Keeper {
    probes: Mutex<Vec<Arc<dyn Probe>>>,
}

impl Keeper {
    pub fn new() -> Keeper {
        Keeper::default()
    }

    fn probes(&self) -> std::sync::MutexGuard<'_, Vec<Arc<dyn Probe>>> {
        self.probes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn keep(&self, probe: Arc<dyn Probe>) {
        self.probes().push(probe);
    }

    pub fn clear(&self) {
        // Dropped after the lock is, so that a probe that calls back cannot deadlock.
        let probes = std::mem::take(&mut *self.probes());
        drop(probes);
    }

    pub fn bump_all(&self, n: i64) -> i64 {
        let probes = self.probes().clone();
        probes.iter().map(|probe| probe.bump(n)).sum()
    }

    pub fn count(&self) -> u32 {
        self.probes().len() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::generated::*;
    use super::*;
    use runtime::{Buffer, Decode, Reader, Writer};

    fn args<T: runtime::Encode>(value: &T) -> Vec<u8> {
        let mut writer = Writer::new();
        value.encode(&mut writer);
        writer.finish().into_bytes()
    }

    fn read<T: for<'a> Decode<'a>>(buffer: Buffer) -> T {
        T::decode(&mut Reader::new(&buffer.into_bytes())).unwrap()
    }

    #[test]
    fn a_function_reads_its_arguments_and_writes_its_result() {
        let inner = Inner {
            name: "é".to_owned(),
            data: vec![1],
            tags: vec![],
        };
        let wire = args(&inner);
        let buffer = penta_echo_inner(wire.as_ptr(), wire.len() as u64);
        assert_eq!(read::<Inner>(buffer), inner);
    }

    #[test]
    fn text_and_bytes_are_the_whole_buffer() {
        let wire = args(&"x".to_owned());
        let buffer = penta_echo_string(wire.as_ptr(), wire.len() as u64);
        assert_eq!(buffer.into_bytes(), b"x");
        let wire = args(&vec![1u8, 2]);
        let buffer = penta_echo_bytes(wire.as_ptr(), wire.len() as u64);
        assert_eq!(buffer.into_bytes(), [1, 2]);
    }

    #[test]
    fn an_error_is_written_after_a_one() {
        let bytes = penta_fail_number(false).into_bytes();
        assert_eq!(bytes[0], 1);
        let mut reader = Reader::new(&bytes[1..]);
        assert_eq!(Failure::decode(&mut reader), Ok(Failure::NotFound));
    }

    #[test]
    fn an_object_lives_until_its_last_handle_is_released() {
        let before = live_counters();
        let wire = args(&"c".to_owned());
        let handle: u64 = {
            let bytes = penta_counter_new(5, wire.as_ptr(), wire.len() as u64).into_bytes();
            u64::from_le_bytes(bytes.try_into().unwrap())
        };
        assert_eq!(live_counters(), before + 1);
        assert_eq!(penta_counter_value(handle), 5);
        assert_eq!(penta_counter_add(handle, 2), 7);
        penta_counter_release(handle);
        assert_eq!(live_counters(), before);
    }

    #[test]
    fn a_result_is_written_after_a_zero() {
        let bytes = penta_fail_number(true).into_bytes();
        assert_eq!(bytes, [0, 7, 0, 0, 0]);
    }
}
