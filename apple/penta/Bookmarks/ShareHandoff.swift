import Foundation

/// How the app and its Share extension pass Bookmarks and Books: the extension is a separate app with
/// a sandbox of its own, so both use a folder in the App Group. The extension Saves into the `inbox`,
/// a Bookmarks folder the app takes from whenever it comes to the front (`Bookmarks.takeFrom`); the
/// app publishes what is Saved and the Tags there are, which the extension can't read otherwise.
/// Shared PDFs wait in a Books folder, one per subfolder under its name, for the app to Import.
struct ShareHandoff {
    static let group = "group.com.timhilt.penta"

    let folder: URL

    /// The App Group's folder; nil where the app isn't signed with the group.
    static var live: ShareHandoff? {
        let files = FileManager.default
        // The extension lives in the app's `PlugIns`, and may be signed with the app's profile.
        let bundles = [
            Bundle.main.bundleURL, Bundle.main.bundleURL.deletingLastPathComponent().deletingLastPathComponent(),
        ]
        let listed = bundles.flatMap { bundle in
            (try? Data(contentsOf: bundle.appending(path: "embedded.mobileprovision"))).map(groups(inProfile:)) ?? []
        }
        return group(listed: listed) { files.containerURL(forSecurityApplicationGroupIdentifier: $0) != nil }
            .flatMap(files.containerURL(forSecurityApplicationGroupIdentifier:)).map(ShareHandoff.init)
    }

    /// The App Group this build may use: the built one, else the one a sideloading tool (AltStore,
    /// SideStore) renamed it to for its team, `<group>.<team>`, which its profile lists.
    static func group(listed: [String], isGranted: (String) -> Bool) -> String? {
        ([group] + listed.filter { $0.hasPrefix(group + ".") }).first(where: isGranted)
    }

    /// The App Groups a provisioning profile grants. Its plist sits inside a signed envelope, which
    /// iOS has no public API to open, so it is cut out between `<?xml` and `</plist>`.
    static func groups(inProfile profile: Data) -> [String] {
        guard let start = profile.firstRange(of: Data("<?xml".utf8)),
            let end = profile.firstRange(of: Data("</plist>".utf8), in: start.lowerBound..<profile.endIndex),
            let plist = try? PropertyListSerialization.propertyList(
                from: profile[start.lowerBound..<end.upperBound], format: nil) as? [String: Any],
            let entitlements = plist["Entitlements"] as? [String: Any]
        else { return [] }
        return entitlements["com.apple.security.application-groups"] as? [String] ?? []
    }

    /// What the app published about one Saved Bookmark: enough to recognise it and offer Add Article.
    struct Entry: Codable, Equatable {
        let address: String
        let title: String
        let hasArticle: Bool
    }

    struct Published: Codable, Equatable {
        var bookmarks: [Entry] = []
        var tags: [String] = []
    }

    private var inboxFolder: URL { folder.appending(path: "Bookmarks", directoryHint: .isDirectory) }
    private var publishedFile: URL { folder.appending(path: "Published.json") }
    private var booksFolder: URL { folder.appending(path: "Books", directoryHint: .isDirectory) }

    /// Moves the Book's File at `file` to the app, under its name. It shows up whole: it is moved
    /// into the Books folder with its subfolder.
    func handOver(book file: URL) throws {
        let files = FileManager.default
        let staging = folder.appending(path: "Incoming-\(UUID().uuidString)", directoryHint: .isDirectory)
        try files.createDirectory(at: staging, withIntermediateDirectories: true)
        try files.moveItem(at: file, to: staging.appending(path: file.lastPathComponent))
        try files.createDirectory(at: booksFolder, withIntermediateDirectories: true)
        try files.moveItem(at: staging, to: booksFolder.appending(path: staging.lastPathComponent))
    }

    /// Moves the Files of the Books handed over into `destination`, for the app to Import, and gives
    /// them; each is taken once.
    func takeBooks(into destination: URL) throws -> [URL] {
        let files = FileManager.default
        let handedOver = (try? files.contentsOfDirectory(at: booksFolder, includingPropertiesForKeys: nil)) ?? []
        return try handedOver.sorted { $0.lastPathComponent < $1.lastPathComponent }.flatMap { subfolder in
            let taken = destination.appending(path: subfolder.lastPathComponent, directoryHint: .isDirectory)
            try files.createDirectory(at: destination, withIntermediateDirectories: true)
            try files.moveItem(at: subfolder, to: taken)
            return try files.contentsOfDirectory(at: taken, includingPropertiesForKeys: nil)
        }
    }

    func openInbox() throws -> BookmarkStore { try BookmarkStore.open(root: inboxFolder.path) }

    func publish(_ bookmarks: [Bookmark], tags: [String]) {
        let published = Published(
            bookmarks: bookmarks.map { Entry(address: $0.address, title: $0.title, hasArticle: $0.hasArticle) },
            tags: tags)
        guard let data = try? JSONEncoder().encode(published) else { return }
        try? data.write(to: publishedFile, options: .atomic)
    }

    /// What the app last published; nothing before it has.
    func published() -> Published {
        (try? Data(contentsOf: publishedFile)).flatMap { try? JSONDecoder().decode(Published.self, from: $0) }
            ?? Published()
    }
}

extension ShareHandoff.Entry {
    /// As the Bookmark `prepare` reports for an Address Saved in the app.
    var bookmark: Bookmark {
        Bookmark(
            id: "", address: address, title: title, site: "", cover: nil, excerpt: "", author: "", published: "",
            saved: "", hasArticle: hasArticle, tags: [], progress: nil)
    }
}
