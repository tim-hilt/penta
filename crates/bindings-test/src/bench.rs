//! The same functions as `interface/bench.bind`, for `uniffi` to bind, for
//! `make bindings-bench`. Swift names the records of `uniffi` with a `U`.

#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub id: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub value: f64,
}

pub fn add(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

pub fn echo<T>(value: T) -> T {
    value
}

pub fn echo_text(text: &str) -> String {
    text.to_owned()
}

#[derive(uniffi::Record)]
pub struct PointU {
    pub x: f64,
    pub y: f64,
    pub id: u32,
}

#[derive(uniffi::Record)]
pub struct ItemU {
    pub id: u64,
    pub name: String,
    pub value: f64,
}

#[uniffi::export]
pub fn bench_add_u(a: u32, b: u32) -> u32 {
    add(a, b)
}

#[uniffi::export]
pub fn bench_point_u(p: PointU) -> PointU {
    p
}

#[uniffi::export]
pub fn bench_text_u(text: &str) -> String {
    echo_text(text)
}

#[uniffi::export]
pub fn bench_items_u(items: Vec<ItemU>) -> Vec<ItemU> {
    items
}
