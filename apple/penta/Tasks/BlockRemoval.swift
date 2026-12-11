import Foundation

/// Backspace on an Image or Video removes its line whole, not a character of its reference.
enum BlockRemoval {
    /// The range to remove for a Backspace with the caret at `caret` (UTF-16) at the start of the line
    /// after an Image or Video: that line with its line break. Nil elsewhere, where the line is raw or
    /// no block is.
    static func range(in text: String, caret: Int) -> NSRange? {
        let blocks = parseDescription(text: text).blocks.filter { [.image, .video].contains($0.kind) }
        guard let block = blocks.first(where: { Int($0.end) + 1 == caret }) else { return nil }
        return NSRange(location: Int(block.start), length: caret - Int(block.start))
    }
}
