import Foundation
import Testing

@testable import penta

/// What the Attach button does with what is picked: it goes into the Description in order,
/// each on a line of its own, at the cursor or else at the end.
@MainActor @Suite struct InsertAttachmentsTests {
    /// A text view whose pictures are kept as the name in their bytes.
    private func makeView(_ text: String, cursor: Int? = nil) -> MarkdownTextView {
        let view = MarkdownTextView(usingTextLayoutManager: true)
        view.attachments = AttachmentSource(add: { String(decoding: $0, as: UTF8.self) }, read: { _ in nil })
        set(text, of: view)
        if let cursor {
            view.hasCursor = true
            select(NSRange(location: cursor, length: 0), in: view)
        }
        return view
    }

    #if canImport(UIKit)
        private func set(_ text: String, of view: MarkdownTextView) { view.text = text }
        private func select(_ range: NSRange, in view: MarkdownTextView) { view.selectedRange = range }
        private func text(of view: MarkdownTextView) -> String { view.text }
    #else
        private func set(_ text: String, of view: MarkdownTextView) { view.string = text }
        private func select(_ range: NSRange, in view: MarkdownTextView) { view.setSelectedRange(range) }
        private func text(of view: MarkdownTextView) -> String { view.string }
    #endif

    private func pictures(_ names: String...) -> [AttachmentItem] { names.map { .picture(Data($0.utf8)) } }

    @Test func severalPicturesGoInInPickingOrderEachOnItsOwnLine() {
        let view = makeView("ab", cursor: 1)

        view.insertAttachments(pictures("1.png", "2.png"))

        #expect(text(of: view) == "a\n![](1.png)\n![](2.png)\nb")
    }

    @Test func withoutACursorPicturesGoAtTheEnd() {
        let view = makeView("Note")

        view.insertAttachments(pictures("1.png"))

        #expect(text(of: view) == "Note\n![](1.png)\n")
    }

    @Test func whatIsNoImageIsSkipped() {
        let view = makeView("Note")
        view.attachments = AttachmentSource(add: { _ in nil }, read: { _ in nil })

        view.insertAttachments(pictures("1.png"))

        #expect(text(of: view) == "Note")
    }

    // MARK: Videos

    private func fixture(_ name: String) -> URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appending(path: "../../crates/base/tests/fixtures/\(name)").standardized
    }

    /// A text view that keeps a file as its name, if that is an MP4 or MOV, and counts refusals.
    private func makeVideoView(_ text: String, refused: @escaping () -> Void = {}) -> MarkdownTextView {
        let view = makeView(text)
        view.attachments = AttachmentSource(
            add: { _ in nil }, read: { _ in nil },
            addFile: { url in ["mp4", "mov"].contains(url.pathExtension) ? url.lastPathComponent : nil })
        view.onRefused = refused
        return view
    }

    @Test func videosAndPicturesPickedTogetherGoInInPickingOrder() {
        let view = makeVideoView("")
        view.attachments?.add = { String(decoding: $0, as: UTF8.self) }

        view.insertAttachments([.file(fixture("small.mp4")), .picture(Data("1.png".utf8)), .file(fixture("small.mov"))])

        #expect(text(of: view) == "![](small.mp4)\n![](1.png)\n![](small.mov)\n")
    }

    @Test func anUnsupportedVideoIsRefusedAndNothingIsInserted() {
        var refusals = 0
        let view = makeVideoView("Note") { refusals += 1 }

        view.insertAttachments([.file(fixture("not-a-video.txt"))])

        #expect(text(of: view) == "Note")
        #expect(refusals == 1)
    }

    @Test func aTemporaryFileIsDeletedOnceTaken() throws {
        let copy = FileManager.default.temporaryDirectory.appending(path: "\(UUID().uuidString).mp4")
        try FileManager.default.copyItem(at: fixture("small.mp4"), to: copy)
        let view = makeVideoView("")

        view.insertAttachments([.file(copy, isTemporary: true)])

        #expect(!FileManager.default.fileExists(atPath: copy.path))
    }

    @Test func aFileOfAVideoIsToldFromAnImageAndTheRest() {
        #expect({ if case .file? = AttachmentItem(file: fixture("small.mp4")) { true } else { false } }())
        #expect(AttachmentItem(file: fixture("not-a-video.txt")) == nil)
    }
}
