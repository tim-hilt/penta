#if os(iOS)
    import SwiftUI
    import Testing
    import UIKit
    import UIKit.UIGestureRecognizerSubclass

    @testable import penta

    /// The iPhone window with seeded Contexts, in which synthesized touches play out, and what resulted.
    /// Tests describe a gesture by where it starts and ends and read back `outcome`, never how the
    /// recognizers decided.
    @MainActor final class GestureHarness {
        /// What a gesture left behind.
        struct Outcome: Equatable {
            /// The Context in front.
            var context: AppContext
            /// Whether it shows its first screen rather than one pushed over it (a Filter, a Note).
            var isFirstScreen: Bool
            /// The title of a row action a swipe revealed, if one is showing.
            var revealedAction: String?
            /// Whether a Drawing or a Book is open over the Contexts.
            var isItemOpen = false
        }

        let window: UIWindow
        let tabs: ContextTabController
        let navigation: AppNavigation
        let tasks: TasksModel
        let tasksWindow: TasksWindow
        let notes: NotesModel
        let notesWindow: NotesWindow
        let drawings: DrawingsModel
        let drawingsWindow: DrawingsWindow
        let library: LibraryModel
        let libraryWindow: LibraryWindow
        private let finger: TouchSynthesizer

        /// The window of a phone showing `context`; for Tasks, with its first Filter open if `opensFilter`;
        /// for Notes, with its first Note open if `opensNote`.
        init(showing context: AppContext, opensFilter: Bool = false, opensNote: Bool = false) throws {
            let root = FileManager.default.temporaryDirectory
                .appending(path: "GestureHarness-\(UUID().uuidString)", directoryHint: .isDirectory)
            let defaults = UserDefaults.isolated()
            navigation = AppNavigation(remembering: nil)
            navigation.selected = context
            let taskStore = try TaskStore.withFilters(root: root.appending(path: "Tasks").path)
            let noteStore = try NoteStore.open(root: root.appending(path: "Notes").path)
            let bookmarkStore = try BookmarkStore.open(root: root.appending(path: "Bookmarks").path)
            Self.seed(tasks: taskStore, notes: noteStore, bookmarks: bookmarkStore)
            tasks = TasksModel(store: taskStore)
            tasksWindow = TasksWindow(over: tasks)
            notes = NotesModel(store: noteStore)
            notesWindow = NotesWindow(over: notes)
            let bookmarks = BookmarksModel(store: bookmarkStore)
            library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "Covers"), defaults: defaults)
            libraryWindow = LibraryWindow(over: library)
            tasksWindow.list = opensFilter ? .filter(tasks.filters[0].id) : .filters
            if opensNote { notesWindow.openID = notesWindow.notes.first?.id }

            let store = DrawingStore.appDrawings(temporary: true)
            _ = try store.add(Data(contentsOf: SampleDrawing.url), named: "sample")
            drawings = DrawingsModel(store: store)
            drawingsWindow = DrawingsWindow(over: drawings)

            let themes = ThemeStore(directory: root.appending(path: "Themes"))
            let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
            // A keyboard or find bar an earlier test left up would take the touches near the bottom.
            for other in scene?.windows ?? [] { other.endEditing(true) }
            window = scene.map(UIWindow.init(windowScene:)) ?? UIWindow()
            window.frame = scene?.screen.bounds ?? CGRect(x: 0, y: 0, width: 393, height: 852)
            // As `PentaApp` builds it.
            window.rootViewController = UIHostingController(
                rootView: ContentView(
                    tasksWindow: tasksWindow, notesWindow: notesWindow,
                    bookmarksWindow: BookmarksWindow(over: bookmarks), libraryWindow: libraryWindow,
                    drawingsWindow: drawingsWindow, navigation: navigation
                ).environment(
                    CloudBackingModel(credentials: .forLaunch())
                )
                .environment(ReaderSettings(defaults: defaults)).environment(library).environment(drawings)
                .environment(tasks).environment(notes).environment(bookmarks).appliesAppearance()
                .appliesTheme().environment(themes))
            window.makeKeyAndVisible()
            TestWindows.keep(window)
            window.layoutIfNeeded()
            guard let found = Self.tabController(in: window.rootViewController!) else { throw HarnessError.noTabs }
            tabs = found
            finger = TouchSynthesizer(window: window)
        }

        /// Takes the window off screen: a whole app left in it would slow down the tests after.
        isolated deinit {
            window.isHidden = true
            window.rootViewController = nil
        }

        enum HarnessError: Error { case noTabs, noBook }

        /// What the window shows now.
        var outcome: Outcome {
            Outcome(
                context: navigation.selected, isFirstScreen: tabs.showsFirstScreen,
                revealedAction: revealedAction(), isItemOpen: navigation.isItemOpen)
        }

        /// Opens the seeded Drawing over the Contexts.
        func openDrawing() async throws {
            drawingsWindow.openDrawing(itemID: try #require(drawings.drawings.first).id)
            try await settle()
        }

        /// Opens a two-page PDF in the Reader, once it has read it.
        func openBook() async throws {
            guard case .imported(let book) = await library.import(try writePDF(named: "a.pdf", pageCount: 2))
            else { throw HarnessError.noBook }
            libraryWindow.openBook(id: book.id)
            for _ in 0..<100 where !window.contains(ReaderPDFView.self) { try await Task.sleep(for: .milliseconds(50)) }
            try await settle()
        }

        /// A point of the window, as fractions of its width and height.
        func point(x: CGFloat, y: CGFloat) -> CGPoint {
            CGPoint(x: window.bounds.width * x, y: window.bounds.height * y)
        }

        /// Whether `point` lies on a list's row.
        func isOnRow(_ point: CGPoint) -> Bool {
            var view = window.hitTest(point, with: nil)
            while let current = view {
                if current is UICollectionViewCell { return true }
                view = current.superview
            }
            return false
        }

        /// A height below the open Filter's rows, which end above the middle of the window, and above the
        /// tab bar's accessory, which isn't the Filter's. (Its rows are SwiftUI's, which ignore synthesized
        /// touches; `ContextSwipeUITests` swipes on them.)
        var belowFilterRows: CGFloat { window.bounds.height * 0.7 }

        /// A height of the window's middle at which a touch is on a row, or off every row; `nil` if none.
        func height(onRow: Bool) -> CGFloat? {
            stride(from: 0.15, through: 0.85, by: 0.05).map { window.bounds.height * $0 }
                .first { isOnRow(CGPoint(x: window.bounds.midX, y: $0)) == onRow }
        }

        /// Drags a finger from `start` to `end` over `duration`, lets go, and waits for what it set off
        /// to settle.
        func swipe(
            from start: CGPoint, to end: CGPoint, over duration: Duration = .milliseconds(200)
        ) async throws {
            let steps = 12
            try await touchDown(at: start)
            for step in 1...steps {
                try await Task.sleep(for: duration / steps)
                let t = CGFloat(step) / CGFloat(steps)
                finger.move(to: CGPoint(x: start.x + (end.x - start.x) * t, y: start.y + (end.y - start.y) * t))
            }
            finger.up()
            try await settle()
        }

        /// Drags a finger from `start` to `end` and holds it there, for `lift()`.
        func drag(from start: CGPoint, to end: CGPoint) async throws {
            try await touchDown(at: start)
            for step in 1...12 {
                try await Task.sleep(for: .milliseconds(20))
                let t = CGFloat(step) / 12
                finger.move(to: CGPoint(x: start.x + (end.x - start.x) * t, y: start.y + (end.y - start.y) * t))
            }
            try await Task.sleep(for: .milliseconds(100))
        }

        /// Puts the finger down once the tabs are on screen, as a person's can't come sooner: before, a
        /// Context Swipe doesn't start.
        private func touchDown(at point: CGPoint) async throws {
            try await waitForTabs()
            finger.down(at: point)
        }

        private func waitForTabs() async throws {
            for _ in 0..<100 where !tabs.isOnScreen { try await Task.sleep(for: .milliseconds(20)) }
            try #require(tabs.isOnScreen)
        }

        /// Swipes in from the right edge to `end` as UIKit reports it when the app stalls meanwhile: the pan
        /// begins only where the finger already is, its translation counted from there. Synthesized touches
        /// always begin on time, so this hands the Context Swipe a pan that says so.
        func swipeFromRightEdgeDuringAHitch(to end: CGPoint) async throws {
            try await waitForTabs()
            let gesture = try #require(
                tabs.view.gestureRecognizers?.lazy.compactMap { $0.delegate as? ContextSwipeGesture }.first)
            let pan = LatePan(at: end)
            let start = CGPoint(x: window.bounds.width - 3, y: end.y)
            #expect(gesture.gestureRecognizer(pan, shouldReceive: StubTouch(at: start)))
            for state in [UIGestureRecognizer.State.began, .ended] {
                pan.reported = state
                gesture.handle(pan)
            }
            try await settle()
        }

        /// Lifts the finger a `drag` left down, and waits for what it set off to settle.
        func lift() async throws {
            finger.up()
            try await settle()
        }

        /// Whether the Contexts show, rather than hide under an open Drawing or Book.
        var showsContexts: Bool { !tabs.view.isHidden }

        /// Waits until the transitions and springs a gesture set off are over.
        func settle() async throws {
            try await Task.sleep(for: .milliseconds(100))
            for _ in 0..<40 where tabs.settling != nil { try await Task.sleep(for: .milliseconds(50)) }
            try await Task.sleep(for: .milliseconds(600))
        }

        // MARK: Reading the window

        /// The title of the first swipe action showing: a row dragged open shows its buttons beside it.
        private func revealedAction() -> String? {
            var found: String?
            func visit(_ view: UIView) {
                guard found == nil, !view.isHidden, view.alpha > 0 else { return }
                if String(describing: type(of: view)).contains("SwipeAction"),
                    let label = view.firstSubview(ofType: UILabel.self)?.text, !label.isEmpty
                {
                    found = label
                    return
                }
                view.subviews.forEach(visit)
            }
            visit(window)
            return found
        }

        private static func tabController(in controller: UIViewController) -> ContextTabController? {
            if let tabs = controller as? ContextTabController { return tabs }
            return controller.children.lazy.compactMap(tabController(in:)).first
        }

        private static func seed(tasks: TaskStore, notes: NoteStore, bookmarks: BookmarkStore) {
            for title in ["Buy milk", "Book the dentist", "Reply to Anna", "Learn Rust", "Water the plants"] {
                _ = try? tasks.create(title: title, priority: 4, tags: [])
            }
            for title in ["Packing", "Reading list", "Reply to Anna"] {
                guard let note = try? notes.create(tags: []) else { continue }
                _ = try? notes.edit(id: note.id, title: title, body: "Some text")
            }
            for (address, title) in [("https://example.com/a", "Rust in Action"), ("https://example.org/b", "Design")] {
                let details = Details(title: title, site: "example", cover: nil, excerpt: "", author: "", published: "")
                _ = try? bookmarks.save(
                    address: address, details: details, title: "", tags: [], article: nil, images: [:])
            }
        }
    }

    /// A pan from the right edge that began only at `point`, moving left slower than a flick.
    private final class LatePan: UIScreenEdgePanGestureRecognizer {
        private let point: CGPoint
        var reported = State.possible

        init(at point: CGPoint) {
            self.point = point
            super.init(target: nil, action: nil)
            edges = .right
        }

        override var state: State {
            get { reported }
            set {}
        }
        override var numberOfTouches: Int { 1 }
        override func location(in _: UIView?) -> CGPoint { point }
        override func translation(in _: UIView?) -> CGPoint { .zero }
        override func velocity(in _: UIView?) -> CGPoint { CGPoint(x: -500, y: 0) }
    }

    private final class StubTouch: UITouch {
        private let point: CGPoint

        init(at point: CGPoint) {
            self.point = point
            super.init()
        }

        override func location(in _: UIView?) -> CGPoint { point }
    }

    extension UIView {
        fileprivate func contains<T: UIView>(_ type: T.Type) -> Bool { firstSubview(ofType: type) != nil }

        fileprivate func firstSubview<T: UIView>(ofType type: T.Type) -> T? {
            if let match = self as? T { return match }
            return subviews.lazy.compactMap { $0.firstSubview(ofType: type) }.first
        }
    }
#endif
