// The runtime of the generated module: reading and writing values in the wasm
// memory, as `penta-bindgen`'s `web/runtime.rs` lays them out (ADR-0049).

/** The exports of the wasm module, once loaded. */
let wasm;

/** How many bytes the length of a block takes. */
const prefix = 4;

/** Reads values from the front of a view, little-endian. */
class Reader {
  constructor(view) {
    this.view = view;
    this.at = 0;
  }
  bool() {
    return this.view.getUint8(this.at++) !== 0;
  }
}

/** Collects values, to be passed in a block. */
class Writer {
  constructor() {
    this.bytes = new Uint8Array(64);
    this.view = new DataView(this.bytes.buffer);
    this.length = 0;
  }
  /** The offset of `size` new bytes. */
  reserve(size) {
    const at = this.length;
    this.length += size;
    if (this.length > this.bytes.length) {
      const grown = new Uint8Array(Math.max(this.length, this.bytes.length * 2));
      grown.set(this.bytes);
      this.bytes = grown;
      this.view = new DataView(grown.buffer);
    }
    return at;
  }
  bool(value) {
    this.view.setUint8(this.reserve(1), value ? 1 : 0);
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
    const value = this.view[get](this.at, true);
    this.at += size;
    return value;
  };
  Writer.prototype[name] = function (value) {
    this.view[set](this.reserve(size), value, true);
  };
}

/** The block of what `write` writes, which the caller frees with `penta_web_buffer_free` after its call. */
function pass(write) {
  const writer = new Writer();
  write(writer);
  const block = wasm.penta_web_buffer_alloc(writer.length);
  new Uint8Array(wasm.memory.buffer, block + prefix, writer.length).set(
    writer.bytes.subarray(0, writer.length),
  );
  return block;
}

/** What `read` makes of the block that a function gave, which is freed. */
function take(block, read) {
  try {
    const length = new DataView(wasm.memory.buffer).getUint32(block, true);
    return read(new Reader(new DataView(wasm.memory.buffer, block + prefix, length)));
  } finally {
    wasm.penta_web_buffer_free(block);
  }
}
