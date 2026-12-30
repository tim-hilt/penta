// The runtime of the generated module: reading and writing values in the wasm
// memory, as `codec/wire.rs` and `web/runtime.rs` lay them out (ADR-0049).
//
// Numbers are JavaScript numbers, except `u64` and `i64`, which are always
// `BigInt` (a number holds 53 bits only). Strings are UTF-8 on the wire, made
// by `TextEncoder`: a lone surrogate becomes U+FFFD. An optional that is
// nothing is `undefined`.
//
// Values are written straight into wasm memory. `heap` and `heapView` look at it
// and are renewed (`views`) after every call into wasm that may have grown it,
// which detaches the old buffer; none is kept across such a call.

/** The exports of the wasm module, once loaded. */
let wasm;

/** The address of the length of the block that a function last gave. */
let resultLength = 0;

/**
 * What every `load` does with the exports of the module, which runs the core's `start` functions if
 * it has any. The first instance stays the only one, also when two loads overlap: the generated
 * functions and every caller must see one memory.
 */
function loaded(exports) {
  if (wasm) return wasm;
  wasm = exports;
  resultLength = exports.penta_web_result_length();
  exports.penta_web_start?.();
  return exports;
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** The wasm memory as bytes and as a `DataView`, of the buffer that `views` last saw. */
let heap = new Uint8Array(0);
let heapView = new DataView(heap.buffer);

/** Renews `heap` and `heapView` if the memory grew since. Call it after any call into wasm, before using them. */
function views() {
  // Growing detaches the old buffer, and a view of a detached one is 0 bytes long: cheaper than asking for the new one.
  if (heap.byteLength === 0) {
    const buffer = wasm.memory.buffer;
    heap = new Uint8Array(buffer);
    heapView = new DataView(buffer);
  }
}

/** The `length` bytes at `at` as text. Short ones that are ASCII are made by hand: `TextDecoder` has a cost per call. */
function textAt(at, length) {
  if (length < 16) {
    let text = "";
    for (let i = 0; i < length; i++) {
      const code = heap[at + i];
      if (code > 0x7f) return decoder.decode(heap.subarray(at, at + length));
      text += String.fromCharCode(code);
    }
    return text;
  }
  return decoder.decode(heap.subarray(at, at + length));
}

/** Reads values from the front of a block in the wasm memory, little-endian. */
class Reader {
  constructor(at, end) {
    this.at = at;
    this.end = end;
  }
  bool() {
    return heap[this.at++] !== 0;
  }
  /** The next `length` bytes as text. */
  text(length) {
    const at = this.at;
    this.at += length;
    return textAt(at, length);
  }
  string() {
    return this.text(this.u32());
  }
  /** A copy of the next `length` bytes: the block is freed after reading. */
  copy(length) {
    const at = this.at;
    this.at += length;
    return heap.slice(at, this.at);
  }
  bytes() {
    return this.copy(this.u32());
  }
  /** What a function gave as a whole block: only bytes. */
  wholeBytes() {
    return this.copy(this.end - this.at);
  }
  /** A list: its length, then each element as `read` reads it. */
  list(read) {
    const items = new Array(this.u32());
    for (let i = 0; i < items.length; i++) items[i] = read(this);
    return items;
  }
}

/** How many bytes the block that most calls write into holds. It is made once and kept. */
const scratchSize = 1 << 16;
let scratch = 0;
let scratchBusy = false;

/**
 * Writes values into a block of the wasm memory, to be passed with a call (`block`,
 * `length`), and gives it up with `end` after it. The first writes go into the
 * scratch block, which most calls fit; a bigger one is a block of its own. `reserve`
 * may make a new block and so renew `heap`: a method names `heap` and `heapView` only
 * after it has run, and keeps offsets, not addresses, across it.
 */
class Writer {
  constructor() {
    if (scratch === 0) scratch = wasm.penta_web_buffer_alloc(scratchSize);
    this.owned = scratchBusy;
    this.capacity = this.owned ? 256 : scratchSize;
    this.block = this.owned ? wasm.penta_web_buffer_alloc(this.capacity) : scratch;
    scratchBusy = true;
    this.length = 0;
    // Any call before may have grown the memory.
    views();
  }
  /** Makes room for `size` more bytes, and gives the address where they go. */
  reserve(size) {
    this.length += size;
    if (this.length > this.capacity) this.grow(size);
    return this.block + this.length - size;
  }
  /** Moves what was written, `length - size` bytes, to a bigger block. */
  grow(size) {
    const capacity = Math.max(this.length, this.capacity * 2);
    const block = wasm.penta_web_buffer_alloc(capacity);
    views();
    heap.copyWithin(block, this.block, this.block + this.length - size);
    this.end();
    this.block = block;
    this.capacity = capacity;
    this.owned = true;
  }
  /** Gives the block up: the scratch is free for the next call, another block is freed. */
  end() {
    if (this.owned) wasm.penta_web_buffer_free(this.block, this.capacity);
    else scratchBusy = false;
  }
  bool(value) {
    const at = this.reserve(1);
    heap[at] = value ? 1 : 0;
  }
  string(value) {
    // ASCII is written as it is; `TextEncoder` takes over at the first other character.
    const length = value.length;
    const prefix = this.length;
    let at = this.reserve(4 + length) + 4;
    let i = 0;
    for (; i < length; i++) {
      const code = value.charCodeAt(i);
      if (code > 0x7f) break;
      heap[at++] = code;
    }
    if (i < length) {
      const rest = i === 0 ? value : value.slice(i);
      this.length = at - this.block;
      at = this.reserve(rest.length * 3);
      at += encoder.encodeInto(rest, heap.subarray(at, at + rest.length * 3)).written;
    }
    this.length = at - this.block;
    heapView.setUint32(this.block + prefix, this.length - prefix - 4, true);
  }
  bytes(value) {
    this.u32(value.length);
    const at = this.reserve(value.length);
    heap.set(value, at);
  }
}

// The numbers: their width and the name of their DataView methods.
for (const [name, size, type] of [
  ["u8", 1, "Uint8"],
  ["u16", 2, "Uint16"],
  ["u32", 4, "Uint32"],
  ["u64", 8, "BigUint64"],
  ["i8", 1, "Int8"],
  ["i16", 2, "Int16"],
  ["i32", 4, "Int32"],
  ["i64", 8, "BigInt64"],
  ["f32", 4, "Float32"],
  ["f64", 8, "Float64"],
]) {
  const get = `get${type}`;
  const set = `set${type}`;
  Reader.prototype[name] = function () {
    const value = heapView[get](this.at, true);
    this.at += size;
    return value;
  };
  Writer.prototype[name] = function (value) {
    const at = this.reserve(size);
    heapView[set](at, value, true);
  };
}

/** The text that a function gave as a whole block, which is freed. */
function takeText(block) {
  views();
  const length = heapView.getUint32(resultLength, true);
  try {
    return textAt(block, length);
  } finally {
    wasm.penta_web_buffer_free(block, length);
  }
}

/** What `read` makes of the block that a function gave, which is freed. */
function take(block, read) {
  views();
  const length = heapView.getUint32(resultLength, true);
  try {
    return read(new Reader(block, block + length));
  } finally {
    wasm.penta_web_buffer_free(block, length);
  }
}
