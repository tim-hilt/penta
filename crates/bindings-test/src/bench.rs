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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Selection,
    Hand,
    Rectangle,
    Ellipse,
}

/// Another tool for the ones that `x` is past.
pub fn switch(tool: Tool, x: f64) -> Tool {
    match (tool, x > 0.0) {
        (Tool::Selection, true) => Tool::Hand,
        (Tool::Hand, true) => Tool::Rectangle,
        (Tool::Rectangle, true) => Tool::Ellipse,
        _ => Tool::Selection,
    }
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

#[derive(uniffi::Enum)]
pub enum ToolU {
    Selection,
    Hand,
    Rectangle,
    Ellipse,
}

#[uniffi::export]
pub fn bench_tool_u(tool: ToolU, x: f64) -> ToolU {
    let tool = match tool {
        ToolU::Selection => Tool::Selection,
        ToolU::Hand => Tool::Hand,
        ToolU::Rectangle => Tool::Rectangle,
        ToolU::Ellipse => Tool::Ellipse,
    };
    match switch(tool, x) {
        Tool::Selection => ToolU::Selection,
        Tool::Hand => ToolU::Hand,
        Tool::Rectangle => ToolU::Rectangle,
        Tool::Ellipse => ToolU::Ellipse,
    }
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
