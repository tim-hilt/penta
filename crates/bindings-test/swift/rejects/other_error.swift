// expect: thrown expression type 'CocoaError' cannot be converted to error type 'Failure'
// A callback that may fail with `Failure` cannot throw another error.
import Foundation

final class Throwing: Probe, @unchecked Sendable {
    func refuse(which: UInt8) throws(Failure) { throw CocoaError(.fileNoSuchFile) }

    func bump(n: Int64) -> Int64 { n }
    func describe(scalars: Scalars, shape: Shape, tags: [String?], data: Data, maybe: UInt8?) -> String { "" }
    func echoOuter(v: Outer) -> Outer { v }
    func check(ok: Bool) throws(Failure) -> UInt32 { 0 }
    func nothing() {}
    func counters(counter: Counter, all: [Counter?]) -> [Counter] { [] }
    func addTo(counter: Counter, by: Int64) {}
}
