import Foundation
import SwiftUI
import Testing

@testable import penta

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// An address pasted over selected text makes it a link, in the Live Preview editor (Paste and
/// Paste and Match Style) and, told from the change, in the fields SwiftUI draws.
@MainActor @Suite struct PasteLinkTests {
    private func makeView(_ text: String, selecting range: NSRange) -> MarkdownTextView {
        let view = MarkdownTextView(usingTextLayoutManager: true)
        #if canImport(UIKit)
            view.text = text
            view.selectedRange = range
        #else
            view.string = text
            view.setSelectedRange(range)
        #endif
        return view
    }

    #if canImport(UIKit)
        private func text(of view: MarkdownTextView) -> String { view.text }
        private func selection(of view: MarkdownTextView) -> NSRange { view.selectedRange }
        private func copy(_ string: String) { UIPasteboard.general.string = string }
    #else
        private func text(of view: MarkdownTextView) -> String { view.string }
        private func selection(of view: MarkdownTextView) -> NSRange { view.selectedRange() }
        private func copy(_ string: String) {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(string, forType: .string)
        }
    #endif

    @Test func pastingAnAddressOverTextMakesALinkWithTheCaretAfterIt() {
        let view = makeView("see here now", selecting: NSRange(location: 4, length: 4))
        copy(" https://x.y/a\n")

        view.paste(nil)

        #expect(text(of: view) == "see [here](https://x.y/a) now")
        #expect(selection(of: view) == NSRange(location: 25, length: 0))
    }

    @Test func pastingOverSeveralLinesWrapsEachInOneChange() {
        let view = makeView("# a b\n`c`\n- d", selecting: NSRange(location: 2, length: 11))
        copy("https://x.y")

        view.paste(nil)

        #expect(text(of: view) == "# [a b](https://x.y)\n`c`\n- [d](https://x.y)")
        #expect(selection(of: view) == NSRange(location: 43, length: 0))
    }

    @Test func pasteAndMatchStyleMakesALinkToo() {
        let view = makeView("see here", selecting: NSRange(location: 4, length: 4))
        copy("https://x.y")

        #if canImport(UIKit)
            view.pasteAndMatchStyle(nil)
        #else
            view.pasteAsPlainText(nil)
        #endif

        #expect(text(of: view) == "see [here](https://x.y)")
    }

    @Test func otherPastesStayOrdinary() {
        let view = makeView("see here", selecting: NSRange(location: 4, length: 4))
        copy("some words")
        view.paste(nil)
        #expect(text(of: view) == "see some words")

        let caret = makeView("see ", selecting: NSRange(location: 4, length: 0))
        copy("https://x.y")
        caret.paste(nil)
        #expect(text(of: caret) == "see https://x.y")
    }

    // MARK: Fields SwiftUI draws

    @Test func aChangeThatReplacedTheSelectionByAnAddressIsALinkPaste() {
        let edit = LinkPaste.edit(
            from: "see 😀 now", selected: NSRange(location: 4, length: 2), to: "see https://x.y now")

        #expect(edit?.replacement == "[😀](https://x.y)")
        #expect(edit?.start == 4 && edit?.end == 6)
    }

    @Test func otherChangesAreNoLinkPaste() {
        let selected = NSRange(location: 4, length: 4)
        #expect(LinkPaste.edit(from: "see here", selected: selected, to: "see words") == nil)
        #expect(LinkPaste.edit(from: "see here", selected: selected, to: "sea https://x.y") == nil)
        #expect(
            LinkPaste.edit(from: "see here", selected: NSRange(location: 4, length: 0), to: "see https://x.yhere")
                == nil)
        #expect(LinkPaste.edit(from: "see", selected: NSRange(location: 4, length: 4), to: "see https://x.y") == nil)
    }

    @Test func aSelectionBeyondTheTextSelectsNothing() {
        // A vertical TextField reports its cursor at 1 in an empty Title.
        let other = "x"
        let selection = TextSelection(range: other.endIndex..<other.endIndex)

        #expect(selection.utf16Range(in: "") == nil)
        #expect(selection.utf16Range(in: "ab") == NSRange(location: 1, length: 0))
    }
}
