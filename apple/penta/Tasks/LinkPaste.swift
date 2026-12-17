import Foundation

/// A paste of an address over selected text, told from the change it made to a field's text: for
/// the fields SwiftUI draws, whose paste can't be taken over. The core decides (`pasteLink`).
enum LinkPaste {
    /// The core's edit when `new` is `old` with the UTF-16 range `selected` replaced by what was
    /// pasted; none for any other change, and when the core leaves the paste ordinary.
    static func edit(from old: String, selected: NSRange, to new: String) -> TextEdit? {
        let (old16, new16) = (Array(old.utf16), Array(new.utf16))
        let (head, tail) = (selected.location, old16.count - NSMaxRange(selected))
        guard selected.length > 0, head >= 0, tail >= 0, new16.count > head + tail,
            new16[..<head] == old16[..<head], new16.suffix(tail) == old16.suffix(tail)
        else { return nil }
        let pasted = String(decoding: new16[head..<(new16.count - tail)], as: UTF16.self)
        return pasteLink(text: old, start: UInt32(head), end: UInt32(NSMaxRange(selected)), pasted: pasted)
    }
}
