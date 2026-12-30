import Foundation
import Testing

@testable import penta

/// The sender against a local HTTPS server (`TLSServer`). The test root is
/// handed to it as `trusting`; the simulator trusts it as a Device would, which
/// `aCertificateTheDeviceTrustsConnects` checks.
@Suite struct URLSessionSenderTests {
    private let spool = FileManager.default.temporaryDirectory.appending(
        path: "penta-sender-tests-\(UUID().uuidString)")

    private func sender(
        connectTimeout: TimeInterval = 10, answerTimeout: TimeInterval = 30
    ) throws -> URLSessionSender {
        URLSessionSender(
            trusting: [try TLSServer.root()], connectTimeout: connectTimeout, answerTimeout: answerTimeout,
            spool: spool)
    }

    private func request(
        method: String = "GET", _ url: String, headers: [(String, String)] = [], body: String = "",
        follow: Bool = false
    ) -> TransportRequest {
        TransportRequest(
            method: method, url: url, headers: headers.map { HttpHeader(name: $0.0, value: $0.1) },
            body: Data(body.utf8), followRedirects: follow)
    }

    /// The answer's body, read and removed as the core does.
    private func read(_ answer: TransportAnswer) throws -> String {
        defer { try? FileManager.default.removeItem(atPath: answer.bodyFile) }
        return String(decoding: try Data(contentsOf: URL(fileURLWithPath: answer.bodyFile)), as: UTF8.self)
    }

    private func header(_ answer: TransportAnswer, _ name: String) -> String? {
        answer.headers.first { $0.name.lowercased() == name.lowercased() }?.value
    }

    private func leftovers() -> [String] { (try? FileManager.default.contentsOfDirectory(atPath: spool.path())) ?? [] }

    private func kind(_ error: TransportError?) -> String {
        switch error {
        case .Offline: "Offline"
        case .TimedOut: "TimedOut"
        case .Refused: "Refused"
        case .Failed: "Failed"
        case nil: "none"
        }
    }

    private func failure(_ send: () throws -> TransportAnswer) -> TransportError? {
        do { _ = try send() } catch { return error as? TransportError }
        return nil
    }

    // MARK: WebDAV methods

    @Test func sendsPropfindMkcolAndMoveWithTheirHeadersAndBody() throws {
        let server = try TLSServer { request in
            let seen =
                "\(request.method) \(request.path) depth=\(request.headers["depth"] ?? "-") "
                + "dest=\(request.headers["destination"] ?? "-") auth=\(request.headers["authorization"] ?? "-") "
                + "body=\(String(decoding: request.body, as: UTF8.self))"
            let status = ["PROPFIND": 207, "MKCOL": 201, "MOVE": 201][request.method] ?? 400
            return .answer(status: status, headers: ["ETag": "\"e1\""], body: Data(seen.utf8))
        }
        let sender = try sender()

        let propfind = try sender.send(
            request: request(
                method: "PROPFIND", server.url("/penta/"), headers: [("Depth", "1"), ("Authorization", "Basic abc")],
                body: "<propfind/>"))
        let mkcol = try sender.send(request: request(method: "MKCOL", server.url("/penta/new/")))
        let move = try sender.send(
            request: request(method: "MOVE", server.url("/a"), headers: [("Destination", server.url("/b"))]))

        #expect(propfind.status == 207)
        #expect(header(propfind, "etag") == "\"e1\"")
        #expect(
            try read(propfind) == "PROPFIND /penta/ depth=1 dest=- auth=Basic abc body=<propfind/>")
        #expect(mkcol.status == 201)
        #expect(try read(mkcol).hasPrefix("MKCOL /penta/new/"))
        #expect(move.status == 201)
        #expect(try read(move).contains("dest=\(server.url("/b"))"))
    }

    @Test func putSendsItsBody() throws {
        let server = try TLSServer { .answer(status: 201, body: $0.body) }

        let answer = try sender().send(request: request(method: "PUT", server.url("/f"), body: "contents"))

        #expect(answer.status == 201)
        #expect(try read(answer) == "contents")
    }

    @Test func everyStatusIsAnAnswer() throws {
        let server = try TLSServer { .answer(status: Int($0.path.dropFirst()) ?? 0, body: Data("x".utf8)) }
        let sender = try sender()

        for status in [200, 401, 404, 409, 500, 507] {
            let answer = try sender.send(request: request(server.url("/\(status)")))
            #expect(answer.status == UInt16(status))
            #expect(try read(answer) == "x")
        }
    }

    @Test func keepsNoCookies() throws {
        let server = try TLSServer {
            .answer(
                status: 200, headers: ["Set-Cookie": "id=1; Path=/"], body: Data(($0.headers["cookie"] ?? "none").utf8))
        }
        let sender = try sender()

        _ = try read(sender.send(request: request(server.url("/"))))
        let second = try read(sender.send(request: request(server.url("/"))))

        #expect(second == "none")
    }

    // MARK: Redirects

    @Test func aRedirectIsTheAnswerUnlessFollowed() throws {
        let server = try TLSServer {
            $0.path == "/to"
                ? .answer(status: 200, body: Data("there".utf8)) : .answer(status: 307, headers: ["Location": "/to"])
        }
        let sender = try sender()

        let notFollowed = try sender.send(request: request(server.url("/from")))
        let followed = try sender.send(request: request(server.url("/from"), follow: true))

        #expect(notFollowed.status == 307)
        #expect(header(notFollowed, "location") == "/to")
        #expect(followed.status == 200)
        #expect(try read(followed) == "there")
    }

    @Test func aRedirectKeepsItsMethodAndCredentialsOnTheSameHost() throws {
        let server = try TLSServer {
            $0.path == "/to"
                ? .answer(status: 200, body: Data("\($0.method) \($0.headers["authorization"] ?? "none")".utf8))
                : .answer(status: 307, headers: ["Location": "/to"])
        }

        let answer = try sender().send(
            request: request(
                method: "PROPFIND", server.url("/from"), headers: [("Authorization", "Basic abc")], follow: true))

        let body = try read(answer)
        #expect(body == "PROPFIND Basic abc")
    }

    @Test func aRedirectToAnotherHostDoesNotGetTheCredentials() throws {
        let server = try TLSServer {
            $0.path == "/to"
                ? .answer(
                    status: 200,
                    body: Data("\($0.host.hasPrefix("127.0.0.1")) \($0.headers["authorization"] ?? "none")".utf8))
                : .answer(
                    status: 307,
                    headers: ["Location": "https://127.0.0.1:\($0.host.split(separator: ":").last ?? "")/to"])
        }

        let answer = try sender().send(
            request: request(server.url("/from"), headers: [("Authorization", "Basic abc")], follow: true))

        #expect(try read(answer) == "true none")
    }

    @Test func aRedirectToHttpIsRefused() throws {
        let server = try TLSServer { _ in .answer(status: 302, headers: ["Location": "http://localhost/elsewhere"]) }
        let sender = try sender()

        let error = failure { try sender.send(request: request(server.url("/"), follow: true)) }

        #expect(kind(error) == "Refused")
        #expect(leftovers().isEmpty)
    }

    @Test func aPlainHttpUrlIsRefusedWithoutConnecting() throws {
        let error = failure { try sender().send(request: request("http://localhost:1/")) }

        #expect(kind(error) == "Refused")
    }

    // MARK: Failures

    @Test func aServerThatDoesNotAnswerTimesOut() throws {
        let server = try TLSServer { _ in .silence }
        let sender = try sender(answerTimeout: 0.5)

        let started = ContinuousClock.now
        let error = failure { try sender.send(request: request(server.url())) }

        #expect(kind(error) == "TimedOut")
        #expect(ContinuousClock.now - started < .seconds(5))
        #expect(leftovers().isEmpty)
    }

    @Test func aServerThatDoesNotCompleteTheHandshakeTimesOutAtConnecting() throws {
        let server = try TLSServer(certificate: nil)
        // The answer may take longer than the connection.
        let sender = try sender(connectTimeout: 0.3, answerTimeout: 30)

        let started = ContinuousClock.now
        let error = failure { try sender.send(request: request(server.url())) }

        #expect(kind(error) == "TimedOut")
        #expect(ContinuousClock.now - started < .seconds(5))
    }

    @Test func aSlowAnswerOnAnOpenConnectionIsNotCutOffAtConnecting() throws {
        let server = try TLSServer { $0.path == "/slow" ? .late(seconds: 1) : .answer(status: 204) }
        let sender = try sender(connectTimeout: 0.3)

        _ = try read(sender.send(request: request(server.url("/"))))
        let answer = try sender.send(request: request(server.url("/slow")))

        #expect(answer.status == 204)
        _ = try read(answer)
    }

    @Test func aClosedPortIsAFailure() throws {
        let port = try TLSServer().port  // closed again once the server is gone
        let sender = try sender()

        let error = failure { try sender.send(request: request("https://localhost:\(port)/")) }

        #expect(kind(error) == "Failed")
    }

    @Test func noNetworkIsOffline() {
        #expect(TransportError(URLError(.notConnectedToInternet), timedOut: false) == .Offline)
        #expect(TransportError(URLError(.dataNotAllowed), timedOut: false) == .Offline)
        #expect(TransportError(URLError(.timedOut), timedOut: false) == .TimedOut)
        #expect(TransportError(URLError(.cancelled), timedOut: true) == .TimedOut)
        #expect(TransportError(URLError(.cannotFindHost), timedOut: false) != .Offline)
    }

    // MARK: Certificates

    @Test func aCertificateNobodyVouchesForIsRefused() throws {
        let server = try TLSServer(certificate: .stranger)
        // The system alone judges: no test root, and no root signs this server.
        let sender = URLSessionSender(spool: spool)

        let error = failure { try sender.send(request: request(server.url())) }

        #expect(kind(error) == "Failed")
        #expect(leftovers().isEmpty)
    }

    @Test func aCertificateOfAnotherRootIsRefusedEvenWithTheTestRoot() throws {
        let server = try TLSServer(certificate: .stranger)
        let sender = try sender()

        let error = failure { try sender.send(request: request(server.url())) }

        #expect(kind(error) == "Failed")
    }

    @Test func aCertificateOfTheTrustedRootConnects() throws {
        let server = try TLSServer()

        let answer = try sender().send(request: request(server.url()))

        #expect(answer.status == 204)
    }

    #if targetEnvironment(simulator)
        /// `scripts/boot-sim.sh` adds the test root to the simulator's trust store.
        @Test func aCertificateTheDeviceTrustsConnects() throws {
            let server = try TLSServer()

            let answer = try URLSessionSender(spool: spool).send(request: request(server.url()))

            #expect(answer.status == 204)
        }
    #endif

    // MARK: Bodies

    @Test func aBodyOfSeveralHundredMegabytesNeverFillsMemory() throws {
        let length = 400 << 20
        let server = try TLSServer { _ in .stream(length: length) }
        let sender = try sender()
        let baseline = Footprint.now()
        let peak = Footprint.watching()

        let answer = try sender.send(request: request(server.url()))
        let growth = peak.stop() - baseline

        let size = try FileManager.default.attributesOfItem(atPath: answer.bodyFile)[.size] as? Int
        try? FileManager.default.removeItem(atPath: answer.bodyFile)
        #expect(size == length)
        // Half the body: well above what tests running alongside allocate, well below holding it whole.
        #expect(growth < length / 2, "memory grew by \(growth >> 20) MB")
    }

    @Test func theSpoolFolderHoldsOnlyTheAnswersBodyUntilItIsRemoved() throws {
        let server = try TLSServer { _ in .answer(status: 200, body: Data("x".utf8)) }

        let answer = try sender().send(request: request(server.url()))

        #expect(leftovers() == [URL(fileURLWithPath: answer.bodyFile).lastPathComponent])
        _ = try read(answer)
        #expect(leftovers().isEmpty)
    }

    @Test func leftoversOfAKilledAppGoButFreshFilesStay() throws {
        try FileManager.default.createDirectory(at: spool, withIntermediateDirectories: true)
        let old = spool.appending(path: "old")
        let fresh = spool.appending(path: "fresh")
        for file in [old, fresh] { try Data("x".utf8).write(to: file) }
        try FileManager.default.setAttributes(
            [.modificationDate: Date(timeIntervalSinceNow: -7200)], ofItemAtPath: old.path())

        _ = URLSessionSender(spool: spool)

        #expect(leftovers() == ["fresh"])
    }
}

/// The app's physical memory footprint, for the test of a large body.
private enum Footprint {
    static func now() -> Int {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
        _ = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return Int(info.phys_footprint)
    }

    /// Samples the footprint until `stop`, which returns the highest.
    final class Watcher: @unchecked Sendable {
        private let lock = NSLock()
        private var highest = Footprint.now()
        private var running = true

        init() {
            Thread.detachNewThread { [self] in
                while lock.withLock({ running }) {
                    let now = Footprint.now()
                    lock.withLock { highest = max(highest, now) }
                    Thread.sleep(forTimeInterval: 0.01)
                }
            }
        }

        func stop() -> Int {
            lock.withLock {
                running = false
                return highest
            }
        }
    }

    static func watching() -> Watcher { Watcher() }
}
