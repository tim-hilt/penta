import SwiftUI

/// The Save sheet, in the app and in the Share extension: the Address, then the page's Title to
/// rename before Saving, its Tags (`tagsField` edits them), whether to keep its Article (the app's
/// decision, which the user can flip), the progress of the downloads, and the reason if the page
/// couldn't be read. `page` is what a Share sheet handed over, prepared at once; nil in the app,
/// where the Address is typed. For an Address Saved already `found` is told of that Bookmark and
/// the sheet is `close`d; without `found` the sheet shows it and offers Add Article if it has none.
struct SaveSheet<TagsField: View>: View {
    @Environment(BookmarksModel.self) private var model
    let page: SharedPage?
    let found: ((Bookmark) -> Void)?
    let close: () -> Void
    /// Told of the Bookmark just Saved, before the sheet is `close`d.
    var saved: (Bookmark) -> Void = { _ in }
    @ViewBuilder let tagsField: (Binding<[String]>) -> TagsField
    @State private var address = ""
    @State private var title = ""
    @State private var keepsArticle = false
    @State private var tags: [String] = []
    @State private var stage = SaveStage.address(invalid: false)

    var body: some View {
        NavigationStack {
            Form {
                addressSection
                switch stage {
                case .draft(let draft): draftSection(draft)
                case .saved(let bookmark, let addingFailed): savedSection(bookmark, addingFailed: addingFailed)
                case .working(_, let bookmark?): savedSection(bookmark, addingFailed: false)
                case .address, .working: EmptyView()
                }
            }
            .formStyle(.grouped)
            .navigationTitle("Save Bookmark")
            #if os(iOS)
                .navigationBarTitleDisplayMode(.inline)
            #endif
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel", action: close) }
                ToolbarItem(placement: .confirmationAction) {
                    switch stage {
                    case .draft(let draft):
                        Button("Save") {
                            if let bookmark = model.save(draft, title: title, tags: tags, keepsArticle: keepsArticle) {
                                saved(bookmark)
                            }
                            close()
                        }
                    // Also while adding an Article to a Bookmark Saved already.
                    case .saved, .working(_, _?): Button("Done", action: close)
                    case .address, .working:
                        Button("Next") { Task { await prepare() } }
                            .disabled(stage.isWorking || address.trimmingCharacters(in: .whitespaces).isEmpty)
                    }
                }
            }
            .overlay {
                if case .working(let progress, _) = stage {
                    if let progress { ProgressView(value: progress).padding(40) } else { ProgressView() }
                }
            }
        }
        .task {
            guard let page else { return }
            address = page.address
            await prepare()
        }
        #if os(macOS)
            .frame(minWidth: 380, minHeight: 220)
        #endif
    }

    private var addressSection: some View {
        Section {
            TextField("Address", text: $address)
                .autocorrectionDisabled()
                .onSubmit { Task { await prepare() } }
                .disabled(page != nil || stage.isPastAddress)
                .accessibilityIdentifier("bookmark-address")
                #if os(iOS)
                    .textInputAutocapitalization(.never)
                    .keyboardType(.URL)
                #endif
        } footer: {
            if case .address(invalid: true) = stage { Text("This is not a web address.") }
        }
    }

    private func draftSection(_ draft: SaveDraft) -> some View {
        Section {
            TextField("Title", text: $title).accessibilityIdentifier("bookmark-title")
            tagsField($tags)
            if !draft.article.markdown.isEmpty {
                Toggle("Keep Article", isOn: $keepsArticle).accessibilityIdentifier("keep-article")
            }
        } footer: {
            if let failure = draft.failure { Text("Saved with its address only: \(failure)") }
        }
    }

    private func savedSection(_ bookmark: Bookmark, addingFailed: Bool) -> some View {
        Section {
            Text(bookmark.title)
            if bookmark.hasArticle {
                Label("Saved already, with its Article.", systemImage: "checkmark")
            } else {
                Label("Saved already.", systemImage: "checkmark")
                Button("Add Article") { Task { await addArticle(to: bookmark) } }
                    .disabled(stage.isWorking)
            }
        } footer: {
            if addingFailed { Text("The page has no text to keep.") }
        }
    }

    private func prepare() async {
        guard !stage.isWorking else { return }
        stage = .working(progress: nil)
        let prepared = await model.prepare(address, html: page?.html, progress: { stage = .working(progress: $0) })
        switch SaveStage.after(prepared, reportsExisting: found != nil) {
        case .stage(let next):
            if case .draft(let ready) = next {
                title = ready.details.title
                keepsArticle = ready.keepsArticleAtFirst
            }
            stage = next
        case .found(let bookmark):
            found?(bookmark)
            close()
        }
    }

    private func addArticle(to bookmark: Bookmark) async {
        stage = stage.addingArticle()
        stage = stage.afterAddingArticle(succeeded: await model.addArticle(to: bookmark, html: page?.html))
    }
}
