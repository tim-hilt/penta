import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { runInNewContext } from "node:vm";
import { setFlagsFromString } from "node:v8";
import load, {
  Counter,
  Direction,
  Holder,
  Shelf,
  type Measure,
  type Optionals,
  type Outer,
  type Pick as Choice,
  type Shape,
  type Tagged,
  echoBool,
  counters,
  echoBytes,
  echoCounters,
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
  echoTagged,
  echoString,
  echoU16,
  echoU32,
  echoU64,
  echoU8,
  echoUnit,
  clockNow,
  largestOf,
  measureEverything,
  measureWith,
  startedAt,
  failNumber,
  failUnless,
  failWith,
  growWhileRunning,
  liveAllocations,
  liveCounters,
  mixed,
  nothing,
  turn,
  total,
  turnFailing,
} from "../../../target/web-bindings-test/penta.js";

// The web backend of the bindings generator (ADR-0049) on a test-only interface, built as wasm
// by `scripts/build-web-bindings-test.sh` (part of `make web-test`). It never ships.

let memory: WebAssembly.Memory;
let loads: WebAssembly.Exports[];
beforeAll(async () => {
  const wasm = readFileSync(
    new URL("../../../target/web-bindings-test/penta_bindings_test.wasm", import.meta.url),
  );
  // Two loads that overlap, as two callers that don't know of each other make.
  loads = await Promise.all([load(wasm), load(wasm)]);
  memory = loads[0].memory as WebAssembly.Memory;
  // The first call makes the block that calls write into, which is kept: it is not a leak.
  echoString("");
});

const inner = (name: string, size = 3) => ({
  name,
  data: new Uint8Array(size).map((_, at) => at),
  tags: [name, "", "日本語"],
});

describe("loading", () => {
  it("makes one instance, also when two loads overlap, so that every caller sees one memory", () => {
    expect(loads[1]).toBe(loads[0]);
  });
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

  it("replace a lone surrogate with U+FFFD", () => {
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

describe("objects", () => {
  // Objects that a test lets go of are given up by `free()`, so that what is alive is told exactly.
  const aliveBefore = () => liveCounters();

  it("have constructors, methods and getters", () => {
    const counter = new Counter(5n, "five");
    expect(counter.value).toBe(5n);
    expect(counter.name).toBe("five");
    expect(counter.add(3n)).toBe(8n);
    expect(counter.value).toBe(8n);
    expect(() => counter.require(true)).not.toThrow();
    counter.free();
  });

  it("are made by static constructors, which may throw", () => {
    const checked = Counter.checked(2n);
    expect(checked.name).toBe("checked");
    expect(() => Counter.checked(-1n)).toThrow(new Error("invalid: negative (-1)"));
    const zero = new Counter(0n, "zero");
    expect(() => zero.require(false)).toThrow("invalid: zero (3)");
    zero.free();
    checked.free();
  });

  it("are arguments and results, alone, in optionals, lists and records", () => {
    const first = new Counter(1n, "a");
    const second = new Counter(2n, "b");
    const merged = first.merged(second, "both");
    expect(merged.value).toBe(3n);
    expect(merged.name).toBe("both");
    expect(first.isSame(first)).toBe(true);
    expect(first.isSame(second)).toBe(false);
    expect(total([first, second, merged])).toBe(6n);
    const echoed = echoCounters([first, undefined, second]);
    expect(echoed.map((c) => c?.name)).toEqual(["a", undefined, "b"]);
    expect(echoed[0]!.isSame(first)).toBe(true);
    const tagged: Tagged = echoTagged({ label: "tag", counter: merged });
    expect(tagged.label).toBe("tag");
    expect(tagged.counter.isSame(merged)).toBe(true);
    const shelf = new Shelf();
    shelf.put(first);
    shelf.put(second);
    expect(shelf.count).toBe(2);
    const at = shelf.at(1);
    expect(at?.name).toBe("b");
    expect(shelf.at(2)).toBeUndefined();
    const all = shelf.all();
    expect(all.map((c) => c.name)).toEqual(["a", "b"]);
    for (const object of [first, second, merged, tagged.counter, at, ...echoed, ...all, shelf])
      object?.free();
  });

  it("are alive in Rust until the last reference goes, free() giving up one only", () => {
    const before = aliveBefore();
    const counter = new Counter(1n, "kept");
    const shelf = new Shelf();
    shelf.put(counter);
    counter.free();
    // The shelf holds its own reference.
    expect(liveCounters()).toBe(before + 1n);
    const again = shelf.at(0)!;
    expect(again.name).toBe("kept");
    again.free();
    shelf.clear();
    expect(liveCounters()).toBe(before);
    shelf.free();
    const made = counters(3);
    expect(liveCounters()).toBe(before + 3n);
    made.forEach((c) => c.free());
    expect(liveCounters()).toBe(before);
  });

  it("are refused when used after free(), and when freed twice", () => {
    const before = aliveBefore();
    const counter = new Counter(1n, "gone");
    const other = new Counter(1n, "other");
    counter.free();
    expect(liveCounters()).toBe(before + 1n);
    expect(() => counter.free()).toThrow(new Error("Counter is freed already"));
    expect(() => counter.add(1n)).toThrow(new Error("Counter is freed and can't be used"));
    expect(() => counter.value).toThrow("Counter is freed and can't be used");
    expect(() => other.merged(counter, "x")).toThrow("Counter is freed and can't be used");
    expect(() => total([other, counter])).toThrow("Counter is freed and can't be used");
    // What was refused changed nothing, and the others still work.
    expect(other.add(1n)).toBe(2n);
    other.free();
    expect(liveCounters()).toBe(before);
  });

  it("are refused as another type, and when not made by the core", () => {
    const shelf = new Shelf();
    const counter = new Counter(1n, "c");
    expect(() => Counter.prototype.add.call(shelf, 1n)).toThrow(TypeError);
    expect(() => counter.merged(shelf as unknown as Counter, "x")).toThrow(TypeError);
    expect(() => Counter.prototype.add.call(Object.create(Counter.prototype), 1n)).toThrow(
      "Counter is freed and can't be used",
    );
    shelf.free();
    counter.free();
  });

  it("can't be called from within one of their own calls", () => {
    const counter = new Counter(1n, "busy");
    // JavaScript that runs while the call is being made: the name is read to be written.
    const sneaky = {
      get length(): number {
        expect(() => counter.add(1n)).toThrow(/Counter is in use/);
        expect(() => counter.value).toThrow(/Counter is in use/);
        expect(() => counter.free()).toThrow(/Counter is in use/);
        return 1;
      },
      charCodeAt: () => 65,
    };
    counter.merged(counter, sneaky as unknown as string).free();
    // Afterwards it works again, also after a call that threw.
    expect(counter.add(1n)).toBe(2n);
    expect(() =>
      counter.merged(counter, {
        get length(): number {
          throw new Error("x");
        },
      } as never),
    ).toThrow("x");
    expect(counter.value).toBe(2n);
    counter.free();
  });

  it("are given up by the garbage collector when they were forgotten", async () => {
    setFlagsFromString("--expose-gc");
    const collect = runInNewContext("gc") as () => void;
    const before = aliveBefore();
    expect(before).toBe(0n);
    (() => {
      for (let n = 0; n < 10; n++) new Counter(BigInt(n), "forgotten");
    })();
    for (let round = 0; round < 50 && liveCounters() > before; round++) {
      collect();
      await new Promise((resolve) => setTimeout(resolve, 5));
    }
    expect(liveCounters()).toBe(before);
  });

  it("don't leak wasm memory", () => {
    const before = liveAllocations();
    for (let round = 0; round < 50; round++) {
      const counter = new Counter(1n, "é".repeat(round));
      counter.merged(counter, "m").free();
      expect(() => Counter.checked(-1n)).toThrow(Error);
      counters(round % 5).forEach((c) => c.free());
      counter.free();
    }
    expect(liveAllocations()).toBe(before);
  });
});

describe("callbacks", () => {
  const measure = (calls: unknown[][] = []): Measure => ({
    width: (text, direction, size) => {
      calls.push(["width", text, direction, size]);
      return text.length * size;
    },
    note: (...args) => void calls.push(["note", ...args]),
    flipped: (direction, flip) => (flip ? (direction + 2) % 4 : direction),
    positive: (value) => value > 0,
    nothing: () => void calls.push(["nothing"]),
  });

  it("are called with text and numbers, and give a number", () => {
    const calls: unknown[][] = [];
    expect(measureWith(measure(calls), "héllo")).toBe(12.5);
    expect(calls).toEqual([["width", "héllo", Direction.East, 2.5]]);
  });

  it("get numbers of every width and give numbers, booleans and enums back", () => {
    const calls: unknown[][] = [];
    expect(measureEverything(measure(calls))).toBe("South East false true");
    expect(calls).toEqual([["note", 18446744073709551615n, 255, true], ["nothing"]]);
  });

  it("are refused when they lack a method", () => {
    const { width, note, flipped, positive } = measure();
    expect(() => measureWith({ width, note, flipped, positive } as Measure, "x")).toThrow(
      /expected a Measure: it has no nothing/,
    );
  });

  it("pass what they throw to the caller, and the core goes on", () => {
    const failing = {
      ...measure(),
      width: () => {
        throw new RangeError("no font");
      },
    };
    expect(() => measureWith(failing, "x")).toThrow(RangeError);
    expect(measureWith(measure(), "x")).toBe(2.5);
  });

  it("live as long as the core holds them, and are given up with it", async () => {
    setFlagsFromString("--expose-gc");
    const collect = runInNewContext("gc") as () => void;
    const later = () => new Promise((resolve) => setTimeout(resolve, 5));
    // A `WeakRef` keeps what it was read from alive to the end of the job: collect in another.
    const collected = async (weak: WeakRef<object>) => {
      for (let round = 0; round < 50; round++) {
        collect();
        await later();
        if (weak.deref() === undefined) return true;
        await later();
      }
      return false;
    };
    let object: Measure | undefined = measure();
    const weak = new WeakRef(object);
    const holder = new Holder(object);
    object = undefined;
    collect();
    await later();
    expect(holder.width("abc")).toBe(3);
    expect(weak.deref()).toBeDefined();
    await later();
    holder.free();
    expect(await collected(weak)).toBe(true);
  });

  it("don't leak wasm memory", () => {
    const before = liveAllocations();
    for (let round = 0; round < 50; round++) {
      measureWith(measure(), "é".repeat(round));
      measureEverything(measure());
    }
    expect(liveAllocations()).toBe(before);
  });
});

describe("imports and the start function", () => {
  it("run what JavaScript implements, with numbers of their own width", () => {
    expect(Math.abs(clockNow() - Date.now())).toBeLessThan(5000);
    expect(largestOf(4294967295, -3)).toBe(4294967295);
    expect(largestOf(7, 9)).toBe(9);
  });

  it("ran when the module loaded, before any call", () => {
    expect(startedAt()).toBeGreaterThan(0);
    expect(startedAt()).toBeLessThanOrEqual(Date.now());
  });
});
