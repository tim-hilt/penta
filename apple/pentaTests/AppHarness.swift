#if os(macOS)
    import AppKit
    import SwiftUI
    import Testing

    @testable import penta

    /// Counts as the key window, without taking the focus from the app the user is in: a click in another window
    /// would only bring it to the front.
    private final class KeyWindow: NSWindow {
        override var canBecomeKey: Bool { true }
        override var isKeyWindow: Bool { true }
    }

    /// Takes a click though the tests' app isn't the active one.
    private final class ClickableHostingView<Content: View>: NSHostingView<Content> {
        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    }

    extension NSMenu {
        /// Picks the item `title`, of this menu or a palette or submenu in it.
        func pick(_ title: String, sourceLocation: SourceLocation = #_sourceLocation) throws {
            func find(_ menu: NSMenu) -> (NSMenu, Int)? {
                let index = menu.indexOfItem(withTitle: title)
                return index >= 0 ? (menu, index) : menu.items.lazy.compactMap(\.submenu).compactMap { find($0) }.first
            }
            let (found, index) = try #require(
                find(self), "no \(title) in \(items.map(\.title))", sourceLocation: sourceLocation)
            found.performActionForItem(at: index)
        }
    }

    /// The app's own views in a window of the test process, over temporary stores with the sample Tasks and
    /// Notes. Tests press what VoiceOver would and read back what shows, so they cover a control's wiring to
    /// the models without a simulator. What is iPhone's or iPad's alone (`#if os(iOS)`) stays with the UI tests.
    @MainActor final class AppHarness {
        let window: NSWindow
        let navigation = AppNavigation(remembering: nil)
        let tasks: TasksModel
        let tasksWindow: TasksWindow
        let tasksFolder: URL
        let notes: NotesModel
        let notesWindow: NotesWindow
        let bookmarks: BookmarksModel
        let bookmarksWindow: BookmarksWindow
        let drawings = DrawingsModel(store: .appDrawings(temporary: true))
        let drawingsWindow: DrawingsWindow

        enum Content {
            /// The whole Mac window.
            case app
            /// One Context's stack as an iPhone lays it out.
            case phone(AppContext)
            /// The Settings.
            case settings
            /// The open Drawing, `size` large: at a phone's size it has the phone's controls.
            case drawing
        }

        init(
            showing context: AppContext, as content: Content = .app, size: CGSize = CGSize(width: 1100, height: 800),
            prepare: (AppHarness) throws -> Void = { _ in }
        ) throws {
            let root = FileManager.default.temporaryDirectory
                .appending(path: "AppHarness-\(UUID().uuidString)", directoryHint: .isDirectory)
            tasksFolder = root.appending(path: "Tasks", directoryHint: .isDirectory)
            let taskStore = try TaskStore.open(root: tasksFolder.path)
            TasksModel.addSamples(to: taskStore)
            tasks = TasksModel(store: taskStore, folder: tasksFolder)
            tasksWindow = TasksWindow(over: tasks)
            tasksWindow.list = .filter(tasks.filters[0].id)
            let notesFolder = root.appending(path: "Notes", directoryHint: .isDirectory)
            let noteStore = try NoteStore.open(root: notesFolder.path)
            NotesModel.addSamples(to: noteStore, in: notesFolder, many: false)
            notes = NotesModel(store: noteStore)
            notesWindow = NotesWindow(over: notes)
            bookmarks = BookmarksModel(store: try BookmarkStore.open(root: root.appending(path: "Bookmarks").path))
            bookmarksWindow = BookmarksWindow(over: bookmarks)
            drawingsWindow = DrawingsWindow(over: drawings)
            let defaults = UserDefaults.isolated()
            let library = LibraryModel(
                core: try Library.open(root: root.appending(path: "Books").path),
                coversFolder: root.appending(path: "Covers"), defaults: defaults)
            let libraryWindow = LibraryWindow(over: library)
            navigation.selected = context
            window = KeyWindow(
                contentRect: CGRect(origin: .zero, size: size), styleMask: [.titled, .resizable], backing: .buffered,
                defer: false)
            window.isReleasedWhenClosed = false
            try prepare(self)

            let view: AnyView =
                switch content {
                case .app:
                    AnyView(
                        ContentView(
                            tasksWindow: tasksWindow, notesWindow: notesWindow, bookmarksWindow: bookmarksWindow,
                            libraryWindow: libraryWindow, drawingsWindow: drawingsWindow, navigation: navigation))
                case .phone(let context):
                    AnyView(ContextRoot(context: context).environment(\.horizontalSizeClass, .compact))
                case .settings: AnyView(SettingsView())
                case .drawing:
                    AnyView(
                        DrawingView(
                            drawing: try #require(drawingsWindow.open),
                            export: DrawingCopy(name: "", window: drawingsWindow), onBack: {}))
                }
            // As `PentaApp` and `ContentView` give it.
            window.contentView = ClickableHostingView(
                rootView: view.environment(navigation).environment(tasksWindow).environment(notesWindow)
                    .environment(bookmarksWindow).environment(libraryWindow).environment(drawingsWindow)
                    .environment(CloudBackingModel(credentials: .forLaunch()))
                    .environment(ReaderSettings(defaults: defaults)).environment(library).environment(drawings)
                    .environment(tasks).environment(notes).environment(bookmarks).environment(AppearancePreview()))
            window.setContentSize(size)
            window.makeKeyAndOrderFront(nil)
            TestWindows.keep(window)
        }

        // MARK: What shows

        /// What an element is known by: its identifier, or the text it shows or is read as, whole or its start.
        enum Name: ExpressibleByStringLiteral, CustomStringConvertible {
            case id(String)
            case text(String)
            case starting(String)

            init(stringLiteral value: String) { self = .text(value) }
            var description: String {
                switch self {
                case .id(let id): "#\(id)"
                case .text(let text): "“\(text)”"
                case .starting(let start): "“\(start)…”"
                }
            }
        }

        /// An element of the accessibility tree: a view, or SwiftUI's stand-in for one.
        @MainActor struct Element {
            let object: NSObject

            /// SwiftUI's stand-ins answer the accessibility selectors without conforming to the protocol; a list's
            /// rows only answer the older attributes.
            private func value(_ key: String, _ attribute: NSAccessibility.Attribute? = nil) -> Any? {
                if object.responds(to: NSSelectorFromString(key)) { return object.value(forKey: key) }
                guard let attribute, object.responds(to: Self.attributeValue) else { return nil }
                return object.perform(Self.attributeValue, with: attribute.rawValue)?.takeUnretainedValue()
            }
            private static let attributeValue = NSSelectorFromString("accessibilityAttributeValue:")
            private func string(_ key: String) -> String? {
                let value = value(key)
                return (value as? NSAttributedString)?.string ?? value as? String
            }
            var id: String? { string("accessibilityIdentifier") }
            var texts: [String] {
                ["accessibilityLabel", "accessibilityTitle", "accessibilityValue"].compactMap(string)
            }
            var children: [Element] {
                (value("accessibilityChildren", .children) as? [NSObject] ?? []).map(Element.init)
            }
            var isOn: Bool { (value("accessibilityValue") as? NSNumber)?.boolValue ?? false }
            var isSelected: Bool { flag("isAccessibilitySelected") }
            var isEnabled: Bool { flag("isAccessibilityEnabled") }
            private func flag(_ key: String) -> Bool {
                object.responds(to: NSSelectorFromString(key)) && object.value(forKey: key) as? Bool ?? false
            }
            /// On screen.
            var frame: CGRect { (value("accessibilityFrame") as? NSValue)?.rectValue ?? .zero }

            /// Presses it as VoiceOver does; false if it can't be. (Whether the press did anything isn't told: a
            /// switch turns and answers no.)
            func press() -> Bool {
                let press = #selector(NSAccessibilityProtocol.accessibilityPerformPress)
                guard object.responds(to: press) else { return false }
                typealias Press = @convention(c) (NSObject, Selector) -> Bool
                _ = unsafeBitCast(object.method(for: press), to: Press.self)(object, press)
                return true
            }

            func matches(_ name: Name) -> Bool {
                switch name {
                case .id(let id): self.id == id
                case .text(let text): texts.contains(text)
                case .starting(let start): texts.contains { $0.hasPrefix(start) }
                }
            }

            /// This element and all below it, in reading order.
            var all: [Element] { [self] + children.flatMap(\.all) }
            func first(_ name: Name) -> Element? { all.first { $0.matches(name) } }
            func shows(_ name: Name) -> Bool { first(name) != nil }
        }

        /// The sheet in front, or the window.
        var front: NSWindow {
            var front = window
            while let sheet = front.attachedSheet { front = sheet }
            return front
        }

        var screen: Element { Element(object: front) }
        func shows(_ name: Name) -> Bool { screen.shows(name) }

        /// The row of the Task `title` in the list.
        func row(_ title: String) -> Element? {
            Element(object: window).all.first { $0.matches(.id("task-row")) && $0.shows(.text(title)) }
        }

        /// The element `name`, once it shows.
        func find(_ name: Name, sourceLocation: SourceLocation = #_sourceLocation) async throws -> Element {
            _ = await eventually { self.shows(name) }
            return try #require(
                screen.first(name), "\(name) doesn't show, but \(screen.all.flatMap(\.texts).filter { !$0.isEmpty })",
                sourceLocation: sourceLocation)
        }

        /// The first view of `type` in the front window, its title bar included.
        func view<T: NSView>(_ type: T.Type) -> T? {
            func first(in view: NSView?) -> T? {
                view as? T ?? view?.subviews.lazy.compactMap { first(in: $0) }.first
            }
            return first(in: front.contentView?.superview)
        }

        // MARK: What the user does

        /// Presses the element `name`, the first or the `last` one, once it shows.
        func press(
            _ name: Name, last: Bool = false, sourceLocation: SourceLocation = #_sourceLocation
        ) async throws {
            let first = try await find(name, sourceLocation: sourceLocation)
            let element = last ? screen.all.last { $0.matches(name) } ?? first : first
            #expect(element.press(), "\(name) can't be pressed", sourceLocation: sourceLocation)
        }

        /// Clicks at a point of the front window, from its top left, or drags from it to `end`.
        func click(at point: CGPoint, thenDragTo end: CGPoint? = nil) throws {
            let height = front.contentView?.bounds.height ?? 0
            func event(_ type: NSEvent.EventType, _ at: CGPoint) throws -> NSEvent {
                try #require(
                    NSEvent.mouseEvent(
                        with: type, location: CGPoint(x: at.x, y: height - at.y), modifierFlags: [],
                        timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: front.windowNumber,
                        context: nil, eventNumber: 0, clickCount: 1, pressure: 1))
            }
            let down = try event(.leftMouseDown, point)
            let drags = try end.map { end in
                try [CGPoint(x: (point.x + end.x) / 2, y: (point.y + end.y) / 2), end].map {
                    try event(.leftMouseDragged, $0)
                }
            }
            let up = try event(.leftMouseUp, end ?? point)
            let view = try #require(front.contentView?.superview?.hitTest(down.locationInWindow))
            if view.acceptsFirstMouse(for: down) {
                // Queued, as a person's are: a view that tracks the mouse takes the rest from there.
                for event in [down] + (drags ?? []) + [up] { NSApp.postEvent(event, atStart: false) }
            } else {
                // The tests' app isn't the active one, so the window would take the click as one to activate it.
                view.mouseDown(with: down)
                drags?.forEach(view.mouseDragged)
                view.mouseUp(with: up)
            }
        }

        /// The context menu of `element`, as a right click on it opens.
        func contextMenu(of element: Element, sourceLocation: SourceLocation = #_sourceLocation) throws -> NSMenu {
            let frame = front.convertFromScreen(element.frame)
            let event = try #require(
                NSEvent.mouseEvent(
                    with: .rightMouseDown, location: CGPoint(x: frame.midX, y: frame.midY), modifierFlags: [],
                    timestamp: 0, windowNumber: front.windowNumber, context: nil, eventNumber: 0, clickCount: 1,
                    pressure: 1))
            var view = front.contentView?.superview?.hitTest(event.locationInWindow)
            while let current = view {
                if let menu = current.menu(for: event) { return menu }
                view = current.superview
            }
            return try #require(nil as NSMenu?, "no context menu", sourceLocation: sourceLocation)
        }

        /// Types `text` into the text field or editor `name`, at the end; "\n" is Return.
        func type(_ text: String, into name: Name, sourceLocation: SourceLocation = #_sourceLocation) async throws {
            let element = try await find(name, sourceLocation: sourceLocation)
            let views = element.all.lazy.compactMap { element -> NSView? in
                element.object as? NSTextView ?? (element.object as? NSCell)?.controlView
            }
            let view = try #require(views.first, "\(name) takes no text", sourceLocation: sourceLocation)
            try await type(text, into: view, sourceLocation: sourceLocation)
        }

        /// Types `text` into the search field of the sheet in front.
        func search(_ text: String, sourceLocation: SourceLocation = #_sourceLocation) async throws {
            _ = await eventually { self.view(NSSearchField.self) != nil }
            let found = try #require(view(NSSearchField.self), "no search field", sourceLocation: sourceLocation)
            try await type(text, into: found, sourceLocation: sourceLocation)
        }

        private func type(_ text: String, into view: NSView, sourceLocation: SourceLocation) async throws {
            if front.firstResponder !== view, (view as? NSControl)?.currentEditor() == nil {
                front.makeFirstResponder(view)
            }
            let editor = try #require(
                view as? NSTextView ?? (view as? NSControl)?.currentEditor() as? NSTextView,
                sourceLocation: sourceLocation)
            for letter in text {
                editor.insertText(String(letter), replacementRange: NSRange(location: NSNotFound, length: 0))
                // The view takes each letter in by itself, as at a person's pace: a Return along with the letters
                // before it would be a paste.
                await withCheckedContinuation { typed in RunLoop.main.perform { typed.resume() } }
                front.contentView?.layoutSubtreeIfNeeded()
            }
        }

        /// Opens the menu of the button `name` and picks its item `title`.
        func pick(
            _ title: String, from name: Name, sourceLocation: SourceLocation = #_sourceLocation
        ) async throws {
            // Open, a menu holds the main thread until it closes: it is picked from as it opens.
            @MainActor final class Picked { var result: Result<Void, any Error>? }
            let picked = Picked()
            let observer = NotificationCenter.default.addObserver(
                forName: NSMenu.didBeginTrackingNotification, object: nil, queue: nil
            ) { notification in
                nonisolated(unsafe) let menu = notification.object as? NSMenu  // posted on the main thread
                MainActor.assumeIsolated {
                    // Once it tracks: a menu closed any sooner never lets go of the mouse.
                    RunLoop.main.perform(inModes: [.eventTracking]) {
                        MainActor.assumeIsolated {
                            guard let menu, picked.result == nil else { return }
                            picked.result = Result { try menu.pick(title, sourceLocation: sourceLocation) }
                            menu.cancelTracking()
                        }
                    }
                }
            }
            defer { NotificationCenter.default.removeObserver(observer) }
            try await press(name, sourceLocation: sourceLocation)
            _ = await eventually { picked.result != nil }
            try #require(picked.result, "\(name) opens no menu", sourceLocation: sourceLocation).get()
        }

        /// Presses ⌘ and `key`.
        func pressCommand(_ key: String, sourceLocation: SourceLocation = #_sourceLocation) throws {
            let event = try #require(
                NSEvent.keyEvent(
                    with: .keyDown, location: .zero, modifierFlags: .command, timestamp: 0,
                    windowNumber: front.windowNumber, context: nil, characters: key,
                    charactersIgnoringModifiers: key, isARepeat: false, keyCode: 0))
            #expect(front.performKeyEquivalent(with: event), "⌘\(key) does nothing", sourceLocation: sourceLocation)
        }

        /// Clicks in the middle of what `find` gives, once it is there and holds still: not while it slides in.
        func click(_ find: () -> Element?, sourceLocation: SourceLocation = #_sourceLocation) async throws {
            var (last, still) = (CGRect.null, 0)
            _ = await eventually {
                let frame = find()?.frame ?? .null
                still = frame == last && !frame.isNull ? still + 1 : 0
                last = frame
                return still == 5
            }
            try click(at: try #require(find(), "nothing to click", sourceLocation: sourceLocation).frame)
        }

        /// Clicks in the middle of `frame`, which is on screen.
        func click(at frame: CGRect) throws {
            let frame = front.convertFromScreen(frame)
            try click(at: CGPoint(x: frame.midX, y: (front.contentView?.bounds.height ?? 0) - frame.midY))
        }
    }
#endif
