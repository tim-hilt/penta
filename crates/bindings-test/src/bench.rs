//! The functions of `interface-bench/bench.bind`, and the same ones for `wasm-bindgen` to bind,
//! for `make web-bindings-bench`. The classes of `wasm-bindgen` are named with a `W`.

use wasm_bindgen::prelude::*;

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

#[wasm_bindgen(getter_with_clone)]
pub struct WPoint {
    pub x: f64,
    pub y: f64,
    pub id: u32,
}

#[wasm_bindgen]
impl WPoint {
    #[wasm_bindgen(constructor)]
    pub fn new(x: f64, y: f64, id: u32) -> WPoint {
        WPoint { x, y, id }
    }
}

#[wasm_bindgen(getter_with_clone)]
pub struct WItem {
    pub id: u64,
    pub name: String,
    pub value: f64,
}

#[wasm_bindgen]
impl WItem {
    #[wasm_bindgen(constructor)]
    pub fn new(id: u64, name: String, value: f64) -> WItem {
        WItem { id, name, value }
    }
}

#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum WTool {
    Selection,
    Hand,
    Rectangle,
    Ellipse,
}

#[wasm_bindgen]
pub fn w_add(a: u32, b: u32) -> u32 {
    add(a, b)
}

#[wasm_bindgen]
pub fn w_tool(tool: WTool, x: f64) -> WTool {
    let tool = match tool {
        WTool::Selection => Tool::Selection,
        WTool::Hand => Tool::Hand,
        WTool::Rectangle => Tool::Rectangle,
        WTool::Ellipse => Tool::Ellipse,
    };
    match switch(tool, x) {
        Tool::Selection => WTool::Selection,
        Tool::Hand => WTool::Hand,
        Tool::Rectangle => WTool::Rectangle,
        Tool::Ellipse => WTool::Ellipse,
    }
}

#[wasm_bindgen]
pub fn w_point(p: WPoint) -> WPoint {
    p
}

#[wasm_bindgen]
pub fn w_text(text: &str) -> String {
    echo_text(text)
}

#[wasm_bindgen]
pub fn w_items(items: Vec<WItem>) -> Vec<WItem> {
    items
}
