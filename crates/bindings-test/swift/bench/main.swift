// Times the bindings of penta-bindgen against those of uniffi for small values,
// long strings and large lists of records; best of several runs. Exits 1 if
// ours are more than 10 % slower in any. Run by scripts/bindings-test.sh bench.

import Foundation

/// The best time in milliseconds of `runs` runs of `body`.
func best(_ runs: Int, _ body: () -> Void) -> Double {
    var fastest = Double.infinity
    for _ in 0..<runs {
        let start = ContinuousClock.now
        body()
        let elapsed = ContinuousClock.now - start
        let milliseconds = Double(elapsed.components.seconds) * 1000 + Double(elapsed.components.attoseconds) / 1e15
        fastest = min(fastest, milliseconds)
    }
    return fastest
}

var slower = false

func compare(_ what: String, runs: Int = 7, uniffi: () -> Void, ours: () -> Void) {
    // Once each first, so that neither pays for setting up.
    uniffi()
    ours()
    let u = best(runs, uniffi)
    let o = best(runs, ours)
    let ratio = o / u
    if ratio > 1.1 { slower = true }
    print(String(format: "%-38@ uniffi %9.3f ms   ours %9.3f ms   ours/uniffi %.2f", what as NSString, u, o, ratio))
}

var sink = 0

let calls = 200_000
compare(
    "small: \(calls) scalar calls",
    uniffi: { for i in 0..<UInt32(calls) { sink &+= Int(benchAddU(a: i, b: 1)) } },
    ours: { for i in 0..<UInt32(calls) { sink &+= Int(benchAdd(a: i, b: 1)) } })

// What every input event and frame calls: numbers and enums without fields.
compare(
    "small: \(calls) calls of numbers and enums",
    uniffi: {
        var tool = ToolU.selection
        for i in 0..<calls { tool = benchToolU(tool: tool, x: Double(i)) }
        sink &+= tool == .selection ? 1 : 2
    },
    ours: {
        var tool = BenchTool.selection
        for i in 0..<calls { tool = benchTool(tool: tool, x: Double(i)) }
        sink &+= tool == .selection ? 1 : 2
    })

let pointU = PointU(x: 1.5, y: -2.5, id: 7)
let point = BenchPoint(x: 1.5, y: -2.5, id: 7)
compare(
    "small: \(calls) records of scalars",
    uniffi: { for _ in 0..<calls { sink &+= Int(benchPointU(p: pointU).id) } },
    ours: { for _ in 0..<calls { sink &+= Int(benchPoint(p: point).id) } })

let short = "a short title"
compare(
    "small: \(calls) short strings",
    uniffi: { for _ in 0..<calls { sink &+= benchTextU(text: short).utf8.count } },
    ours: { for _ in 0..<calls { sink &+= benchText(text: short).utf8.count } })

for (label, character) in [("ASCII", "x"), ("non-ASCII", "日")] {
    let count = label == "ASCII" ? 10_000_000 : 3_000_000
    let long = String(repeating: character, count: count)
    compare(
        "long string: \(count) \(label) characters",
        runs: 5,
        uniffi: { sink &+= benchTextU(text: long).utf8.count },
        ours: { sink &+= benchText(text: long).utf8.count })
}

let itemsU = (0..<200_000).map { ItemU(id: UInt64($0), name: "item number \($0)", value: Double($0) / 7) }
let items = (0..<200_000).map { BenchItem(id: UInt64($0), name: "item number \($0)", value: Double($0) / 7) }
compare(
    "list of \(items.count) records",
    runs: 5,
    uniffi: { sink &+= benchItemsU(items: itemsU).count },
    ours: { sink &+= benchItems(items: items).count })

if sink == 0 { print("") }
if slower {
    print("error: the bindings of penta-bindgen are more than 10 % slower than those of uniffi")
    exit(1)
}
