import Foundation
import Security
import Synchronization

/// Sends the core's HTTP requests (WebDAV) through `URLSession`, and so on the
/// system's TLS and trust store (ADR-0012, ADR-0048). It keeps the promises of
/// the core's `HttpSender`:
///
/// - an ephemeral session without cookies, cache or stored credentials;
/// - 10 s to connect, 30 s of silence before the answer begins or while it
///   arrives; a transfer that makes progress has no limit. A request to a
///   server that answered this sender before may go out on an open
///   connection, which shows no sign of life until the answer begins, so it
///   gets the 30 s alone;
/// - a redirect is followed only if asked to, never to a URL that is not
///   https, and never with the `Authorization` of another host;
/// - any status is an answer, a body is spooled to a file and never held whole;
/// - certificates are judged by the system alone, App Transport Security stays
///   on. Only a test passes `trusting`, extra roots for its own server.
///
/// `send` blocks its caller's thread and needs neither the main thread nor a
/// running main loop; call it off the main thread.
final class URLSessionSender: HttpTransport, @unchecked Sendable {
    static let connectTimeout: TimeInterval = 10
    static let answerTimeout: TimeInterval = 30
    fileprivate static let maxRedirects = 10
    /// Spool files older than this are leftovers of a killed app. Not younger:
    /// another process (CLI mode) may be using the folder.
    private static let leftoverAge: TimeInterval = 3600

    /// What the app sends with; one session for all requests.
    static let shared = URLSessionSender()

    private let session: URLSession
    private let spool: URL
    private let anchors: [SecCertificate]
    private let connectTimeout: TimeInterval
    private let reached = Origins()

    init(
        trusting anchors: [SecCertificate] = [],
        connectTimeout: TimeInterval = URLSessionSender.connectTimeout,
        answerTimeout: TimeInterval = URLSessionSender.answerTimeout,
        spool: URL = FileManager.default.temporaryDirectory.appending(path: "penta-http", directoryHint: .isDirectory)
    ) {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.httpCookieStorage = nil
        configuration.httpShouldSetCookies = false
        configuration.urlCredentialStorage = nil
        configuration.urlCache = nil
        configuration.requestCachePolicy = .reloadIgnoringLocalCacheData
        // The silence allowed between two packets, not the length of a transfer.
        configuration.timeoutIntervalForRequest = answerTimeout
        configuration.timeoutIntervalForResource = 365 * 24 * 3600
        // Delegate callbacks are serial and use no run loop.
        let queue = OperationQueue()
        queue.maxConcurrentOperationCount = 1
        queue.qualityOfService = .userInitiated
        session = URLSession(configuration: configuration, delegate: nil, delegateQueue: queue)
        self.spool = spool
        self.anchors = anchors
        self.connectTimeout = connectTimeout
        Self.removeLeftovers(in: spool)
    }

    deinit { session.finishTasksAndInvalidate() }

    func send(request: TransportRequest) throws(TransportError) -> TransportAnswer {
        #if DEBUG
            precondition(!Thread.isMainThread, "URLSessionSender blocks: call it off the main thread")
        #endif
        guard let url = URL(string: request.url), url.scheme?.lowercased() == "https" else {
            throw .refused(reason: "\(request.url) is not an https URL")
        }
        var urlRequest = URLRequest(url: url)
        urlRequest.httpMethod = request.method
        for header in request.headers { urlRequest.setValue(header.value, forHTTPHeaderField: header.name) }

        do {
            try FileManager.default.createDirectory(at: spool, withIntermediateDirectories: true)
        } catch {
            throw .failed(reason: error.localizedDescription)
        }
        let file = spool.appending(path: UUID().uuidString)
        let exchange = try Exchange(
            file: file, origin: Origins.key(url), reached: reached, followsRedirects: request.followRedirects,
            anchors: anchors, connectTimeout: connectTimeout)
        let sendsBody = !request.body.isEmpty || ["POST", "PUT", "PATCH"].contains(request.method)
        let task =
            sendsBody
            ? session.uploadTask(with: urlRequest, from: request.body)
            : session.dataTask(with: urlRequest)
        task.delegate = exchange
        exchange.start(task)
        return try exchange.finish()
    }

    /// Deletes the files of requests in flight, for a process that is about to
    /// end without letting them finish. Touches no session.
    static func removeFilesInFlight() { SpoolFiles.removeAll() }

    private static func removeLeftovers(in spool: URL) {
        let files =
            (try? FileManager.default.contentsOfDirectory(
                at: spool, includingPropertiesForKeys: [.contentModificationDateKey])) ?? []
        let cutoff = Date(timeIntervalSinceNow: -leftoverAge)
        for file in files {
            let modified = (try? file.resourceValues(forKeys: [.contentModificationDateKey]))?.contentModificationDate
            if let modified, modified < cutoff { try? FileManager.default.removeItem(at: file) }
        }
    }
}

/// The origins (host and port) that have shown a sign of life to a sender.
private final class Origins: Sendable {
    private let reached = Mutex<Set<String>>([])

    static func key(_ url: URL?) -> String {
        "\(url?.host(percentEncoded: false)?.lowercased() ?? ""):\(url?.port ?? 443)"
    }

    func insert(_ origin: String) { reached.withLock { _ = $0.insert(origin) } }
    func contains(_ origin: String) -> Bool { reached.withLock { $0.contains(origin) } }
}

/// The spool files of requests in flight, process-wide.
private enum SpoolFiles {
    private static let files = Mutex<Set<URL>>([])

    static func add(_ file: URL) { files.withLock { _ = $0.insert(file) } }
    static func remove(_ file: URL) { files.withLock { _ = $0.remove(file) } }

    static func removeAll() {
        for file in files.withLock({ $0 }) { try? FileManager.default.removeItem(at: file) }
    }
}

/// One request on its way: the task's delegate, which writes the body to
/// `file` and hands the outcome to the thread waiting in `finish`.
private final class Exchange: NSObject, URLSessionDataDelegate, @unchecked Sendable {
    private let file: URL
    private let output: FileHandle
    /// Where the request went first, and the origins its sender reached.
    private let origin: String
    private let reached: Origins
    private let followsRedirects: Bool
    private let anchors: [SecCertificate]
    private let connectTimeout: TimeInterval
    private let done = DispatchSemaphore(value: 0)

    private let lock = NSLock()
    private var ended = false
    private var timedOut = false
    private var refusal: String?
    private var redirects = 0
    private var response: HTTPURLResponse?
    private var failure: Error?

    init(
        file: URL, origin: String, reached: Origins, followsRedirects: Bool, anchors: [SecCertificate],
        connectTimeout: TimeInterval
    ) throws(TransportError) {
        let path = file.path(percentEncoded: false)
        guard FileManager.default.createFile(atPath: path, contents: nil),
            let output = FileHandle(forWritingAtPath: path)
        else {
            try? FileManager.default.removeItem(at: file)
            throw .failed(reason: "cannot write to the temporary folder")
        }
        self.file = file
        self.output = output
        SpoolFiles.add(file)
        self.origin = origin
        self.reached = reached
        self.followsRedirects = followsRedirects
        self.anchors = anchors
        self.connectTimeout = connectTimeout
    }

    /// Starts `task` and gives it `connectTimeout` to show a sign of life,
    /// unless its origin has shown one before.
    func start(_ task: URLSessionTask) {
        task.resume()
        DispatchQueue.global(qos: .utility).asyncAfter(deadline: .now() + connectTimeout) { [weak task, self] in
            let giveUp = locked {
                timedOut = !ended && !reached.contains(origin)
                return timedOut
            }
            if giveUp { task?.cancel() }
        }
    }

    /// Waits for the outcome. The file stays only for an answer.
    func finish() throws(TransportError) -> TransportAnswer {
        done.wait()
        try? output.close()
        defer { SpoolFiles.remove(file) }
        do throws(TransportError) {
            if let refusal = locked({ refusal }) { throw .refused(reason: refusal) }
            if let failure = locked({ failure }) { throw TransportError(failure, timedOut: locked { timedOut }) }
            guard let response = locked({ response }) else { throw .failed(reason: "no answer") }
            let headers = response.allHeaderFields.compactMap { name, value -> HttpHeader? in
                guard let name = name as? String, let value = value as? String else { return nil }
                return HttpHeader(name: name, value: value)
            }
            return TransportAnswer(
                status: UInt16(response.statusCode), headers: headers, bodyFile: file.path(percentEncoded: false))
        } catch {
            try? FileManager.default.removeItem(at: file)
            throw error
        }
    }

    private func locked<T>(_ body: () -> T) -> T {
        lock.lock()
        defer { lock.unlock() }
        return body()
    }

    private func sawLife() { reached.insert(origin) }

    // MARK: URLSessionDataDelegate

    func urlSession(
        _ session: URLSession, task: URLSessionTask, didReceive challenge: URLAuthenticationChallenge,
        completionHandler: @escaping (URLSession.AuthChallengeDisposition, URLCredential?) -> Void
    ) {
        sawLife()
        let space = challenge.protectionSpace
        guard space.authenticationMethod == NSURLAuthenticationMethodServerTrust, !anchors.isEmpty,
            let trust = space.serverTrust
        else {
            // The system judges; credentials are sent in the header, never asked for.
            completionHandler(.performDefaultHandling, nil)
            return
        }
        // A test's own roots next to the system's.
        SecTrustSetAnchorCertificates(trust, anchors as CFArray)
        SecTrustSetAnchorCertificatesOnly(trust, false)
        if SecTrustEvaluateWithError(trust, nil) {
            completionHandler(.useCredential, URLCredential(trust: trust))
        } else {
            completionHandler(.cancelAuthenticationChallenge, nil)
        }
    }

    func urlSession(
        _ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse,
        newRequest request: URLRequest, completionHandler: @escaping (URLRequest?) -> Void
    ) {
        sawLife()
        guard followsRedirects else { return completionHandler(nil) }
        let count = locked {
            redirects += 1
            return redirects
        }
        guard let target = request.url, target.scheme?.lowercased() == "https", count <= URLSessionSender.maxRedirects
        else {
            locked { refusal = "redirect to \(request.url?.absoluteString ?? "nothing") refused" }
            return completionHandler(nil)
        }
        // The system drops `Authorization` on every redirect: put it back for the
        // host it was meant for, and for no other.
        var next = request
        let original = task.originalRequest
        let credentials =
            Origins.key(target) == origin ? original?.value(forHTTPHeaderField: "Authorization") : nil
        next.setValue(credentials, forHTTPHeaderField: "Authorization")
        completionHandler(next)
    }

    func urlSession(
        _ session: URLSession, task: URLSessionTask, didSendBodyData bytesSent: Int64,
        totalBytesSent: Int64, totalBytesExpectedToSend: Int64
    ) { sawLife() }

    func urlSession(
        _ session: URLSession, dataTask: URLSessionDataTask, didReceive response: URLResponse,
        completionHandler: @escaping (URLSession.ResponseDisposition) -> Void
    ) {
        sawLife()
        locked { self.response = response as? HTTPURLResponse }
        completionHandler(.allow)
    }

    func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didReceive data: Data) {
        do { try output.write(contentsOf: data) } catch {
            locked { failure = error }
            dataTask.cancel()
        }
    }

    func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        locked {
            ended = true
            if failure == nil { failure = error }
        }
        done.signal()
    }
}

extension TransportError {
    /// What the core is told of a request that got no answer; `timedOut` if the
    /// sender itself gave up on connecting.
    init(_ error: Error, timedOut: Bool) {
        switch (error as? URLError)?.code {
        case _ where timedOut, .timedOut: self = .timedOut
        case .notConnectedToInternet, .dataNotAllowed, .internationalRoamingOff: self = .offline
        default: self = .failed(reason: error.localizedDescription)
        }
    }
}
