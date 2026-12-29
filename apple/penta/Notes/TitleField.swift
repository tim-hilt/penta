import SwiftUI

/// The Title of a Note: one logical line (wrapping, never truncated) with Inline formatting, raw while focused and formatted
/// otherwise, and ⌘B, ⌘I and ⌘E on the selection. Unlike a Task's Title it has no Quick Add. It is
/// borderless and larger than the Body's headings, a heading of the page.
struct TitleField: View {
    @Binding var text: String
    /// Takes the keyboard focus when it appears.
    var autofocus = false
    @FocusState private var isFocused: Bool
    @Namespace private var field
    @State private var selection: TextSelection?
    /// The text as last seen, and what was selected in it: a paste over a selection is told from them.
    @State private var known = ""
    @State private var selected = NSRange()

    var body: some View {
        TextField("Title", text: $text, selection: $selection, axis: .vertical)
            .lineLimit(1...)
            .textFieldStyle(.plain)
            .font(Self.font)
            .focused($isFocused)
            .foregroundStyle(isFocused ? .primary : Color.clear)
            .overlay(alignment: .topLeading) {
                if !isFocused && !text.isEmpty {
                    Text(AttributedString(title: text)).font(Self.font).multilineTextAlignment(.leading)
                        .allowsHitTesting(false)
                }
            }
            .focusedSceneValue(\.formatText, isFocused ? TextFormatter(field: field) { format($0) } : nil)
            .onChange(of: text) { typed() }
            .onChange(of: selection) { moved() }
            .onAppear {
                isFocused = autofocus
                known = text
            }
            .accessibilityIdentifier("note-title")
    }

    /// Keeps the Title on one line; an address pasted over a selection makes it a link.
    private func typed() {
        if text.contains("\n") {
            text = text.replacingOccurrences(of: "\n", with: "")
            return
        }
        let before = known
        known = text
        if let link = LinkPaste.edit(from: before, selected: selected, to: text) {
            apply(link, to: before)
        }
    }

    /// Remembers the selection while it is of the text as `known`.
    private func moved() {
        guard text == known else { return }
        selected = selection?.utf16Range(in: text) ?? NSRange()
    }

    private static let font = SwiftUI.Font.largeTitle.bold()

    /// Toggles Inline formatting on the selection, which stays selected.
    private func format(_ kind: Inline) {
        let selected =
            selection?.utf16Range(in: text) ?? NSRange(location: text.utf16.count, length: 0)
        let edit = toggleInline(
            text: text, start: UInt32(selected.location), end: UInt32(selected.location + selected.length),
            kind: kind)
        apply(edit, to: text)
    }

    /// Applies a core edit to `original`, the text it was made for, and selects what it says.
    private func apply(_ edit: TextEdit, to original: String) {
        let replaced = NSRange(location: Int(edit.start), length: Int(edit.end - edit.start))
        let formatted = (original as NSString).replacingCharacters(in: replaced, with: edit.replacement)
        text = formatted
        known = formatted
        let after = NSRange(location: Int(edit.selectionStart), length: Int(edit.selectionEnd - edit.selectionStart))
        if let after = Range(after, in: formatted) { selection = TextSelection(range: after) }
    }
}

extension TextSelection {
    /// The UTF-16 range selected in `text`; none for no range, or one beyond `text`: a vertical
    /// TextField reports its cursor at 1 in empty text.
    func utf16Range(in text: String) -> NSRange? {
        guard case .selection(let range) = indices, range.upperBound <= text.endIndex else { return nil }
        return NSRange(range, in: text)
    }
}
