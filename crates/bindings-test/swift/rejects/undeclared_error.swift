// expect: because the enclosing function is not declared 'throws'
// A callback cannot throw what its method isn't declared to: `nothing` has no `throws`.
import Foundation

final class Throwing: Probe, @unchecked Sendable {
    func nothing() { throw Failure.notFound }

    func bump(n: Int64) -> Int64 { n }
    func describe(scalars: Scalars, shape: Shape, tags: [String?], data: Data, maybe: UInt8?) -> String { "" }
    func echoOuter(v: Outer) -> Outer { v }
    func check(ok: Bool) throws(Failure) -> UInt32 { 0 }
    func refuse(which: UInt8) throws(Failure) {}
    func counters(counter: Counter, all: [Counter?]) -> [Counter] { [] }
    func addTo(counter: Counter, by: Int64) {}
}
