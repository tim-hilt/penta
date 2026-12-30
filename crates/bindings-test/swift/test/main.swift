// Round-trips every kind of value of interface/test.bind through Rust and back,
// then checks that no allocation of Rust is left. Run by scripts/bindings-test.sh.

import Foundation

var failures = 0

func expect(_ condition: @autoclosure () -> Bool, _ what: String, line: Int = #line) {
    if !condition() {
        failures += 1
        print("FAIL line \(line): \(what)")
    }
}

func expectEqual<T: Equatable>(_ found: T, _ wanted: T, line: Int = #line) {
    if found != wanted {
        failures += 1
        print("FAIL line \(line): found \(found), wanted \(wanted)")
    }
}

func expectThrows<E: Error & Equatable>(_ error: E, line: Int = #line, _ body: () throws -> Void) {
    do {
        try body()
        failures += 1
        print("FAIL line \(line): nothing was thrown, wanted \(error)")
    } catch let found as E {
        expectEqual(found, error, line: line)
    } catch {
        failures += 1
        print("FAIL line \(line): threw \(error), wanted \(error)")
    }
}

let words = ["", "a", "héllo", "日本語", "🇩🇪 👨‍👩‍👧 𝔘𝔫𝔦", "nul \0 inside", "line\r\nbreak", String(repeating: "ab", count: 1000)]

func scalars() {
    for v in [false, true] { expectEqual(echoBool(v: v), v) }
    for v in [UInt8.min, 1, 127, 128, .max] { expectEqual(echoU8(v: v), v) }
    for v in [UInt16.min, 1, 0x7FFF, 0x8000, .max] { expectEqual(echoU16(v: v), v) }
    for v in [UInt32.min, 1, 0x7FFF_FFFF, 0x8000_0000, .max] { expectEqual(echoU32(v: v), v) }
    for v in [UInt64.min, 1, 0x7FFF_FFFF_FFFF_FFFF, 0x8000_0000_0000_0000, .max] { expectEqual(echoU64(v: v), v) }
    for v in [Int8.min, -1, 0, 1, .max] { expectEqual(echoI8(v: v), v) }
    for v in [Int16.min, -1, 0, 1, .max] { expectEqual(echoI16(v: v), v) }
    for v in [Int32.min, -1, 0, 1, .max] { expectEqual(echoI32(v: v), v) }
    for v in [Int64.min, -1, 0, 1, .max] { expectEqual(echoI64(v: v), v) }
    for v in [Float.leastNonzeroMagnitude, .greatestFiniteMagnitude, -.infinity, .infinity, 0, 1.5] {
        expectEqual(echoF32(v: v), v)
    }
    for v in [Double.leastNonzeroMagnitude, .greatestFiniteMagnitude, -.infinity, .infinity, 0, 1.5] {
        expectEqual(echoF64(v: v), v)
    }
    expect(echoF32(v: .nan).isNaN, "f32 NaN")
    expect(echoF64(v: .nan).isNaN, "f64 NaN")
    expectEqual(echoF64(v: -0.0).sign, .minus)
}

let extremes = Scalars(
    flag: true, tiny: .max, small: .max, medium: .max, large: .max, signedTiny: .min, signedSmall: .min,
    signedMedium: .min, signedLarge: .min, narrow: .greatestFiniteMagnitude, wide: -.infinity)

func records() {
    expectEqual(echoScalars(v: extremes), extremes)
    let zero = Scalars(
        flag: false, tiny: 0, small: 0, medium: 0, large: 0, signedTiny: 0, signedSmall: 0, signedMedium: 0,
        signedLarge: 0, narrow: 0, wide: 0)
    expectEqual(echoScalars(v: zero), zero)
    // NaN is not equal to itself, and keeps its bits, also the ones that make it signalling.
    var nan = extremes
    nan.narrow = Float(bitPattern: 0x7F80_0001)
    nan.wide = Double(bitPattern: 0x7FF0_0000_0000_0001)
    let back = echoScalars(v: nan)
    expectEqual(back.narrow.bitPattern, 0x7F80_0001)
    expectEqual(back.wide.bitPattern, 0x7FF0_0000_0000_0001)
    expectEqual(echoUnit(v: Unit()), Unit())
}

func text() {
    for word in words {
        expectEqual(echoString(v: word), word)
        expectEqual(echoOptionalString(v: word), word)
        expectEqual(echoListStrings(v: [word, word]), [word, word])
    }
    expectEqual(echoString(v: ""), "")
    expectEqual(echoOptionalString(v: nil), nil)
    expectEqual(echoListStrings(v: []), [])
    expectEqual(echoBytes(v: Data()), Data())
    expectEqual(echoBytes(v: Data([0, 255, 0, 1])), Data([0, 255, 0, 1]))
    expectEqual(echoListU8(v: [0, 255]), [0, 255])
    expectEqual(echoListU8(v: []), [])
    expectEqual(echoListF64(v: [.infinity, -0.0, 1e300]), [.infinity, -0.0, 1e300])
    expect(echoListF64(v: [.nan])[0].isNaN, "NaN in a list")
    expectEqual(echoOptionalF64(v: nil), nil)
    expectEqual(echoOptionalF64(v: 2.5), 2.5)
    expect(echoOptionalF64(v: .nan)?.isNaN == true, "NaN in an optional")
}

func inner(_ name: String, _ size: Int = 3) -> Inner {
    Inner(name: name, data: Data((0..<size).map { UInt8(truncatingIfNeeded: $0) }), tags: [name, "", "日本"])
}

func nested() {
    expectEqual(echoNestedLists(v: []), [])
    expectEqual(echoNestedLists(v: [nil, [], [nil], ["a", nil, "日本"]]), [nil, [], [nil], ["a", nil, "日本"]])
    let shapes: [Shape] = [
        .empty, .circle(radius: 2.5), .labeled(label: "ℵ", tags: [nil, "a", ""]),
        .group(members: [.empty, .group(members: []), .circle(radius: -1)]),
    ]
    for shape in shapes { expectEqual(echoShape(v: shape), shape) }
    let picks: [Pick] = [.nothing, .number(7), .named("ℵ"), .pair(.circle(radius: 1), nil), .pair(.empty, ["a", ""])]
    for pick in picks { expectEqual(echoPick(v: pick), pick) }
    var deep = Shape.empty
    for depth in 0..<500 { deep = .group(members: [deep, .circle(radius: Double(depth))]) }
    expectEqual(echoShape(v: deep), deep)
    let outer = Outer(
        id: .max, inner: inner("x"), maybe: inner("y", 0), items: [nil, inner("z"), nil], shape: shapes[3],
        shapes: shapes, matrix: [[], [1], [.max, 0]])
    expectEqual(echoOuter(v: outer), outer)
    var empty = outer
    empty.maybe = nil
    empty.items = []
    empty.shapes = []
    empty.matrix = []
    expectEqual(echoOuter(v: empty), empty)
    expectEqual(echoInner(v: inner("", 0)), inner("", 0))
}

func optionals() {
    let none = Optionals(
        flag: nil, tiny: nil, small: nil, medium: nil, large: nil, signedTiny: nil, signedSmall: nil,
        signedMedium: nil, signedLarge: nil, narrow: nil, wide: nil, text: nil, data: nil, inner: nil,
        shape: nil, list: nil)
    expectEqual(echoOptionals(v: none), none)
    let some = Optionals(
        flag: false, tiny: 0, small: 0, medium: 0, large: 0, signedTiny: .min, signedSmall: .min,
        signedMedium: .min, signedLarge: .min, narrow: -0.5, wide: .infinity, text: "", data: Data(),
        inner: inner("o"), shape: .circle(radius: 1), list: [])
    expectEqual(echoOptionals(v: some), some)
    var full = some
    full.flag = true
    full.tiny = .max
    full.text = "日本語"
    full.list = ["a"]
    expectEqual(echoOptionals(v: full), full)
    // Every optional alone is the only one that is there.
    for index in 0..<16 {
        var one = none
        switch index {
        case 0: one.flag = true
        case 1: one.tiny = 1
        case 2: one.small = 1
        case 3: one.medium = 1
        case 4: one.large = 1
        case 5: one.signedTiny = -1
        case 6: one.signedSmall = -1
        case 7: one.signedMedium = -1
        case 8: one.signedLarge = -1
        case 9: one.narrow = 1
        case 10: one.wide = 1
        case 11: one.text = "t"
        case 12: one.data = Data([1])
        case 13: one.inner = inner("i")
        case 14: one.shape = .empty
        default: one.list = ["l"]
        }
        expectEqual(echoOptionals(v: one), one)
    }
}

/// Optionals of optionals keep which of the layers is nothing.
func nestedOptionals() {
    for value in [Nested(twice: nil), Nested(twice: .some(nil)), Nested(twice: .some(.some(0))), Nested(twice: .some(.some(9)))] {
        expectEqual(echoNested(v: value), value)
    }
}

func large() {
    let big = String(repeating: "x", count: 20_000_000)
    expectEqual(echoString(v: big), big)
    let wide = String(repeating: "日", count: 3_000_000)
    expectEqual(echoString(v: wide), wide)
    let bytes = Data((0..<50_000_000).map { UInt8(truncatingIfNeeded: $0) })
    expectEqual(echoBytes(v: bytes), bytes)
    let numbers = (0..<2_000_000).map { Double($0) / 3 }
    expectEqual(echoListF64(v: numbers), numbers)
    let items = (0..<100_000).map { inner("item \($0)", $0 % 5) }
    expectEqual(echoInners(v: items), items)
}

func plainEnums() {
    let all: [Direction] = [.north, .east, .south, .west]
    for (index, direction) in all.enumerated() {
        expectEqual(direction.rawValue, UInt32(index))
        expectEqual(echoDirection(v: direction), direction)
        expectEqual(turn(direction: direction, quarters: 1), all[(index + 1) % 4])
        expectEqual(turn(direction: direction, quarters: 7), all[(index + 7) % 4])
    }
    expectEqual(echoDirections(v: all), all)
    expectEqual(echoOptionalDirection(v: nil), nil)
    expectEqual(echoOptionalDirection(v: .south), .south)
    expectEqual(try? turnFailing(direction: .west, ok: true), .north)
    expectThrows(Failure.notFound) { _ = try turnFailing(direction: .west, ok: false) }
    // As numbers they need no buffer, so Rust allocates nothing for them.
    let before = totalAllocations()
    for _ in 0..<1000 { _ = turn(direction: .east, quarters: 2) }
    expectEqual(totalAllocations(), before)
    _ = echoDirections(v: all)
    expect(totalAllocations() > before, "a list does need a buffer")
}

func mixedParameters() {
    expectEqual(mixed(a: 7, text: "日本", b: -9, data: Data([1, 2, 3]), c: true), "7 日本 -9 3 true")
    expectEqual(mixed(a: 0, text: "", b: .min, data: Data(), c: false), "0  -9223372036854775808 0 false")
    nothing()
}

func errors() throws {
    expectEqual(try failUnless(ok: true, message: "fine ✓"), "fine ✓")
    expectThrows(Failure.invalid(message: "no ✗", code: 3)) { _ = try failUnless(ok: false, message: "no ✗") }
    expectThrows(Failure.notFound) { try failWith(which: 0) }
    expectThrows(Failure.invalid(message: "invalid ✗", code: -1)) { try failWith(which: 1) }
    expectThrows(Failure.nested(inner: Inner(name: "n", data: Data([1, 2, 3]), tags: ["t"]))) { try failWith(which: 2) }
    try failWith(which: 3)
    expectEqual(try failNumber(ok: true), 7)
    expectThrows(Failure.notFound) { _ = try failNumber(ok: false) }
}

/// Objects: lifetimes, identity, constructors that throw, and use from many threads.
func objects() throws {
    let counter = Counter(start: 5, name: "five")
    expectEqual(counter.value, 5)
    expectEqual(counter.name, "five")
    expectEqual(counter.add(by: 3), 8)
    expectEqual(counter.value, 8)
    try counter.require(ok: true)
    expectThrows(Failure.invalid(message: "five", code: 3)) { try counter.require(ok: false) }

    // A constructor may throw, and then there is no object.
    let before = liveCounters()
    expectThrows(Failure.invalid(message: "negative", code: -4)) { _ = try Counter.checked(start: -4) }
    expectEqual(try Counter.checked(start: 0).name, "checked")
    expectEqual(liveCounters(), before)

    // Lifetimes: an object lives while Swift or Rust holds a reference, and no longer.
    expectEqual(liveCounters(), before)
    var kept: Counter? = Counter(start: 1, name: "kept")
    let shelf = Shelf()
    shelf.put(counter: kept!)
    expectEqual(liveCounters(), before + 1)
    kept = nil
    expectEqual(liveCounters(), before + 1)  // Rust still holds it
    expectEqual(shelf.at(index: 0)?.name, "kept")
    expectEqual(shelf.count, 1)
    shelf.clear()
    expectEqual(liveCounters(), before)
    var dropped: Counter? = Counter(start: 1, name: "dropped")
    expectEqual(liveCounters(), before + 1)
    expectEqual(dropped?.name, "dropped")
    dropped = nil
    expectEqual(liveCounters(), before)

    // Identity: the same object comes back as the same handle, others differ.
    let other = Counter(start: 5, name: "five")
    shelf.put(counter: counter)
    shelf.put(counter: counter)
    shelf.put(counter: other)
    expectEqual(shelf.at(index: 0), counter)
    expectEqual(shelf.at(index: 1), counter)
    expect(shelf.at(index: 2) != counter, "another object")
    expectEqual(Set(shelf.all()).count, 2)
    expect(counter.isSame(other: shelf.at(index: 0)!), "the same object")
    expect(!counter.isSame(other: other), "an equal one is not the same")
    expect(shelf.at(index: 3) == nil, "no object past the end")
    expectEqual(shelf.all(), [counter, counter, other])
    shelf.clear()

    // Objects as arguments, results, fields and in optionals and lists.
    let merged = counter.merged(other: other, name: "both")
    expectEqual(merged.value, 13)
    expectEqual(merged.name, "both")
    let tagged = echoTagged(v: Tagged(label: "日本", counter: counter))
    expectEqual(tagged.label, "日本")
    expectEqual(tagged, Tagged(label: "日本", counter: counter))
    let echoed = echoCounters(v: [counter, nil, other])
    expectEqual(echoed, [counter, nil, other])
    expectEqual(echoCounters(v: []).count, 0)
    expectEqual(total(counters: [counter, other, merged]), 8 + 5 + 13)
    let made = counters(count: 100)
    expectEqual(made.map(\.value), Array(0..<100).map(Int64.init))
    expectEqual(made[42].name, "42")
    expectEqual(total(counters: made), 4950)

    // Many threads share one object, and give up their references on any thread.
    let shared = Counter(start: 0, name: "shared")
    DispatchQueue.concurrentPerform(iterations: 64) { _ in
        let mine = shared
        for _ in 0..<1000 { _ = mine.add(by: 1) }
    }
    expectEqual(shared.value, 64_000)
    let held = Shelf()
    DispatchQueue.concurrentPerform(iterations: 64) { index in
        let own = Counter(start: Int64(index), name: "own")
        held.put(counter: own)
        _ = held.at(index: 0)?.add(by: 1)
        _ = held.all().count
    }
    expectEqual(held.count, 64)
    held.clear()
    // Alive besides `counter`: other, merged, shared and the made ones.
    expectEqual(liveCounters(), before + 3 + UInt64(made.count))

    // The last reference of Swift goes while a call is still in Rust.
    let slowResult = SlowResult()
    let slow = Thread { slowResult.finish(Counter(start: 41, name: "slow").slowValue(millis: 100)) }
    slow.start()
    slowResult.wait()
    expectEqual(slowResult.value, 41)
}

/// What the core calls: counts its calls and how many of it are alive, which is on whatever thread.
final class TestProbe: Probe, @unchecked Sendable {
    private static let lock = NSLock()
    nonisolated(unsafe) private static var alive = 0
    nonisolated(unsafe) private static var released = 0

    static var live: Int { lock.withLock { alive } }
    static var totalReleased: Int { lock.withLock { released } }

    private let lock = NSLock()
    private var calls = 0
    private(set) var threads = Set<Thread>()

    init() { Self.lock.withLock { Self.alive += 1 } }

    deinit {
        Self.lock.withLock {
            Self.alive -= 1
            Self.released += 1
        }
    }

    var callCount: Int { lock.withLock { calls } }

    private func called() {
        lock.withLock {
            calls += 1
            threads.insert(Thread.current)
        }
    }

    func bump(n: Int64) -> Int64 {
        called()
        return n + 1
    }

    func describe(scalars: Scalars, shape: Shape, tags: [String?], data: Data, maybe: UInt8?) -> String {
        called()
        let tags = tags.map { $0 ?? "nil" }.joined(separator: ",")
        return "\(scalars.large) \(scalars.signedLarge) \(scalars.wide) \(shape) [\(tags)] \(data.count) \(maybe.map(String.init) ?? "nil")"
    }

    func echoOuter(v: Outer) -> Outer {
        called()
        return v
    }

    func check(ok: Bool) throws(Failure) -> UInt32 {
        called()
        guard ok else { throw .invalid(message: "no ✗", code: 9) }
        return 7
    }

    func refuse(which: UInt8) throws(Failure) {
        called()
        switch which {
        case 0: throw .notFound
        case 1: throw .invalid(message: "invalid ✗", code: -1)
        case 2: throw .nested(inner: Inner(name: "n", data: Data([1, 2, 3]), tags: ["t"]))
        default: return
        }
    }

    func nothing() { called() }

    func counters(counter: Counter, all: [Counter?]) -> [Counter] {
        called()
        return all.compactMap { $0 } + [counter]
    }

    func addTo(counter: Counter, by: Int64) {
        called()
        // Into the core and back out again, from within a call of the core.
        _ = counter.add(by: by)
        expectEqual(echoString(v: "inside ✓"), "inside ✓")
        expectEqual(Counter(start: by, name: "inside").value, by)
    }
}

/// Callbacks: every kind of value both ways, errors, objects, calls from other threads, calls back into
/// the core and release.
func callbacks() throws {
    let probe = TestProbe()
    // Whatever the static type of what is passed, a callback is called through its protocol.
    let existential: any Probe = TestProbe()
    expectEqual(probeBump(probe: existential, n: 1), 2)
    expectEqual(probeBump(probe: probe, n: 41), 42)
    expectEqual(probeBump(probe: probe, n: .min), .min + 1)
    probeNothing(probe: probe)

    // Values in and out.
    let shape = Shape.labeled(label: "ℵ", tags: [nil, "a"])
    let described = probeDescribe(
        probe: probe, scalars: extremes, shape: shape, tags: ["日本", nil, "🇩🇪", ""], data: Data([1, 2, 3]), maybe: 9)
    expectEqual(
        described,
        "18446744073709551615 -9223372036854775808 -inf labeled(label: \"ℵ\", tags: [nil, Optional(\"a\")]) [日本,nil,🇩🇪,] 3 9")
    expectEqual(
        probeDescribe(probe: probe, scalars: extremes, shape: .empty, tags: [], data: Data(), maybe: nil),
        "18446744073709551615 -9223372036854775808 -inf empty [] 0 nil")
    let outer = Outer(
        id: .max, inner: inner("x"), maybe: nil, items: [nil, inner("z", 0)], shape: .group(members: [shape]),
        shapes: [.empty, .circle(radius: 2.5)], matrix: [[], [1], [.max]])
    expectEqual(probeEchoOuter(probe: probe, v: outer), outer)
    let big = (0..<20_000).map { inner("item \($0)", $0 % 5) }
    var bigOuter = outer
    bigOuter.items = big
    expectEqual(probeEchoOuter(probe: probe, v: bigOuter), bigOuter)

    // Errors that the callback throws come back as the core's, and its values as values.
    expectEqual(try probeCheck(probe: probe, ok: true), 7)
    expectThrows(Failure.invalid(message: "no ✗", code: 9)) { _ = try probeCheck(probe: probe, ok: false) }
    expectThrows(Failure.notFound) { try probeRefuse(probe: probe, which: 0) }
    expectThrows(Failure.invalid(message: "invalid ✗", code: -1)) { try probeRefuse(probe: probe, which: 1) }
    expectThrows(Failure.nested(inner: Inner(name: "n", data: Data([1, 2, 3]), tags: ["t"]))) {
        try probeRefuse(probe: probe, which: 2)
    }
    try probeRefuse(probe: probe, which: 3)

    // Objects in both directions, and calls back into the core from within a callback.
    let before = liveCounters()
    do {
        let first = Counter(start: 1, name: "first")
        let second = Counter(start: 2, name: "second")
        let given = probeCounters(probe: probe, counter: first, all: [second, nil, first])
        expectEqual(given, [second, first, first])
        expectEqual(given.map(\.name), ["second", "first", "first"])
        probeAddTo(probe: probe, counter: first, by: 10)
        expectEqual(first.value, 11)
        expectEqual(liveCounters(), before + 2)
    }
    // What the callback gave back is released with the last reference.
    expectEqual(liveCounters(), before)

    // From many threads at once: the sum of n + 1 for n in 0..<calls, on every thread.
    let threaded = TestProbe()
    expectEqual(probeBumpThreaded(probe: threaded, threads: 16, calls: 500), 16 * (500 * 499 / 2 + 500))
    expectEqual(threaded.callCount, 16 * 500)
    expect(threaded.threads.count > 1, "the calls came from several threads")
    expect(!threaded.threads.contains(Thread.current), "and not from this one")
    // And Swift calls the core from many threads, which call back.
    let both = TestProbe()
    DispatchQueue.concurrentPerform(iterations: 16) { _ in
        expectEqual(probeBumpThreaded(probe: both, threads: 4, calls: 50), 4 * (50 * 49 / 2 + 50))
    }
    expectEqual(both.callCount, 16 * 4 * 50)

    // Release: Swift's object lives while Rust holds it, and is released once, when Rust's last reference goes.
    let released = TestProbe.totalReleased
    var live = Optional(TestProbe())
    let keeper = Keeper()
    keeper.keep(probe: live!)
    keeper.keep(probe: live!)
    expectEqual(keeper.count, 2)
    live = nil
    expectEqual(keeper.bumpAll(n: 1), 4)
    expectEqual(TestProbe.totalReleased, released)
    keeper.clear()
    expectEqual(TestProbe.totalReleased, released + 1)
    expectEqual(keeper.count, 0)
    // A probe that Rust gave up on at once, and one whose last reference goes on another thread.
    probeNothing(probe: TestProbe())
    expectEqual(TestProbe.totalReleased, released + 2)
    probeDropElsewhere(probe: TestProbe())
    expectEqual(TestProbe.totalReleased, released + 3)
    // Swift's reference goes while Rust's lives on in the keeper.
    keeper.keep(probe: TestProbe())
    expectEqual(TestProbe.totalReleased, released + 3)
    keeper.clear()
    expectEqual(TestProbe.totalReleased, released + 4)
    expectEqual(TestProbe.live, 4)  // probe, existential, threaded and both
}

final class SlowResult: @unchecked Sendable {
    private let done = DispatchSemaphore(value: 0)
    private(set) var value: Int64 = 0

    func finish(_ value: Int64) {
        self.value = value
        done.signal()
    }

    func wait() { done.wait() }
}

func reading() {
    func read<T>(_ bytes: [UInt8], _ body: (inout WireReader) throws -> T) throws -> T {
        try bytes.withUnsafeBytes {
            var reader = WireReader($0)
            return try body(&reader)
        }
    }
    func malformed<T>(_ bytes: [UInt8], _ wanted: WireMalformed, line: Int = #line, _ body: (inout WireReader) throws -> T) {
        do {
            _ = try read(bytes, body)
            failures += 1
            print("FAIL line \(line): read \(bytes)")
        } catch let found as WireMalformed {
            expectEqual(found, wanted, line: line)
        } catch {
            failures += 1
            print("FAIL line \(line): \(error)")
        }
    }
    malformed([], .truncated) { try $0.get(UInt8.self) }
    malformed([1, 2, 3], .truncated) { try $0.get(UInt32.self) }
    malformed([255, 255, 255, 255], .truncated) { try String.read(from: &$0) }
    malformed([255, 255, 255, 255], .truncated) { try [UInt64].read(from: &$0) }
    malformed([255, 255, 255, 255], .truncated) { try [UInt8].read(from: &$0) }
    malformed([255, 255, 255, 255], .truncated) { try Data.read(from: &$0) }
    malformed([2], .badTag) { try Bool.read(from: &$0) }
    malformed([2], .badTag) { try UInt8?.read(from: &$0) }
    malformed([3, 0, 0, 0], .badTag) { try $0.getVariant(below: 3) }
    malformed([1, 2], .trailing) { reader in
        _ = try reader.get(UInt8.self)
        try reader.finish()
    }
    expectEqual(try? read([1, 0, 0, 0, 0x41], { try String.read(from: &$0) }), "A")
    expectEqual(try? read([], { try [UInt8].readAll(0, from: &$0) }), [])
}

// The first calls may allocate for good, in Rust's runtime.
_ = echoString(v: "warm up")
_ = try? failNumber(ok: false)
// Rust's runtime allocates once for the first thread it starts.
_ = probeBumpThreaded(probe: TestProbe(), threads: 1, calls: 1)
let alive = liveAllocations()

scalars()
records()
text()
nested()
optionals()
nestedOptionals()
mixedParameters()
plainEnums()
try errors()
try objects()
try callbacks()
reading()
// The sanitizer of threads is slow with the 50 MB values, and they have no threads.
if !CommandLine.arguments.contains("--quick") { large() }
// Also the paths that throw: Swift frees the buffer, whatever it holds.
for _ in 0..<10_000 {
    _ = try? failUnless(ok: false, message: "message")
    _ = try? failWith(which: 2)
}
expectEqual(liveAllocations(), alive)

if failures > 0 {
    print("\(failures) failures")
    exit(1)
}
print("bindings-test: ok")
