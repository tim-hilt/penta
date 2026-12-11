import Foundation
import Testing

@testable import penta

/// What the Attach button does with the pictures picked: they go into the Description in order,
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

    private func pictures(_ names: String...) -> [Data] { names.map { Data($0.utf8) } }

    @Test func severalPicturesGoInInPickingOrderEachOnItsOwnLine() {
        let view = makeView("ab", cursor: 1)

        view.insertAttachments(pictures("1.png", "2.png"))

        #expect(text(of: view) == "a\n![](1.png)\n![](2.png)\nb")
    }

    @Test func withoutACursorPicturesGoAtTheEnd() {
        let view = makeView("Note")

        view.insertAttachments(pictures("1.png"))

        #expect(text(of: view).hasPrefix("Note"))
        #expect(text(of: view).hasSuffix("![](1.png)") || text(of: view).hasSuffix("![](1.png)\n"))
    }

    @Test func whatIsNoImageIsSkipped() {
        let view = makeView("Note")
        view.attachments = AttachmentSource(add: { _ in nil }, read: { _ in nil })

        view.insertAttachments(pictures("1.png"))

        #expect(text(of: view) == "Note")
    }
}
