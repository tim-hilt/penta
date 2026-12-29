import WebKit

/// Serves an EPUB to a web view under `penta-epub://book/`, straight from the
/// core: nothing is unzipped to disk. The root is a page stacking the spine items
/// as frames, in reading order, that load their items on demand; every other path is a file of the EPUB, so the
/// relative references inside the book resolve as its author wrote them. Files
/// are read off the main thread. Hack, which the Reader sets code in (ADR-0048), is served under a
/// host of its own (`hackURL`), so that no file of a book can be taken for it.
@MainActor
final class EPUBSchemeHandler: NSObject, WKURLSchemeHandler {
    nonisolated static let scheme = "penta-epub"
    /// The page that stacks the spine items.
    nonisolated static let rootURL = URL(string: "\(scheme)://book/")!

    /// Hack Regular, for the font face each chapter gets.
    nonisolated static let hackURL = URL(string: "\(scheme)://hack/Hack-Regular.ttf")!

    private struct Reply: Sendable {
        let status: Int
        let mediaType: String
        let data: Data
    }

    private let book: EpubBook
    private let spine: [String]
    /// The requests being answered; keeps each alive until answered or stopped.
    private var running: [ObjectIdentifier: any WKURLSchemeTask] = [:]

    init(book: EpubBook, spine: [String]) {
        self.book = book
        self.spine = spine
    }

    func webView(_ webView: WKWebView, start urlSchemeTask: any WKURLSchemeTask) {
        let key = ObjectIdentifier(urlSchemeTask)
        running[key] = urlSchemeTask
        let url = urlSchemeTask.request.url ?? Self.rootURL
        let path = String(url.path(percentEncoded: false).dropFirst())
        let isHack = url.host() == Self.hackURL.host()
        Task {
            let reply = await Task.detached { [book, spine] in
                isHack ? Self.hack : Self.reply(to: path, book: book, spine: spine)
            }.value
            // Stopped meanwhile: the web view no longer wants the answer.
            guard running[key] === urlSchemeTask else { return }
            running[key] = nil
            // A font is fetched across origins: from the chapter's host to Hack's.
            let headers = [
                "Content-Type": reply.mediaType, "Content-Length": String(reply.data.count),
                "Access-Control-Allow-Origin": "*",
            ]
            let response = HTTPURLResponse(
                url: url, statusCode: reply.status, httpVersion: "HTTP/1.1", headerFields: headers)!
            urlSchemeTask.didReceive(response)
            urlSchemeTask.didReceive(reply.data)
            urlSchemeTask.didFinish()
        }
    }

    func webView(_ webView: WKWebView, stop urlSchemeTask: any WKURLSchemeTask) {
        running[ObjectIdentifier(urlSchemeTask)] = nil
    }

    private nonisolated static var hack: Reply {
        guard let url = CodeFont.fileURL, let data = try? Data(contentsOf: url) else {
            return Reply(status: 404, mediaType: "text/plain", data: Data())
        }
        return Reply(status: 200, mediaType: "font/ttf", data: data)
    }

    private nonisolated static func reply(to path: String, book: EpubBook, spine: [String]) -> Reply {
        if path.isEmpty {
            return Reply(status: 200, mediaType: "text/html", data: Data(page(of: spine).utf8))
        }
        guard let file = book.resource(path: path) else {
            return Reply(status: 404, mediaType: "text/plain", data: Data())
        }
        return Reply(status: 200, mediaType: file.mediaType, data: file.bytes)
    }

    /// The page with a frame for each spine item `paths`, each as wide as the view. A frame
    /// has no source but the `data-src` it is given while it is near the viewport; the page's
    /// script (`ReaderEPUBScript`) does that and sizes the frames.
    private nonisolated static func page(of paths: [String]) -> String {
        let frames = paths.map { path in
            let source = rootURL.appending(path: path).absoluteString.replacingOccurrences(of: "&", with: "&amp;")
            return "<iframe data-src=\"\(source)\" scrolling=\"no\"></iframe>"
        }
        return """
            <!DOCTYPE html><html><head>\
            <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no">\
            <style>html, body { margin: 0 } iframe { display: block; width: 100%; height: 0; border: 0 }</style>\
            </head><body>\(frames.joined())</body></html>
            """
    }
}
