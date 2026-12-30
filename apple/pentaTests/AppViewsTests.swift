#if os(macOS)
    import AppKit
    import Testing

    @testable import penta

    /// The views of Notes and Bookmarks and the Command Menu over them, wired to the models.
    @MainActor @Suite struct AppViewsTests {
        // MARK: Notes, as an iPhone pushes them

        private func phoneNotes() throws -> AppHarness {
            try AppHarness(showing: .notes, as: .phone(.notes), size: CGSize(width: 500, height: 800))
        }

        @Test func thePlusOpensANewNote() async throws {
            let app = try phoneNotes()
            try await app.press(.id("add-note"))
            _ = try await app.find(.id("note-body"))
            #expect(app.notesWindow.newID == app.notesWindow.openID)
        }

        @Test func aNoteOpensByTapping() async throws {
            let app = try phoneNotes()
            try await app.press(.starting("Reading list, "))
            _ = try await app.find(.id("note-body"))
            // The list is still in the tree while the push slides in.
            #expect(await eventually { !app.shows(.id("add-note")) }, "a pushed Note has no \"+\"")
        }

        // MARK: The Command Menu

        /// Types `text` into the open menu and presses Return once the row `first` leads what it finds.
        private func run(_ text: String, first: String, in app: AppHarness) async throws {
            try await app.type(text, into: .id("command-menu-field"))
            #expect(
                await eventually {
                    app.screen.first(.id("command-menu-results"))?.all.first { $0.isSelected }?.texts.first == first
                }, "“\(first)” leads, not \(app.screen.first(.id("command-menu-results"))?.all.flatMap(\.texts) ?? [])")
            try await app.type("\n", into: .id("command-menu-field"))
            #expect(await eventually { !app.shows(.id("command-menu-field")) }, "running a row closes the menu")
        }

        @Test func typingAndReturnOpenANote() async throws {
            let app = try AppHarness(showing: .notes)
            try await app.press(.id("command-menu-open"))
            try await run("reading", first: "Note, Reading list", in: app)
            _ = try await app.find(.id("note-body"))
        }

        @Test func commandFInTheNotesListOpensTheMenuThatFindsANoteByItsBody() async throws {
            let app = try AppHarness(showing: .notes)
            _ = try await app.find(.id("notes-browser"))
            try app.pressCommand("f")
            let id = try #require(app.notes.notes(tagged: nil).first { $0.title == "Reading list" }).id
            try await run("design", first: "Note, Reading list", in: app)
            #expect(await eventually { app.notesWindow.openID == id && app.shows(.id("note-body")) })
        }

        @Test func aTypedTaskIsAddedWithoutSwitchingContext() async throws {
            let app = try AppHarness(showing: .notes)
            try await app.press(.id("command-menu-open"))
            try await run("Water plants", first: "New Task 'Water plants'", in: app)
            #expect(app.shows(.id("notes-browser")), "the Context stays")
            #expect(app.tasks.openTasks().contains { $0.title == "Water plants" })
        }

        // MARK: The Reader of an Article

        /// Saves a Bookmark with an Article, as the Share extension does.
        private func save(_ title: String, article: String, in app: AppHarness) throws {
            let details = Details(title: title, site: "", cover: nil, excerpt: "", author: "", published: "")
            _ = try app.bookmarks.store.save(
                address: "https://example.com/\(title)", details: details, title: "", tags: [],
                article: article, images: [])
            app.bookmarks.syncDidChange()
        }

        @Test func aBookmarkOpenedOverAnotherShowsItsOwnArticle() async throws {
            let app = try AppHarness(showing: .bookmarks) { try save("Oats", article: "Oats need water.", in: $0) }
            try await app.press(.starting("Oats, "))
            #expect(await eventually { app.view(NSTextView.self)?.string.hasPrefix("Oats need water.") == true })
            try save("Rye", article: "Rye needs sun.", in: app)
            app.bookmarksWindow.show(try #require(app.bookmarks.bookmarks.first { $0.title == "Rye" }))
            #expect(
                await eventually { app.view(NSTextView.self)?.string.hasPrefix("Rye needs sun.") == true },
                "not “\(app.view(NSTextView.self)?.string ?? "")”")
        }

        @Test func theMagnifierOpensTheFindBar() async throws {
            let app = try AppHarness(showing: .bookmarks) { try save("Oats", article: "Oats need water.", in: $0) }
            try await app.press(.starting("Oats, "))
            #expect(await eventually { app.view(NSTextView.self) != nil })
            let article = try #require(
                app.view(NSTextView.self)?.enclosingScrollView, "\(app.screen.all.flatMap(\.texts))")
            #expect(!article.isFindBarVisible)
            try await app.press(.id("article-find"))
            #expect(await eventually { article.isFindBarVisible })
        }
    }
#endif
