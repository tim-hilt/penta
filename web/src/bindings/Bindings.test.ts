import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import load, {
  Direction,
  type Optionals,
  type Outer,
  type Pick as Choice,
  type Shape,
  echoBool,
  echoBytes,
  echoDirection,
  echoDirections,
  echoF32,
  echoF64,
  echoI16,
  echoI32,
  echoI64,
  echoI8,
  echoInner,
  echoInners,
  echoListF64,
  echoListStrings,
  echoListU8,
  echoNestedLists,
  echoOptionalDirection,
  echoOptionalF64,
  echoOptionalString,
  echoOptionals,
  echoOuter,
  echoPick,
  echoScalars,
  echoShape,
  echoString,
  echoU16,
  echoU32,
  echoU64,
  echoU8,
  echoUnit,
  failNumber,
  failUnless,
  failWith,
  growWhileRunning,
  liveAllocations,
  mixed,
  nothing,
  turn,
  turnFailing,
} from "../../../target/web-bindings-test/penta.js";

// The web backend of the bindings generator (ADR-0049) on a test-only interface, built as wasm
// by `scripts/build-web-bindings-test.sh` (part of `make web-test`). It never ships.

let memory: WebAssembly.Memory;
beforeAll(async () => {
  const wasm = readFileSync(
    new URL("../../../target/web-bindings-test/penta_bindings_test.wasm", import.meta.url),
  );
  memory = (await load(wasm)).memory as WebAssembly.Memory;
  // The first call makes the block that calls write into, which is kept: it is not a leak.
  echoString("");
});

const inner = (name: string, size = 3) => ({
  name,
  data: new Uint8Array(size).map((_, at) => at),
  tags: [name, "", "日本語"],
});

describe("numbers and booleans", () => {
  it("cross as they are, at their extremes", () => {
    expect(echoBool(true)).toBe(true);
    expect(echoBool(false)).toBe(false);
    expect(echoU8(255)).toBe(255);
    expect(echoU16(65535)).toBe(65535);
    expect(echoU32(4294967295)).toBe(4294967295);
    expect(echoI8(-128)).toBe(-128);
    expect(echoI16(-32768)).toBe(-32768);
    expect(echoI32(-2147483648)).toBe(-2147483648);
    expect(echoF32(1.5)).toBe(1.5);
    expect(echoF32(0.1)).toBe(Math.fround(0.1));
    expect(echoF64(Number.MIN_VALUE)).toBe(Number.MIN_VALUE);
    expect(echoF64(-Infinity)).toBe(-Infinity);
    expect(Object.is(echoF64(-0), -0)).toBe(true);
    expect(echoF64(NaN)).toBeNaN();
  });

  it("are a BigInt above 32 bits, and no number can stand for them", () => {
    expect(echoU64(2n ** 64n - 1n)).toBe(2n ** 64n - 1n);
    expect(echoI64(-(2n ** 63n))).toBe(-(2n ** 63n));
    expect(echoI64(2n ** 53n + 1n)).toBe(2n ** 53n + 1n);
  });
});

describe("text and bytes", () => {
  it("round-trip every script, the empty string and a NUL", () => {
    for (const text of ["", "plain", "é", "日本語", "🇩🇪 😀", "a\0b", "x".repeat(1000) + "é"]) {
      expect(echoString(text)).toBe(text);
    }
  });

  it("replace a lone surrogate with U+FFFD, as the string conversion of wasm-bindgen did", () => {
    expect(echoString("a\ud800b")).toBe("a\ufffdb");
    expect(echoString("\udc00")).toBe("\ufffd");
    expect(echoString("😀\ud83d")).toBe("😀\ufffd");
  });

  it("are long without being cut", () => {
    const ascii = "x".repeat(5_000_000);
    expect(echoString(ascii)).toBe(ascii);
    const wide = "日".repeat(1_000_000);
    expect(echoString(wide)).toBe(wide);
    const bytes = new Uint8Array(8_000_000).map((_, at) => at);
    expect(echoBytes(bytes)).toEqual(bytes);
  });

  it("give bytes that are a copy, not a view of the memory", () => {
    const first = echoBytes(new Uint8Array([1, 2, 3]));
    echoBytes(new Uint8Array([9, 9, 9]));
    expect(first).toEqual(new Uint8Array([1, 2, 3]));
    expect(first.buffer).not.toBe(memory.buffer);
  });
});

describe("lists and optionals", () => {
  it("round-trip lists of numbers, text and lists", () => {
    expect(echoListU8([])).toEqual([]);
    expect(echoListU8([0, 255])).toEqual([0, 255]);
    expect(echoListF64([1.5, -0, Infinity])).toEqual([1.5, -0, Infinity]);
    expect(echoListStrings(["", "é", "日本"])).toEqual(["", "é", "日本"]);
    const nested = [["a", undefined], undefined, []];
    expect(echoNestedLists(nested)).toEqual(nested);
  });

  it("keep nothing as undefined", () => {
    expect(echoOptionalString(undefined)).toBeUndefined();
    expect(echoOptionalString("")).toBe("");
    expect(echoOptionalF64(undefined)).toBeUndefined();
    expect(echoOptionalF64(0)).toBe(0);
  });

  it("round-trip an optional of every kind of type, each alone", () => {
    const none: Optionals = {
      flag: undefined,
      tiny: undefined,
      small: undefined,
      medium: undefined,
      large: undefined,
      signedTiny: undefined,
      signedSmall: undefined,
      signedMedium: undefined,
      signedLarge: undefined,
      narrow: undefined,
      wide: undefined,
      text: undefined,
      data: undefined,
      inner: undefined,
      shape: undefined,
      list: undefined,
    };
    expect(echoOptionals(none)).toEqual(none);
    const some: Optionals = {
      flag: false,
      tiny: 0,
      small: 0,
      medium: 0,
      large: 0n,
      signedTiny: -128,
      signedSmall: -32768,
      signedMedium: -2147483648,
      signedLarge: -(2n ** 63n),
      narrow: -0.5,
      wide: Infinity,
      text: "",
      data: new Uint8Array(),
      inner: inner("o"),
      shape: { tag: "Circle", radius: 1 },
      list: [],
    };
    expect(echoOptionals(some)).toEqual(some);
    for (const key of Object.keys(some) as (keyof Optionals)[]) {
      const one = { ...none, [key]: some[key] };
      expect(echoOptionals(one)).toEqual(one);
    }
  });
});

describe("records and enums", () => {
  it("give records as frozen plain objects", () => {
    const back = echoInner(inner("n"));
    expect(Object.isFrozen(back)).toBe(true);
    expect(back).not.toHaveProperty("free");
    expect(echoUnit({})).toEqual({});
    expect(echoInners([])).toEqual([]);
    const items = Array.from({ length: 1000 }, (_, at) => inner(`item ${at}`, at % 5));
    expect(echoInners(items)).toEqual(items);
  });

  it("round-trip records of numbers", () => {
    const scalars = {
      flag: true,
      tiny: 255,
      small: 65535,
      medium: 4294967295,
      large: 2n ** 64n - 1n,
      signedTiny: -128,
      signedSmall: -32768,
      signedMedium: -2147483648,
      signedLarge: -(2n ** 63n),
      narrow: 1.5,
      wide: -2.5,
    };
    expect(echoScalars(scalars)).toEqual(scalars);
  });

  it("round-trip enums with fields as a tag and their fields", () => {
    const shapes: Shape[] = [
      { tag: "Empty" },
      { tag: "Circle", radius: 2.5 },
      { tag: "Labeled", label: "é", tags: ["a", undefined] },
      { tag: "Group", members: [{ tag: "Empty" }, { tag: "Group", members: [] }] },
    ];
    for (const shape of shapes) {
      const back = echoShape(shape);
      expect(back).toEqual(shape);
      expect(Object.isFrozen(back)).toBe(true);
    }
    const picks: Choice[] = [
      { tag: "Nothing" },
      { tag: "Number", field0: 7 },
      { tag: "Named", field0: "n" },
      { tag: "Pair", field0: shapes[1], field1: ["x"] },
      { tag: "Pair", field0: shapes[0], field1: undefined },
    ];
    for (const pick of picks) {
      expect(echoPick(pick)).toEqual(pick);
    }
  });

  it("round-trip records that hold everything", () => {
    const outer: Outer = {
      id: 2n ** 40n,
      inner: inner("i"),
      maybe: undefined,
      items: [inner("a"), undefined],
      shape: { tag: "Circle", radius: 1 },
      shapes: [{ tag: "Empty" }],
      matrix: [[1, 2], [], [3]],
    };
    expect(echoOuter(outer)).toEqual(outer);
    expect(echoOuter({ ...outer, maybe: inner("m") }).maybe).toEqual(inner("m"));
  });

  it("keep the TypeScript form of an enum without fields: a number, and its name", () => {
    expect(Direction.North).toBe(0);
    expect(Direction[2]).toBe("South");
    expect(turn(Direction.West, 1)).toBe(Direction.North);
    expect(echoDirection(Direction.East)).toBe(Direction.East);
    expect(echoDirections([Direction.West, Direction.North])).toEqual([
      Direction.West,
      Direction.North,
    ]);
    expect(echoOptionalDirection(undefined)).toBeUndefined();
    expect(echoOptionalDirection(Direction.North)).toBe(Direction.North);
    expect(turnFailing(Direction.North, true)).toBe(Direction.East);
  });
});

describe("calls", () => {
  it("take numbers and other values together, in any order", () => {
    expect(mixed(1, "é", -2n, new Uint8Array(4), true)).toBe("1 é -2 4 true");
    expect(nothing()).toBeUndefined();
  });

  it("throw an Error with the message of the core's error", () => {
    expect(failUnless(true, "ok")).toBe("ok");
    expect(() => failUnless(false, "no")).toThrow(new Error("invalid: no (3)"));
    expect(() => failWith(0)).toThrow(new Error("not found"));
    expect(() => failWith(1)).toThrow("invalid: invalid ✗ (-1)");
    expect(() => failWith(2)).toThrow(/^nested: Some\(/);
    expect(() => failWith(3)).not.toThrow();
    expect(failNumber(true)).toBe(7);
    expect(() => failNumber(false)).toThrow(Error);
    expect(() => turnFailing(Direction.North, false)).toThrow("not found");
  });
});

describe("wasm memory", () => {
  const alive = () => liveAllocations();

  it("is given back: every call leaves the allocations as they were", () => {
    const before = alive();
    for (let round = 0; round < 50; round++) {
      echoString("é".repeat(round));
      echoBytes(new Uint8Array(round));
      echoOuter({
        id: 1n,
        inner: inner("x"),
        maybe: inner("y"),
        items: [undefined, inner("z")],
        shape: { tag: "Group", members: [{ tag: "Circle", radius: 1 }] },
        shapes: [],
        matrix: [[round]],
      });
      echoNestedLists([["a"], undefined]);
      echoScalars({
        flag: true,
        tiny: 1,
        small: 1,
        medium: 1,
        large: 1n,
        signedTiny: 1,
        signedSmall: 1,
        signedMedium: 1,
        signedLarge: 1n,
        narrow: 1,
        wide: 1,
      });
      expect(() => failUnless(false, "x".repeat(round))).toThrow(Error);
      expect(() => failWith(2)).toThrow(Error);
      mixed(1, "t", 2n, new Uint8Array(round), false);
    }
    expect(alive()).toBe(before);
  });

  it("is given back when a call throws, and for the largest values", () => {
    const before = alive();
    expect(() => failWith(1)).toThrow(Error);
    echoString("x".repeat(3_000_000));
    echoListF64(Array.from({ length: 200_000 }, (_, at) => at / 3));
    expect(alive()).toBe(before);
  });

  it("can grow during a call, and the views are renewed", () => {
    const before = memory.buffer;
    // The memory grows while the call runs, after the arguments were written and before the
    // result is read: a view kept from before would be detached by then.
    const text = growWhileRunning("é grows", 64);
    expect(text).toBe("é grows");
    expect(memory.buffer).not.toBe(before);
    expect(memory.buffer.byteLength).toBeGreaterThan(before.byteLength);
    expect(before.byteLength).toBe(0);
    // Calls after it use the new buffer, for passing and for reading.
    expect(echoString("again é")).toBe("again é");
    expect(echoInner(inner("after"))).toEqual(inner("after"));
    // And the other way: the memory grows while a long result is written.
    const long = "日本語".repeat(500_000);
    expect(growWhileRunning(long, 128)).toBe(long);
    expect(echoString(long)).toBe(long);
  });

  it("is not kept by what it gave: a result stays whole after the memory grew", () => {
    const kept = echoInner(inner("kept", 10));
    growWhileRunning("x", 32);
    expect(kept).toEqual(inner("kept", 10));
  });
});
