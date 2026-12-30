import Foundation

@testable import penta

/// Sends what the core addresses to Google's or Microsoft's hosts to a local
/// `TLSServer` instead, through the real `URLSessionSender`.
final class LocalTransport: HttpTransport, @unchecked Sendable {
    private let sender: URLSessionSender
    private let port: UInt16

    init(port: UInt16, sender: URLSessionSender) {
        (self.port, self.sender) = (port, sender)
    }

    func send(request: TransportRequest) throws(TransportError) -> TransportAnswer {
        var local = request
        if var url = URLComponents(string: request.url) {
            (url.host, url.port) = ("localhost", Int(port))
            local.url = url.string ?? request.url
        }
        return try sender.send(request: local)
    }
}

/// Parsing and building the pieces of the fakes' protocols.
private enum Wire {
    static func form(_ data: Data) -> [String: String] {
        var parts = URLComponents()
        parts.percentEncodedQuery = String(decoding: data, as: UTF8.self)
        return query(parts)
    }

    static func query(_ parts: URLComponents) -> [String: String] {
        Dictionary(parts.queryItems?.map { ($0.name, $0.value ?? "") } ?? [], uniquingKeysWith: { $1 })
    }

    static func components(_ path: String) -> URLComponents { URLComponents(string: "https://fake" + path)! }

    static func json(_ object: Any) -> Data { try! JSONSerialization.data(withJSONObject: object) }

    static func object(_ data: Data) -> [String: Any] {
        (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
    }

    static func reply(_ status: Int, _ object: Any? = nil, headers: [String: String] = [:]) -> TLSServer.Reply {
        .answer(status: status, headers: headers, body: object.map(json) ?? Data())
    }
}

/// What the two fakes share: OAuth with refresh tokens, which can rotate or be
/// revoked, access tokens that expire, and a log of requests.
class FakeProvider: @unchecked Sendable {
    struct Seen: Sendable {
        let method: String
        let path: String
        let authorization: String?
    }

    let lock = NSLock()
    private(set) var server: TLSServer!
    private var counter = 0
    private var codes: Set<String> = []
    private var refreshTokens: Set<String> = []
    private var accessTokens: Set<String> = []
    private var rotates = false
    private var log: [Seen] = []

    /// Starts listening; the subclass's `handle` answers.
    func start() throws -> Self {
        server = try TLSServer { [unowned self] in self.answer($0) }
        return self
    }

    func stop() { server.stop() }

    func nextID(_ prefix: String) -> String {
        counter += 1
        return "\(prefix)\(counter)"
    }

    /// Requests made so far.
    var seen: [Seen] { lock.withLock { log } }

    /// Every refresh answers with a new refresh token too.
    func rotateRefreshTokens() { lock.withLock { rotates = true } }

    /// The access tokens handed out so far stop working.
    func expireAccessTokens() { lock.withLock { accessTokens.removeAll() } }

    /// The provider forgets every token: access was revoked.
    func revoke() {
        lock.withLock {
            refreshTokens.removeAll()
            accessTokens.removeAll()
        }
    }

    /// What the user's browser does at the sign-in page `url`: consents, or
    /// refuses, and ends at the redirect.
    func browser(_ url: String, consent: Bool) -> String {
        let page = URLComponents(string: url)!
        let redirect = Wire.query(page)["redirect_uri"]!
        let state = page.percentEncodedQueryItems!.first { $0.name == "state" }!.value!
        guard consent else { return "\(redirect)?error=access_denied&state=\(state)" }
        let code = lock.withLock {
            let code = nextID("code-")
            codes.insert(code)
            return code
        }
        return "\(redirect)?code=\(code)&state=\(state)"
    }

    /// The refresh tokens the provider holds.
    var heldRefreshTokens: Set<String> { lock.withLock { refreshTokens } }

    private func answer(_ request: TLSServer.Request) -> TLSServer.Reply {
        lock.withLock {
            log.append(
                Seen(method: request.method, path: request.path, authorization: request.headers["authorization"]))
            if request.method == "POST", request.path.hasSuffix("/token") { return token(request) }
            if requiresToken(request) {
                let bearer = request.headers["authorization"]?.dropFirst("Bearer ".count)
                guard let bearer, accessTokens.contains(String(bearer)) else {
                    return Wire.reply(401, ["error": "expired"])
                }
            }
            return handle(request)
        }
    }

    private func token(_ request: TLSServer.Request) -> TLSServer.Reply {
        let form = Wire.form(request.body)
        let rejected = Wire.reply(400, ["error": "invalid_grant"])
        var issued: String?
        switch form["grant_type"] {
        case "authorization_code":
            guard let code = form["code"], codes.remove(code) != nil else { return rejected }
            issued = nextID("refresh-")
            refreshTokens.insert(issued!)
        case "refresh_token":
            guard let old = form["refresh_token"], refreshTokens.contains(old) else { return rejected }
            if rotates {
                refreshTokens.remove(old)
                issued = nextID("refresh-")
                refreshTokens.insert(issued!)
            }
        default: return rejected
        }
        let access = nextID("access-")
        accessTokens.insert(access)
        var body: [String: Any] = ["access_token": access, "expires_in": 3599, "token_type": "Bearer"]
        body["refresh_token"] = issued
        return Wire.reply(200, body)
    }

    /// Whether `request` needs an access token; the subclass says no for URLs it handed out.
    func requiresToken(_ request: TLSServer.Request) -> Bool { true }

    /// Answers an API request that has a valid token. Called with the lock held.
    func handle(_ request: TLSServer.Request) -> TLSServer.Reply { Wire.reply(404) }
}

// MARK: Google Drive

/// A Google Drive that keeps its files in memory.
final class FakeGoogleDrive: FakeProvider, @unchecked Sendable {
    static let clientID = "123-abc.apps.googleusercontent.com"
    static let email = "tim@example.com"

    struct File {
        var id: String
        var name: String
        var parent: String
        var mime: String
        var data: Data
        var version = 1
    }

    private var stored: [File] = []

    var files: [File] { lock.withLock { stored } }

    /// The content of `name` in the Context folder `context` below `penta`.
    func content(of name: String, in context: String) -> Data? {
        lock.withLock {
            guard let app = stored.first(where: { $0.name == "penta" && $0.parent == "root" }),
                let folder = stored.first(where: { $0.name == context && $0.parent == app.id })
            else { return nil }
            return stored.first { $0.name == name && $0.parent == folder.id }?.data
        }
    }

    /// Puts `data` in the Context folder as if the user had.
    func add(_ name: String, in context: String, _ data: Data) {
        lock.withLock {
            let app = folder("penta", in: "root")
            stored.append(
                File(
                    id: nextID("file-"), name: name, parent: folder(context, in: app), mime: "application/json",
                    data: data))
        }
    }

    private func folder(_ name: String, in parent: String) -> String {
        if let found = stored.first(where: { $0.name == name && $0.parent == parent }) { return found.id }
        let id = nextID("folder-")
        stored.append(File(id: id, name: name, parent: parent, mime: Self.folderType, data: Data()))
        return id
    }

    private static let folderType = "application/vnd.google-apps.folder"

    private func meta(_ file: File) -> [String: Any] {
        ["id": file.id, "name": file.name, "version": String(file.version)]
    }

    override func handle(_ request: TLSServer.Request) -> TLSServer.Reply {
        let url = Wire.components(request.path)
        let query = Wire.query(url)
        switch (request.method, url.path) {
        case ("GET", "/drive/v3/about"):
            return Wire.reply(200, ["user": ["emailAddress": Self.email]])
        case ("GET", "/drive/v3/files"):
            return list(query)
        case ("POST", "/drive/v3/files"):
            let meta = Wire.object(request.body)
            let id = nextID("folder-")
            stored.append(
                File(
                    id: id, name: meta["name"] as! String, parent: (meta["parents"] as? [String])?.first ?? "root",
                    mime: meta["mimeType"] as! String, data: Data()))
            return Wire.reply(200, ["id": id])
        case ("POST", "/upload/drive/v3/files"):
            return create(request)
        case (_, let path):
            guard let i = stored.firstIndex(where: { $0.id == path.split(separator: "/").last.map(String.init) }) else {
                return Wire.reply(404)
            }
            switch request.method {
            case "GET": return .answer(status: 200, body: stored[i].data)
            case "PATCH":
                stored[i].data = request.body
                stored[i].version += 1
                return Wire.reply(200, meta(stored[i]))
            case "DELETE":
                stored.remove(at: i)
                return Wire.reply(204)
            default: return Wire.reply(405)
            }
        }
    }

    private func list(_ query: [String: String]) -> TLSServer.Reply {
        let q = query["q"] ?? ""
        let parent = q.firstMatch(of: /'([^']*)' in parents/)?.1
        let name = q.firstMatch(of: /name = '([^']*)'/)?.1
        let mime = q.firstMatch(of: /mimeType = '([^']*)'/)?.1
        let matching = stored.filter {
            $0.parent == parent.map(String.init) && (name == nil || $0.name == String(name!))
                && (mime == nil || $0.mime == String(mime!))
        }
        let size = Int(query["pageSize"] ?? "") ?? 1000
        let from = Int(query["pageToken"] ?? "") ?? 0
        var body: [String: Any] = ["files": matching.dropFirst(from).prefix(size).map(meta)]
        if from + size < matching.count { body["nextPageToken"] = String(from + size) }
        return Wire.reply(200, body)
    }

    /// `multipart/related`: the metadata, then the content.
    private func create(_ request: TLSServer.Request) -> TLSServer.Reply {
        let type = request.headers["content-type"] ?? ""
        let boundary = "--" + (type.components(separatedBy: "boundary=").last ?? "")
        let parts = String(decoding: request.body, as: UTF8.self).components(separatedBy: boundary)
        func part(_ i: Int) -> String {
            var text = parts[i].components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n")
            // "\r\n" is one Character.
            if text.hasSuffix("\r\n") { text.removeLast() }
            return text
        }
        let meta = Wire.object(Data(part(1).utf8))
        guard let parent = (meta["parents"] as? [String])?.first else {
            return .answer(status: 400, body: request.body)
        }
        guard stored.contains(where: { $0.id == parent }) else { return Wire.reply(404) }
        let id = nextID("file-")
        stored.append(
            File(
                id: id, name: meta["name"] as! String, parent: parent, mime: meta["mimeType"] as! String,
                data: Data(part(2).utf8)))
        return Wire.reply(200, ["id": id])
    }
}

// MARK: OneDrive

/// A OneDrive that keeps its app folder in memory. Downloads are redirected to a
/// URL that refuses an access token, uploads of several parts go through a
/// session at a URL that does too, as Graph's do.
final class FakeOneDrive: FakeProvider, @unchecked Sendable {
    static let clientID = "00000000-0000-0000-0000-000000000000"
    static let email = "tim@outlook.example"

    private struct Blob {
        var data: Data
        var version: Int
    }

    private var blobs: [String: Blob] = [:]
    private var versions = 0
    /// Download key → blob path.
    private var downloads: [String: String] = [:]
    /// Upload session key → blob path and what arrived.
    private var uploads: [String: (path: String, received: Data)] = [:]

    /// The content of the blob `path` ("Drawings/a.json") in the app folder.
    func content(of path: String) -> Data? { lock.withLock { blobs[path]?.data } }

    /// Puts a blob in the app folder as if the user had.
    func add(_ path: String, _ data: Data) { lock.withLock { store(path, data) } }

    var paths: [String] { lock.withLock { blobs.keys.sorted() } }

    /// Whether a token went to a URL that Graph hands out authorized already.
    var sentTokenToHandedOutURL: Bool {
        seen.contains { Self.isHandedOut($0.path) && $0.authorization != nil }
    }

    private static func isHandedOut(_ path: String) -> Bool {
        path.hasPrefix("/download/") || path.hasPrefix("/session/")
    }

    private func store(_ path: String, _ data: Data) {
        versions += 1
        blobs[path] = Blob(data: data, version: versions)
    }

    override func requiresToken(_ request: TLSServer.Request) -> Bool { !Self.isHandedOut(request.path) }

    override func handle(_ request: TLSServer.Request) -> TLSServer.Reply {
        let path = Wire.components(request.path).percentEncodedPath
        if let key = path.dropPrefix("/download/") {
            guard let blob = downloads[String(key)].flatMap({ blobs[$0] }) else { return Wire.reply(404) }
            return .answer(status: 200, body: blob.data)
        }
        if let key = path.dropPrefix("/session/") { return uploadPart(String(key), request) }
        guard let rest = path.dropPrefix("/v1.0/me/drive/special/approot") else { return Wire.reply(404) }
        if rest.isEmpty {
            return Wire.reply(
                200, ["parentReference": ["driveType": "personal"], "createdBy": ["user": ["email": Self.email]]])
        }
        // ":/Drawings:/children", ":/Drawings/a.json:/content", ":/Drawings/a.json"
        let (blob, action) = rest.dropFirst(2).split(separator: ":", maxSplits: 1).map(String.init).pair
        let name = blob.removingPercentEncoding ?? blob
        switch (request.method, action) {
        case ("GET", "/children"):
            let prefix = name + "/"
            let items = blobs.filter { $0.key.hasPrefix(prefix) }.sorted { $0.key < $1.key }.map {
                [
                    "name": String($0.key.dropFirst(prefix.count)), "file": [String: String](),
                    "eTag": "\"\($0.value.version)\"",
                ]
                    as [String: Any]
            }
            return Wire.reply(200, ["value": items])
        case ("PUT", "/content"):
            store(name, request.body)
            return Wire.reply(201, [:])
        case ("GET", "/content"):
            guard blobs[name] != nil else { return Wire.reply(404) }
            let key = nextID("download-")
            downloads[key] = name
            // On the same host, so a sender that followed it would send the token along.
            return Wire.reply(302, headers: ["Location": "https://\(request.host)/download/\(key)"])
        case ("POST", "/createUploadSession"):
            let key = nextID("session-")
            uploads[key] = (name, Data())
            return Wire.reply(200, ["uploadUrl": "https://\(request.host)/session/\(key)"])
        case ("DELETE", ""):
            return Wire.reply(blobs.removeValue(forKey: name) == nil ? 404 : 204)
        default: return Wire.reply(405)
        }
    }

    /// A part of an upload session, `Content-Range: bytes start-end/total`.
    private func uploadPart(_ key: String, _ request: TLSServer.Request) -> TLSServer.Reply {
        guard var upload = uploads[key], let range = request.headers["content-range"],
            let total = Int(range.split(separator: "/").last ?? "")
        else { return Wire.reply(404) }
        upload.received.append(request.body)
        uploads[key] = upload
        guard upload.received.count == total else { return Wire.reply(202, ["nextExpectedRanges": [String]()]) }
        store(upload.path, upload.received)
        uploads[key] = nil
        return Wire.reply(201, [:])
    }
}

extension String {
    fileprivate func dropPrefix(_ prefix: String) -> Substring? { hasPrefix(prefix) ? dropFirst(prefix.count) : nil }
}

extension Array where Element == String {
    /// The first two elements, the second empty if missing.
    fileprivate var pair: (String, String) { (first ?? "", count > 1 ? self[1] : "") }
}
