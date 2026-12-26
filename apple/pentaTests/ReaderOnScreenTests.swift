#if os(iOS)
    import SwiftUI
    import Testing
    import WebKit

    @testable import penta

    /// The whole Reader on screen, in a `NavigationStack` as the app has it,
    /// read back as pixels.
    @MainActor @Suite struct ReaderOnScreenTests: PixelReadback {
        private struct ImportFailure: Error {}

        @Test func aBookOpensWithItsMarkup() async throws {
            // Drawn in the first pass, rather than drawn in after the pages.
            let root = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
            let defaults = try #require(UserDefaults(suiteName: root.lastPathComponent))
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "covers"),
                defaults: defaults)
            guard case .imported(let book) = await library.import(try writePDF(named: "a.pdf", pageCount: 2))
            else { throw ImportFailure() }
            let anchor = Anchor.pdf([PageRects(pageIndex: 0, rects: [CGRect(x: 100, y: 300, width: 400, height: 300)])])
            _ = try #require(await library.addHighlight(anchor, quotedText: "a", to: book))
            let window = try await host(book, library: library, settings: ReaderSettings(defaults: defaults))
            for _ in 0..<200 {
                if let reader = subview(ofType: ReaderPDFView.self, in: window) {
                    #expect(reader.highlights.count == 1)
                    return
                }
                try await Task.sleep(for: .milliseconds(5))
            }
            Issue.record("The Reader never showed")
        }

        /// Opening counts as reading: it saves Reading Progress.
        @Test func openingAPDFSavesItsReadingProgress() async throws {
            let root = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
            let defaults = try #require(UserDefaults(suiteName: root.lastPathComponent))
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "covers"),
                defaults: defaults)
            guard case .imported(let book) = await library.import(try writePDF(named: "a.pdf", pageCount: 2))
            else { throw ImportFailure() }
            _ = try await host(book, library: library, settings: ReaderSettings(defaults: defaults))
            for _ in 0..<200 {
                if library.book(id: book.id)?.progress != nil { return }
                try await Task.sleep(for: .milliseconds(10))
            }
            Issue.record("Opening saved no Reading Progress")
        }

        @Test func anEPUBOpensInTheWebView() async throws {
            let root = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
            let defaults = try #require(UserDefaults(suiteName: root.lastPathComponent))
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "covers"),
                defaults: defaults)
            guard
                case .imported(let epub) = await library.import(
                    try writeEPUB(named: "b.epub", body: "<p>Hello from the book</p>"))
            else { throw ImportFailure() }

            let window = try await host(epub, library: library, settings: ReaderSettings(defaults: defaults))
            try await expectText("Hello from the book", in: try await webView(in: window))
        }

        /// On iPad the sidebar lists the matches meanwhile, and its rows must not outlive them.
        @Test func typingOnInTheFindBarReplacesTheListedMatches() async throws {
            let root = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
            let defaults = try #require(UserDefaults(suiteName: root.lastPathComponent))
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "covers"),
                defaults: defaults)
            let texts = Array(repeating: "an apple, a pear and a banana", count: 20)
            guard
                case .imported(let book) = await library.import(
                    try writePDF(named: "a.pdf", pageCount: texts.count, pageTexts: texts))
            else { throw ImportFailure() }
            let window = try await host(book, library: library, settings: ReaderSettings(defaults: defaults))
            #expect(await eventually { subview(ofType: ReaderPDFView.self, in: window) != nil })
            let reader = try #require(subview(ofType: ReaderPDFView.self, in: window))
            reader.presentFind()
            #expect(await eventually { reader.find.interaction.activeFindSession != nil })
            let session = try #require(reader.find.interaction.activeFindSession)

            session.performSearch(query: "a", options: nil)
            #expect(await eventually { session.resultCount == 9 * texts.count })
            // Long enough for the sidebar to slide in with its rows.
            try await Task.sleep(for: .milliseconds(600))
            session.performSearch(query: "ap", options: nil)

            #expect(await eventually { session.resultCount == texts.count })
            try await Task.sleep(for: .milliseconds(300))
            #expect(reader.results.matches.count == texts.count)
        }

        /// The web view of the EPUB showing in `window`, once it is there.
        private func webView(in window: UIWindow) async throws -> WKWebView {
            for _ in 0..<40 {
                if let web = subview(ofType: WKWebView.self, in: window) { return web }
                try await Task.sleep(for: .milliseconds(50))
            }
            throw ImportFailure()
        }

        private func subview<V: UIView>(ofType type: V.Type, in view: UIView) -> V? {
            if let match = view as? V { return match }
            return view.subviews.lazy.compactMap { subview(ofType: type, in: $0) }.first
        }

        /// Expects the first Chapter of the book in `web` to show `text`, within ten seconds: the
        /// first web view of a run waits for WebKit's processes to launch.
        private func expectText(_ text: String, in web: WKWebView) async throws {
            var shown = ""
            for _ in 0..<200 where !shown.contains(text) {
                shown =
                    (try? await web.evaluateJavaScript(
                        "document.querySelector('iframe')?.contentDocument?.body?.innerText ?? ''") as? String) ?? ""
                try await Task.sleep(for: .milliseconds(50))
            }
            #expect(shown.contains(text), "\(shown)")
        }

        /// In a light window with Dark Pages, the Reader must not leave a
        /// plain white strip over the bottom safe area (the home indicator
        /// area): the pages fill the whole screen, so the bottom edge is dark.
        @Test func bottomSafeAreaShowsDarkPagesNotWhiteStrip() async throws {
            let root = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
            let defaults = try #require(UserDefaults(suiteName: root.lastPathComponent))
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "covers"),
                defaults: defaults)
            guard case .imported(let first) = await library.import(try writePDF(named: "a.pdf", pageCount: 2))
            else { throw ImportFailure() }
            let settings = ReaderSettings(defaults: defaults)
            settings.pageStyle = .dark
            let window = try await host(first, library: library, settings: settings)
            // On the bottom edge, inside the bottom safe area inset, where
            // the white strip shows on iPad in a light appearance. There the
            // pages show their paper or, between pages, the darker gap.
            let bottomEdge = CGPoint(x: 200, y: window.bounds.height - 10)
            let paper = PageColors.default.paper
            let gap = RGB(paper.r / 2, paper.g / 2, paper.b / 2)
            var shown = pixel(at: bottomEdge, in: window)
            for _ in 0..<40
            where !shown.isClose(to: paper) && !shown.isClose(to: gap) {
                try await Task.sleep(for: .milliseconds(50))
                shown = pixel(at: bottomEdge, in: window)
            }
            #expect(shown.isClose(to: paper) || shown.isClose(to: gap), "\(shown) at \(bottomEdge)")
        }

        /// A light window showing the Reader of `book`, read as the Gallery reads it.
        /// Full screen, so the Reader has the screen's safe areas, like on iPad.
        private func host(
            _ book: Book, library: LibraryModel, settings: ReaderSettings
        ) async throws -> UIWindow {
            let loaded = try #require(
                await LoadedBook.load(
                    book, in: library, appearance: settings.pageAppearance(systemScheme: .light)))
            let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
            let window = scene.map(UIWindow.init(windowScene:)) ?? UIWindow()
            window.frame = scene?.screen.bounds ?? CGRect(x: 0, y: 0, width: 400, height: 800)
            window.overrideUserInterfaceStyle = .light
            window.rootViewController = UIHostingController(
                rootView: NavigationStack { ReaderView(book: book, loaded: loaded, onGoToGallery: {}) }.environment(
                    library
                )
                .environment(settings))
            window.makeKeyAndVisible()
            TestWindows.keep(window)
            return window
        }

    }
#endif
