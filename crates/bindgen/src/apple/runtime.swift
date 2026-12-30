// The Swift runtime of the Apple backend (ADR-0049): the one place with unsafe
// code on this side. The generated code only calls what is here. The layout of
// the bytes is described in `runtime.rs`.

/// What is wrong with bytes that don't decode.
enum WireMalformed: Error, Equatable {
    /// The bytes end before the value does.
    case truncated
    /// A boolean, optional or variant that isn't one of the possible.
    case badTag
    /// Bytes are left after the value.
    case trailing
}

/// Collects what is written for the core.
struct WireWriter {
    private(set) var bytes: [UInt8] = []
    /// Whether an object that is written is given to Rust as a reference of its own, as in the
    /// result of a callback, which Rust takes over; else Rust only borrows it for the call.
    let givesObjects: Bool

    init(givesObjects: Bool = false) {
        self.givesObjects = givesObjects
        bytes.reserveCapacity(64)
    }

    mutating func put<T: FixedWidthInteger>(_ value: T) {
        withUnsafeBytes(of: value.littleEndian) { bytes.append(contentsOf: $0) }
    }

    mutating func put(_ value: some Sequence<UInt8>) {
        bytes.append(contentsOf: value)
    }

    /// The UTF-8 of a string, after its length.
    mutating func put(_ string: String) {
        var string = string
        string.withUTF8 {
            putLength($0.count)
            bytes.reserveCapacity(bytes.count + $0.count)
            bytes.append(contentsOf: $0)
        }
    }

    /// Bytes, after their length.
    mutating func put(_ data: Data) {
        putLength(data.count)
        bytes.reserveCapacity(bytes.count + data.count)
        data.withUnsafeBytes { bytes.append(contentsOf: $0) }
    }

    mutating func putLength(_ length: Int) {
        put(UInt32(exactly: length)!)
    }

    /// The bytes as pointer and length, for the time of `body`; the pointer is nil for none.
    func withBytes<R>(_ body: (UnsafePointer<UInt8>?, UInt64) -> R) -> R {
        bytes.withUnsafeBufferPointer { body($0.baseAddress, UInt64($0.count)) }
    }
}

/// Reads values from the front of bytes; every read is checked against the end.
struct WireReader {
    private let base: UnsafeRawBufferPointer
    private var position = 0

    init(_ base: UnsafeRawBufferPointer) {
        self.base = base
    }

    var remaining: Int { base.count - position }

    mutating func take(_ count: Int) throws -> UnsafeRawBufferPointer {
        guard count >= 0, count <= remaining else { throw WireMalformed.truncated }
        defer { position += count }
        return UnsafeRawBufferPointer(rebasing: base[position..<position + count])
    }

    mutating func get<T: FixedWidthInteger>(_: T.Type) throws -> T {
        let bytes = try take(MemoryLayout<T>.size)
        return T(littleEndian: bytes.loadUnaligned(as: T.self))
    }

    mutating func getLength() throws -> Int {
        Int(try get(UInt32.self))
    }

    /// The index of an enum's variant, below `count`.
    mutating func getVariant(below count: UInt32) throws -> UInt32 {
        let index = try get(UInt32.self)
        guard index < count else { throw WireMalformed.badTag }
        return index
    }

    func finish() throws {
        guard remaining == 0 else { throw WireMalformed.trailing }
    }
}

/// A type that crosses the boundary in the bytes of a buffer.
protocol Wire {
    func write(to writer: inout WireWriter)
    static func read(from reader: inout WireReader) throws -> Self
    /// How a list of these is written and read: the elements one after the other; bytes at once.
    static func writeAll(_ items: [Self], to writer: inout WireWriter)
    static func readAll(_ count: Int, from reader: inout WireReader) throws -> [Self]
}

extension Wire {
    static func writeAll(_ items: [Self], to writer: inout WireWriter) {
        for item in items { item.write(to: &writer) }
    }

    /// Never reserves more than the bytes left can hold.
    static func readAll(_ count: Int, from reader: inout WireReader) throws -> [Self] {
        var items: [Self] = []
        items.reserveCapacity(min(count, reader.remaining))
        for _ in 0..<count { items.append(try read(from: &reader)) }
        return items
    }
}

extension Wire where Self: FixedWidthInteger {
    func write(to writer: inout WireWriter) { writer.put(self) }
    static func read(from reader: inout WireReader) throws -> Self { try reader.get(Self.self) }
}

extension UInt16: Wire {}
extension UInt32: Wire {}
extension UInt64: Wire {}
extension Int8: Wire {}
extension Int16: Wire {}
extension Int32: Wire {}
extension Int64: Wire {}

extension UInt8: Wire {
    static func writeAll(_ items: [UInt8], to writer: inout WireWriter) { writer.put(items) }

    static func readAll(_ count: Int, from reader: inout WireReader) throws -> [UInt8] {
        [UInt8](try reader.take(count))
    }
}

extension Float: Wire {
    func write(to writer: inout WireWriter) { writer.put(bitPattern) }
    static func read(from reader: inout WireReader) throws -> Float {
        Float(bitPattern: try reader.get(UInt32.self))
    }
}

extension Double: Wire {
    func write(to writer: inout WireWriter) { writer.put(bitPattern) }
    static func read(from reader: inout WireReader) throws -> Double {
        Double(bitPattern: try reader.get(UInt64.self))
    }
}

extension Bool: Wire {
    func write(to writer: inout WireWriter) { writer.put(UInt8(self ? 1 : 0)) }
    static func read(from reader: inout WireReader) throws -> Bool {
        switch try reader.get(UInt8.self) {
        case 0: false
        case 1: true
        default: throw WireMalformed.badTag
        }
    }
}

extension String: Wire {
    func write(to writer: inout WireWriter) {
        writer.put(self)
    }

    static func read(from reader: inout WireReader) throws -> String {
        decodeText(try reader.take(try reader.getLength()))
    }
}

extension Data: Wire {
    func write(to writer: inout WireWriter) {
        writer.put(self)
    }

    static func read(from reader: inout WireReader) throws -> Data {
        Data(try reader.take(try reader.getLength()))
    }
}

extension Optional: Wire where Wrapped: Wire {
    func write(to writer: inout WireWriter) {
        switch self {
        case nil: false.write(to: &writer)
        case let value?:
            true.write(to: &writer)
            value.write(to: &writer)
        }
    }

    static func read(from reader: inout WireReader) throws -> Wrapped? {
        try Bool.read(from: &reader) ? try Wrapped.read(from: &reader) : nil
    }
}

extension Array: Wire where Element: Wire {
    func write(to writer: inout WireWriter) {
        writer.putLength(count)
        Element.writeAll(self, to: &writer)
    }

    static func read(from reader: inout WireReader) throws -> [Element] {
        try Element.readAll(try reader.getLength(), from: &reader)
    }
}

private func decodeText(_ bytes: UnsafeRawBufferPointer) -> String {
    String(
        decoding: UnsafeBufferPointer(start: bytes.baseAddress?.assumingMemoryBound(to: UInt8.self), count: bytes.count),
        as: UTF8.self)
}

/// What a function that gave a buffer back leaves of it: it is read, and freed
/// exactly once, whatever the reading does. A buffer that doesn't read as the
/// interface says is a bug in the core, and ends the app like a panic does.
private func decode<T>(_ buffer: penta_Buffer, _ read: (inout WireReader) throws -> T) -> T {
    defer { penta_buffer_free(buffer) }
    var reader = WireReader(UnsafeRawBufferPointer(start: buffer.ptr, count: Int(buffer.len)))
    do {
        let value = try read(&reader)
        try reader.finish()
        return value
    } catch {
        fatalError("the core gave a buffer that is not as its interface says: \(error)")
    }
}

/// The value in the buffer of a function that gave one back.
func take<T: Wire>(_ buffer: penta_Buffer) -> T {
    decode(buffer) { try T.read(from: &$0) }
}

/// The text that is the whole buffer of a function that gave a string back.
func takeText(_ buffer: penta_Buffer) -> String {
    defer { penta_buffer_free(buffer) }
    return decodeText(UnsafeRawBufferPointer(start: buffer.ptr, count: Int(buffer.len)))
}

/// The bytes that are the whole buffer of a function that gave bytes back.
func takeBytes(_ buffer: penta_Buffer) -> Data {
    defer { penta_buffer_free(buffer) }
    return Data(UnsafeRawBufferPointer(start: buffer.ptr, count: Int(buffer.len)))
}

/// The value in the buffer of a function that may fail, or its error, thrown.
func takeThrowing<T: Wire, E: Wire & Error>(_ buffer: penta_Buffer, _ error: E.Type) throws -> T {
    let result: Result<T, E> = decode(buffer) { reader in
        switch try reader.get(UInt8.self) {
        case 0: .success(try T.read(from: &reader))
        case 1: .failure(try E.read(from: &reader))
        default: throw WireMalformed.badTag
        }
    }
    return try result.get()
}

/// What a function that may fail, and gives nothing back, tells.
func takeThrowingVoid<E: Wire & Error>(_ buffer: penta_Buffer, _ error: E.Type) throws {
    let result: Result<Void, E> = decode(buffer) { reader in
        switch try reader.get(UInt8.self) {
        case 0: .success(())
        case 1: .failure(try E.read(from: &reader))
        default: throw WireMalformed.badTag
        }
    }
    try result.get()
}

/// An object of the core, which what is still bound by `uniffi` gets by its
/// handle (until ticket 22 of the zero-dependencies spec removes it). `withHandle`
/// keeps the object alive until `body` returns.
protocol Handled: AnyObject {
    var handle: UInt64 { get }
}

extension Handled {
    func withHandle<R>(_ body: (UInt64) throws -> R) rethrows -> R {
        try withExtendedLifetime(self) { try body(handle) }
    }
}

/// What Rust holds of an object that Swift implements as a callback: a retained box
/// around it, whose address is the handle.
private final class CallbackBox<T> {
    let target: T
    init(_ target: T) { self.target = target }
}

/// The handle of a new reference to `target` that Rust gives up with `callbackRelease`. `T` is
/// the protocol's existential, named so that Swift doesn't open it to the type of the object:
/// `callbackRelease` and `serveCallback` read the box as that of `T`.
func callbackHandle<T>(_ target: T, as _: T.Type) -> UInt64 {
    UInt64(UInt(bitPattern: Unmanaged.passRetained(CallbackBox<T>(target)).toOpaque()))
}

private func callbackBox<T>(_ handle: UInt64, _: T.Type) -> Unmanaged<CallbackBox<T>> {
    Unmanaged.fromOpaque(UnsafeRawPointer(bitPattern: UInt(handle))!)
}

/// Gives up the reference of `callbackHandle`; Rust calls it exactly once for each.
func callbackRelease<T>(_ handle: UInt64, _ type: T.Type) {
    callbackBox(handle, type).release()
}

/// Allocates the vtable of a kind of callback, once; it lives as long as the process.
func makeVTable<T>(_ table: T) -> UnsafePointer<T> {
    let pointer = UnsafeMutablePointer<T>.allocate(capacity: 1)
    pointer.initialize(to: table)
    return UnsafePointer(pointer)
}

/// Runs one call of Rust into a callback, from any thread: `body` reads the arguments
/// and writes the result, which is given back as a buffer that Rust frees. Rust keeps
/// its reference to the callback for the call. Whatever the callback may throw is
/// written by `body` as its result, so that nothing leaves it; arguments that don't read
/// as the interface says are a bug in the core, and end the app like a panic.
func serveCallback<T>(
    _ handle: UInt64, _ args: UnsafePointer<UInt8>?, _ length: UInt64, _ type: T.Type,
    _ body: (T, inout WireReader, inout WireWriter) throws -> Void
) -> penta_Buffer {
    let target = callbackBox(handle, type).takeUnretainedValue().target
    var reader = WireReader(UnsafeRawBufferPointer(start: args, count: Int(length)))
    var writer = WireWriter(givesObjects: true)
    do {
        try body(target, &reader, &writer)
        try reader.finish()
    } catch {
        fatalError("the core gave arguments that are not as its interface says: \(error)")
    }
    return writer.withBytes { penta_buffer_copy($0, $1) }
}
