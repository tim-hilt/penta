import Foundation
import Network
import Security
import Testing

/// A local HTTPS server for the tests of the sender, answering as its handler
/// says. Its certificate is signed by the test root in `Fixtures/tls`.
final class TLSServer: @unchecked Sendable {
    struct Request: Sendable {
        let method: String
        let path: String
        /// Names in lower case.
        let headers: [String: String]
        let body: Data
        var host: String { headers["host"] ?? "" }
    }

    enum Reply: Sendable {
        case answer(status: Int, headers: [String: String] = [:], body: Data = Data())
        /// `length` bytes of zeros, sent as they are written, never held whole.
        case stream(length: Int)
        /// Takes the request and never answers.
        case silence
        /// Answers 204 after `seconds`.
        case late(seconds: TimeInterval)
    }

    enum Certificate: String {
        case trusted = "server.p12"
        case stranger = "stranger.p12"
    }

    static let fixtures = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appending(path: "Fixtures/tls")

    /// The test root, to hand to the sender as `trusting`.
    static func root() throws -> SecCertificate {
        let data = try Data(contentsOf: fixtures.appending(path: "root.cer"))
        return try #require(SecCertificateCreateWithData(nil, data as CFData))
    }

    private let listener: NWListener
    private let queue = DispatchQueue(label: "TLSServer")
    private let handler: @Sendable (Request) -> Reply
    private(set) var port: UInt16 = 0

    /// `certificate` nil: plain TCP that accepts and says nothing, so that a TLS handshake never ends.
    init(
        certificate: Certificate? = .trusted,
        handler: @escaping @Sendable (Request) -> Reply = { _ in .answer(status: 204) }
    )
        throws
    {
        self.handler = handler
        let parameters: NWParameters
        if let certificate {
            let tls = NWProtocolTLS.Options()
            sec_protocol_options_set_local_identity(tls.securityProtocolOptions, try Self.identity(certificate))
            parameters = NWParameters(tls: tls)
        } else {
            parameters = .tcp
        }
        parameters.requiredInterfaceType = .loopback
        listener = try NWListener(using: parameters, on: .any)
        let ready = DispatchSemaphore(value: 0)
        let failure = Locked<NWError?>(nil)
        listener.stateUpdateHandler = {
            switch $0 {
            case .ready: ready.signal()
            case .failed(let error):
                failure.set(error)
                ready.signal()
            default: break
            }
        }
        listener.newConnectionHandler = { [weak self] in self?.accept($0, silent: certificate == nil) }
        listener.start(queue: queue)
        ready.wait()
        if let error = failure.get() { throw error }
        port = try #require(listener.port?.rawValue)
    }

    deinit { listener.cancel() }

    func stop() { listener.cancel() }

    /// An https URL for `path`, on `host` (`localhost` or `127.0.0.1`, both in the certificate).
    func url(_ path: String = "/", host: String = "localhost") -> String { "https://\(host):\(port)\(path)" }

    private static func identity(_ certificate: Certificate) throws -> sec_identity_t {
        let data = try Data(contentsOf: fixtures.appending(path: certificate.rawValue))
        var options: [String: Any] = [kSecImportExportPassphrase as String: "penta"]
        #if os(macOS)
            options[kSecImportToMemoryOnly as String] = true
        #endif
        var items: CFArray?
        let status = SecPKCS12Import(data as CFData, options as CFDictionary, &items)
        try #require(status == errSecSuccess, "PKCS#12 import failed: \(status)")
        let item = try #require((items as? [[String: Any]])?.first)
        let identity = item[kSecImportItemIdentity as String] as! SecIdentity
        return try #require(sec_identity_create(identity))
    }

    // MARK: Connections

    private func accept(_ connection: NWConnection, silent: Bool) {
        connection.start(queue: queue)
        guard !silent else { return }
        receive(on: connection, buffer: Data())
    }

    private func receive(on connection: NWConnection, buffer: Data) {
        connection.receive(minimumIncompleteLength: 1, maximumLength: 1 << 20) { [self] data, _, isComplete, error in
            var buffer = buffer
            buffer.append(data ?? Data())
            if let request = Self.parse(buffer) {
                reply(to: request, on: connection)
            } else if error != nil || isComplete {
                connection.cancel()
            } else {
                receive(on: connection, buffer: buffer)
            }
        }
    }

    /// The request, once its head and its whole body are in `buffer`.
    private static func parse(_ buffer: Data) -> Request? {
        guard let end = buffer.range(of: Data("\r\n\r\n".utf8)) else { return nil }
        let head = String(decoding: buffer[..<end.lowerBound], as: UTF8.self).components(separatedBy: "\r\n")
        let line = head[0].split(separator: " ")
        guard line.count >= 2 else { return nil }
        var headers: [String: String] = [:]
        for field in head.dropFirst() {
            guard let colon = field.firstIndex(of: ":") else { continue }
            headers[field[..<colon].lowercased()] = field[field.index(after: colon)...].trimmingCharacters(
                in: .whitespaces)
        }
        let body = buffer[end.upperBound...]
        guard body.count >= (Int(headers["content-length"] ?? "") ?? 0) else { return nil }
        return Request(method: String(line[0]), path: String(line[1]), headers: headers, body: Data(body))
    }

    private func reply(to request: Request, on connection: NWConnection) {
        switch handler(request) {
        case .silence:
            break
        case .late(let seconds):
            queue.asyncAfter(deadline: .now() + seconds) { [self] in
                send(status: 204, headers: [:], body: Data(), on: connection)
            }
        case .answer(let status, let headers, let body):
            send(status: status, headers: headers, body: body, on: connection)
        case .stream(let length):
            let head = "HTTP/1.1 200 Test\r\nConnection: close\r\nContent-Length: \(length)\r\n\r\n"
            connection.send(content: Data(head.utf8), completion: .contentProcessed { _ in })
            stream(length, on: connection)
        }
    }

    /// Sends an answer and keeps the connection open for the next request, as
    /// real servers do.
    private func send(status: Int, headers: [String: String], body: Data, on connection: NWConnection) {
        var head = "HTTP/1.1 \(status) Test\r\nContent-Length: \(body.count)\r\n"
        for (name, value) in headers { head += "\(name): \(value)\r\n" }
        connection.send(
            content: Data(head.utf8) + Data("\r\n".utf8) + body,
            completion: .contentProcessed { [self] error in
                if error == nil { receive(on: connection, buffer: Data()) } else { connection.cancel() }
            })
    }

    private func stream(_ remaining: Int, on connection: NWConnection) {
        guard remaining > 0 else { return connection.cancel() }
        let chunk = min(remaining, 1 << 20)
        connection.send(
            content: Data(count: chunk),
            completion: .contentProcessed { [self] error in
                if error == nil { stream(remaining - chunk, on: connection) } else { connection.cancel() }
            })
    }
}

/// A value that several threads read and write.
private final class Locked<Value>: @unchecked Sendable {
    private let lock = NSLock()
    private var value: Value
    init(_ value: Value) { self.value = value }
    func get() -> Value { lock.withLock { value } }
    func set(_ new: Value) { lock.withLock { value = new } }
}
