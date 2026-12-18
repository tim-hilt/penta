import SwiftUI

/// What the Share extension shows: the Save sheet for the page that was shared, into the Bookmarks
/// the app takes in when it comes to the front: once Saved, the app is opened, on the Bookmark. A
/// shared PDF is handed over at once, and the app opened to Import it and open it in the Reader.
struct ShareRoot: View {
    let items: [NSExtensionItem]
    let complete: () -> Void
    /// Opens the app, then calls back.
    let openApp: (@escaping () -> Void) -> Void
    @State private var isOpening = false
    @State private var model: BookmarksModel?
    @State private var page: SharedPage?
    @State private var tags: [String] = []
    @State private var failure: Failure?

    var body: some View {
        Group {
            if let model, let page {
                // Once Saved, the request completes after the app is opened.
                SaveSheet(
                    page: page, found: nil, close: { if !isOpening { complete() } },
                    saved: { _ in
                        isOpening = true
                        openApp(complete)
                    }
                ) {
                    ShareTagsField(tags: $0, known: tags)
                }
                .environment(model)
            } else if let failure {
                failure.view
                    .overlay(alignment: .topTrailing) { Button("Cancel", action: complete).padding() }
            } else {
                ProgressView()
            }
        }
        .task {
            guard let handoff = ShareHandoff.live else {
                failure = .noPage
                return
            }
            do {
                if try await SharedBook(handoff: handoff).handOver(items) { return openApp(complete) }
            } catch {
                failure = .noBook
                return
            }
            guard let inbox = try? handoff.openInbox(), let shared = await SharedPage(items: items) else {
                failure = .noPage
                return
            }
            let published = handoff.published()
            // Two downloads at a time: an extension may use little memory.
            let model = BookmarksModel(store: inbox, parallelDownloads: 2)
            model.savedElsewhere = published.bookmarks.map(\.bookmark)
            tags = published.tags
            self.model = model
            page = shared
        }
    }
}

/// Why nothing was shared.
private enum Failure {
    /// Not a web page, or no App Group to Save into.
    case noPage
    /// A PDF that couldn't be had, e.g. a download that failed or gave no PDF.
    case noBook

    @ViewBuilder var view: some View {
        switch self {
        case .noPage:
            ContentUnavailableView(
                "Can't Save This", systemImage: "bookmark.slash", description: Text("Only web pages can be saved."))
        case .noBook:
            ContentUnavailableView(
                "Can't Import This", systemImage: "book.closed",
                description: Text("The PDF couldn't be downloaded."))
        }
    }
}

/// The Tags line of the Save sheet in the extension: the Tags the app published, to pick from or
/// create.
struct ShareTagsField: View {
    @Binding var tags: [String]
    let known: [String]
    @State private var isPicking = false
    @State private var query = ""

    var body: some View {
        Button {
            isPicking = true
        } label: {
            HStack {
                Image(systemName: "tag").foregroundStyle(.secondary)
                if tags.isEmpty {
                    Text("Add Tags").foregroundStyle(.secondary)
                } else {
                    Text(tags.joined(separator: ", "))
                }
                Spacer(minLength: 0)
            }
            .lineLimit(1)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .sheet(isPresented: $isPicking) { picker }
    }

    /// The published Tags (by Relevance), then those created here.
    private var names: [String] { (known + tags).uniqued().filter { query.isEmpty || $0.contains(query) } }

    private var canCreate: Bool { isValidTag(tag: query) && !names.contains(query) }

    private var createButton: some View {
        Button("Create Tag '\(query)'") {
            tags.append(query)
            query = ""
        }
    }

    private func row(_ tag: String) -> some View {
        let isSelected = tags.contains(tag)
        return Button {
            if let index = tags.firstIndex(of: tag) { tags.remove(at: index) } else { tags.append(tag) }
        } label: {
            HStack {
                Text(tag)
                Spacer()
                Image(systemName: isSelected ? "checkmark.circle.fill" : "circle")
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }

    private var picker: some View {
        NavigationStack {
            List {
                if canCreate { createButton }
                ForEach(names, id: \.self) { row($0) }
            }
            .navigationTitle("Tags")
            #if os(iOS)
                .navigationBarTitleDisplayMode(.inline)
            #endif
            .searchable(text: $query, prompt: "Search or create")
            .autocorrectionDisabled()
            #if os(iOS)
                .textInputAutocapitalization(.never)
            #endif
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { isPicking = false } }
            }
        }
        #if os(macOS)
            .frame(minWidth: 320, minHeight: 360)
        #endif
        .presentationDetents([.large])
    }
}

extension Sequence where Element: Hashable {
    fileprivate func uniqued() -> [Element] {
        var seen = Set<Element>()
        return filter { seen.insert($0).inserted }
    }
}
