import SwiftUI

/// A Command as the menus show it: the first of the core's shortcuts for it
/// (`shortcuts()`), as a SwiftUI keyboard shortcut. The menus make the
/// shortcuts discoverable (Mac menu bar, iPad keyboard shortcut overlay);
/// the other keys of a Command reach the core through
/// `CanvasMetalView.pressKey`.
struct MenuShortcut {
    let command: Command
    let key: KeyEquivalent
    let modifiers: EventModifiers

    /// One per Command, in the core's order.
    static let all: [MenuShortcut] = {
        var seen: [Command] = []
        return shortcuts().compactMap { shortcut in
            let command = Command(shortcut.command)
            guard !seen.contains(command) else { return nil }
            seen.append(command)
            return MenuShortcut(shortcut, command)
        }
    }()

    private init(_ shortcut: Shortcut, _ command: Command) {
        self.command = command
        key =
            switch shortcut.key {
            case "backspace": .delete
            case "delete": .deleteForward
            case "escape": .escape
            case "enter": .return
            case "arrowleft": .leftArrow
            case "arrowright": .rightArrow
            case "arrowup": .upArrow
            case "arrowdown": .downArrow
            default: KeyEquivalent(Character(shortcut.key))
            }
        var modifiers: EventModifiers = []
        if shortcut.modifiers.meta { modifiers.insert(.command) }
        if shortcut.modifiers.shift { modifiers.insert(.shift) }
        if shortcut.modifiers.alt { modifiers.insert(.option) }
        if shortcut.modifiers.ctrl { modifiers.insert(.control) }
        self.modifiers = modifiers
    }

    /// The Command bound to `key` (see `Shortcut.key`) with `modifiers`.
    static func command(for key: String, _ modifiers: Modifiers) -> Command? {
        bindings.first { $0.key == key && $0.modifiers == modifiers }?.command
    }

    private static let bindings = shortcuts().map {
        (key: $0.key, modifiers: Modifiers($0.modifiers), command: Command($0.command))
    }
}

// The Editor's types as `shortcuts()` gives them (`interface/shortcuts.bind`): ticket 26 gives the Editor
// the generated ones, and these conversions go.

extension Modifiers {
    fileprivate init(_ modifiers: ShortcutModifiers) {
        self.init(shift: modifiers.shift, ctrl: modifiers.ctrl, alt: modifiers.alt, meta: modifiers.meta)
    }
}

extension Command {
    fileprivate init(_ command: ShortcutCommand) {
        switch command {
        case .setTool(let tool): self = .setTool(Tool(tool))
        case .toggleToolLock: self = .toggleToolLock
        case .undo: self = .undo
        case .redo: self = .redo
        case .duplicate: self = .duplicate
        case .delete: self = .delete
        case .group: self = .group
        case .ungroup: self = .ungroup
        case .moveInZOrder(let order): self = .moveInZOrder(ZOrder(order))
        case .align(let alignment): self = .align(Alignment(alignment))
        case .distribute(let distribution): self = .distribute(Distribution(distribution))
        case .selectAll: self = .selectAll
        case .zoomIn: self = .zoomIn
        case .zoomOut: self = .zoomOut
        case .resetZoom: self = .resetZoom
        case .zoomToFit: self = .zoomToFit
        case .finishLine: self = .finishLine
        case .finishLineOrEditText: self = .finishLineOrEditText
        }
    }
}

extension Tool {
    fileprivate init(_ tool: ShortcutTool) {
        switch tool {
        case .selection: self = .selection
        case .hand: self = .hand
        case .rectangle: self = .rectangle
        case .diamond: self = .diamond
        case .ellipse: self = .ellipse
        case .line: self = .line
        case .arrow: self = .arrow
        case .freedraw: self = .freedraw
        case .eraser: self = .eraser
        case .text: self = .text
        }
    }
}

extension ZOrder {
    fileprivate init(_ order: ShortcutZOrder) {
        switch order {
        case .forward: self = .forward
        case .backward: self = .backward
        case .toFront: self = .toFront
        case .toBack: self = .toBack
        }
    }
}

extension Alignment {
    fileprivate init(_ alignment: ShortcutAlignment) {
        switch alignment {
        case .left: self = .left
        case .centerHorizontally: self = .centerHorizontally
        case .right: self = .right
        case .top: self = .top
        case .centerVertically: self = .centerVertically
        case .bottom: self = .bottom
        }
    }
}

extension Distribution {
    fileprivate init(_ distribution: ShortcutDistribution) {
        switch distribution {
        case .horizontally: self = .horizontally
        case .vertically: self = .vertically
        }
    }
}

/// The Canvas's Commands in the app's menus, for the Drawing in front.
struct CanvasCommands: Commands {
    @FocusedValue(CanvasController.self) private var controller
    @FocusedValue(\.drawingFile) private var file
    #if os(macOS)
        @FocusedValue(\.backToGallery) private var backToGallery
    #endif

    var body: some Commands {
        // The main menu's items, with their shortcuts as on excalidraw.com.
        // A Mac has no main menu button on the Canvas: they are only here.
        CommandGroup(replacing: .saveItem) {
            #if os(macOS)
                // The Canvas has no Gallery button on a Mac: ⌘W, which would
                // close the Window, leaves the Drawing instead.
                if let backToGallery {
                    Button("Back to Gallery", action: backToGallery)
                        .keyboardShortcut("w")
                } else {
                    Button("Close") { NSApp.keyWindow?.performClose(nil) }
                        .keyboardShortcut("w")
                }
            #endif
            Button("Save a Copy…") { file?.saveCopy() }
                .keyboardShortcut("s")
                .disabled(file == nil)
            Button("Save As…") { file?.saveAs() }
                .keyboardShortcut("s", modifiers: [.command, .shift])
                .disabled(file == nil)
            if let savedTo = file?.savedTo {
                Text("Saved to \(savedTo)")
                Button("Stop Saving to File") { file?.stopSaving() }
            }
        }
        CommandGroup(replacing: .importExport) {
            Button("Export…") { file?.export() }
                .keyboardShortcut("e", modifiers: [.command, .shift])
                .disabled(file == nil || controller?.hasElements != true)
        }
        CommandGroup(replacing: .undoRedo) {
            items(for: [.undo, .redo])
        }
        // Select All and Delete stay the platform's own Edit items (see
        // `CanvasMetalView.selectAll` and `delete`), so that they are not
        // listed twice.
        CommandGroup(after: .pasteboard) {
            items(for: [.duplicate])
        }
        CommandGroup(after: .toolbar) {
            items(for: [.zoomIn, .zoomOut, .resetZoom, .zoomToFit])
            #if os(macOS)
                Divider()
                Toggle(
                    "Show Dimensions",
                    isOn: Binding(
                        get: { controller?.showDimensions ?? false }, set: { controller?.setShowDimensions($0) })
                )
                .disabled(controller == nil)
                if controller?.showDimensions == true {
                    Button("Set Unit…") { controller?.askUnit() }
                        .disabled(controller?.canSetUnit != true)
                    Button("Reset Unit") { controller?.resetUnit() }
                        .disabled(controller?.canResetUnit != true)
                }
            #endif
        }
        CommandMenu("Tools") {
            items { if case .setTool = $0 { true } else { false } }
            Divider()
            items(for: [.toggleToolLock])
        }
        CommandMenu("Arrange") {
            items(for: [.group, .ungroup])
            Divider()
            items { if case .moveInZOrder = $0 { true } else { false } }
            Divider()
            items { if case .align = $0 { true } else { false } }
            Divider()
            items { if case .distribute = $0 { true } else { false } }
        }
    }

    private func items(for commands: [Command]) -> some View {
        items { commands.contains($0) }
    }

    private func items(where included: @escaping (Command) -> Bool) -> some View {
        ForEach(Array(MenuShortcut.all.enumerated()), id: \.offset) { _, entry in
            if included(entry.command) {
                Button(Self.title(entry.command)) { controller?.perform(entry.command) }
                    .keyboardShortcut(entry.key, modifiers: entry.modifiers)
                    // Keys type into a text that is being edited.
                    .disabled(controller == nil || controller?.isEditingText == true)
            }
        }
    }

    static func title(_ command: Command) -> LocalizedStringResource {
        switch command {
        case .setTool(let tool): ToolBar.name(tool)
        case .toggleToolLock: "Keep Tool Selected"
        case .undo: "Undo"
        case .redo: "Redo"
        case .duplicate: "Duplicate"
        case .delete: "Delete"
        case .group: "Group Selection"
        case .ungroup: "Ungroup Selection"
        case .moveInZOrder(.forward): "Bring Forward"
        case .moveInZOrder(.backward): "Send Backward"
        case .moveInZOrder(.toFront): "Bring to Front"
        case .moveInZOrder(.toBack): "Send to Back"
        case .align(.left): "Align Left"
        case .align(.centerHorizontally): "Center Horizontally"
        case .align(.right): "Align Right"
        case .align(.top): "Align Top"
        case .align(.centerVertically): "Center Vertically"
        case .align(.bottom): "Align Bottom"
        case .distribute(.horizontally): "Distribute Horizontally"
        case .distribute(.vertically): "Distribute Vertically"
        case .selectAll: "Select All"
        case .zoomIn: "Zoom In"
        case .zoomOut: "Zoom Out"
        case .resetZoom: "Reset Zoom"
        case .zoomToFit: "Zoom to Fit"
        case .finishLine: "Finish Line"
        case .finishLineOrEditText: "Finish Line or Edit Text"
        }
    }
}

#if os(macOS)
    extension FocusedValues {
        /// Leaves the Drawing in front for the Gallery (File > Back to Gallery).
        var backToGallery: (() -> Void)? {
            get { self[BackToGalleryKey.self] }
            set { self[BackToGalleryKey.self] = newValue }
        }
    }

    private struct BackToGalleryKey: FocusedValueKey {
        typealias Value = () -> Void
    }
#endif
