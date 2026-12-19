import SwiftUI

/// The Bookmarks Context: its Bookmarks, newest Saved first, each with Cover, Title, Site, Tags and a
/// mark if it has an Article, narrowed to one Tag from the menu. Tapping one opens its Article in the
/// Reader, or else its page through `WebLinks`; swipe right or the context menu Edit it (its
/// Details), swipe left or the context menu Delete it, after asking. "+" opens the Save sheet.
/// ⌘F opens the Command Menu, which finds Bookmarks by Title, Site, Address and Article.
struct BookmarksView: View {
    @Environment(BookmarksWindow.self) private var window
    @Environment(BookmarksModel.self) private var model
    @Environment(\.openURL) private var openURL
    @Environment(\.links) private var links
    @State private var isSaving = false
    /// The Bookmark the Save sheet found Saved already, whose Details show once the sheet is gone.
    @State private var existing: String?
    @State private var deleting: Bookmark?

    var body: some View {
        @Bindable var window = window
        List(window.shown, id: \.id) { bookmark in
            Button {
                open(bookmark)
            } label: {
                BookmarkRow(bookmark: bookmark)
            }
            .buttonStyle(.plain)
            .themedRows()
            .confirmationAnchor(deleting?.id == bookmark.id)
            .swipeActions(edge: .leading) {
                SwipeAction("Edit", systemImage: "pencil") { showDetails(bookmark.id) }
            }
            .swipeActions(edge: .trailing) {
                SwipeAction("Delete", systemImage: "trash", role: .destructive) { deleting = bookmark }
            }
            .contextMenu {
                Button("Edit", systemImage: "pencil") { showDetails(bookmark.id) }
                Button("Delete", systemImage: "trash", role: .destructive) { deleting = bookmark }
            }
        }
        .listStyle(.plain)
        .rowConfirmationDialog(Text("Delete “\(deleting?.title ?? "")”?"), item: $deleting) { bookmark in
            Button("Delete", role: .destructive) { model.delete(id: bookmark.id) }
        }
        .findOpensCommandMenu()
        .pullDownOpensCommandMenu()
        .overlay {
            if model.bookmarks.isEmpty {
                ContentUnavailableView(
                    "No Bookmarks", systemImage: "bookmark",
                    description: Text("Tap + and enter the address of a page to Save it."))
            }
        }
        .toolbar {
            if !model.tagsInUse.isEmpty {
                ToolbarItem {
                    Menu("Tag", systemImage: "line.3.horizontal.decrease") {
                        Picker("Tag", selection: $window.tagFilter) {
                            Text("All Bookmarks").tag(String?.none)
                            ForEach(model.tagsInUse, id: \.self) { Text($0).tag(Optional($0)) }
                        }
                    }
                    .accessibilityIdentifier("bookmark-tag-filter")
                }
            }
        }
        .addButton(
            "Add Bookmark", identifier: "add-bookmark", isCovered: isSaving || window.detailsID != nil
        ) { isSaving = true }
        .sheet(isPresented: $isSaving, onDismiss: showExisting) { AppSaveSheet { existing = $0.id }.themed() }
        .bookmarkDetailsSheet(isInFront: window.openID == nil)
        .navigationDestination(for: String.self) { ArticleReader(id: $0).themed() }
        .accessibilityIdentifier("bookmarks-list")
    }

    private func showExisting() {
        if let existing { showDetails(existing) }
        existing = nil
    }

    /// Shows the Details of Bookmark `id`, unless another Window has that Bookmark open.
    private func showDetails(_ id: String) {
        links.open(.bookmarks, id: id) { window.detailsID = id }
    }

    /// Opens the Bookmark: its Article in the Reader, or else its page through `WebLinks`.
    private func open(_ bookmark: Bookmark) {
        if bookmark.hasArticle {
            links.open(.bookmarks, id: bookmark.id) { window.openID = bookmark.id }
        } else if let url = URL(string: bookmark.address) {
            openURL(url)
        }
    }
}

private struct BookmarkRow: View {
    @Environment(BookmarksModel.self) private var model
    let bookmark: Bookmark

    var body: some View {
        HStack(spacing: 12) {
            BookmarkCover(bookmark: bookmark).frame(width: 56, height: 56)
            VStack(alignment: .leading, spacing: 2) {
                Text(bookmark.title).lineLimit(2)
                HStack(spacing: 4) {
                    if bookmark.hasArticle {
                        Image(systemName: "doc.text").accessibilityLabel("Article")
                    }
                    if let progress = bookmark.progress {
                        Text("\(Int(progress.percent)) %").monospacedDigit()
                    }
                    Text(bookmark.site).lineLimit(1)
                }
                .font(.caption).foregroundStyle(.secondary)
                if !bookmark.tags.isEmpty {
                    TagPills(tags: bookmark.tags)
                        .font(.caption2)
                }
            }
        }
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
    }
}

/// The Save sheet with the app's Tag picker; for an Address Saved already it closes and shows that
/// Bookmark's Details.
private struct AppSaveSheet: View {
    @Environment(\.dismiss) private var dismiss
    let found: (Bookmark) -> Void

    var body: some View {
        SaveSheet(page: nil, found: found, close: { dismiss() }, tagsField: { AppTagsField(tags: $0) })
    }
}

private struct AppTagsField: View {
    @Binding var tags: [String]
    @State private var isPicking = false

    var body: some View {
        TagsRow(tags: tags) { isPicking = true }
            .sheet(isPresented: $isPicking) {
                TagPicker(selected: tags) {
                    tags = $0
                    isPicking = false
                }
            }
    }
}

/// A Bookmark's Cover, filled to the frame with rounded corners: a placeholder shows at once, and
/// the Cover fades in once it's decoded in the background; one that can't be read leaves the
/// placeholder. Loads again when the Bookmark changes, as Sync may have changed its Cover.
struct BookmarkCover: View {
    @Environment(BookmarksModel.self) private var model
    let bookmark: Bookmark
    @State private var cover: CGImage?

    var body: some View {
        // The image sits in an overlay, so that its filled size can't widen the frame.
        Color.clear
            .overlay {
                if let cover {
                    Image(decorative: cover, scale: 1).resizable().scaledToFill().transition(.opacity)
                } else {
                    Image(systemName: "bookmark").foregroundStyle(.secondary).transition(.opacity)
                }
            }
            .background(.quaternary)
            .clipShape(RoundedRectangle(cornerRadius: 8))
            .animation(.default, value: cover == nil)
            .task(id: bookmark) { cover = await model.cover(of: bookmark) }
    }
}
