import CoreGraphics
import Foundation
import Testing

@testable import penta

/// A Video in a Description: its length, its first frame read from the file, and Backspace on its line.
@MainActor @Suite struct VideoAttachmentsTests {
    @Test(arguments: [
        (0.0, "0:00"), (7.4, "0:07"), (59.6, "1:00"), (125, "2:05"), (3600, "1:00:00"), (3725, "1:02:05"),
    ])
    func lengthShowsMinutesAndSecondsAndHoursFromAnHour(seconds: Double, text: String) {
        #expect(VideoLength.text(seconds: seconds) == text)
    }

    /// The red, green and blue of the pixel at `x`, `y` (from the top left) of an image made by `VideoFace`.
    private func pixel(_ image: CGImage, x: Int, y: Int) -> [UInt8] {
        let bytes = CFDataGetBytePtr(image.dataProvider!.data)!
        let offset = y * image.bytesPerRow + x * 4
        return [bytes[offset], bytes[offset + 1], bytes[offset + 2]]
    }

    // The simulator's AVAssetWriter sometimes never calls `finishWriting` back, on any thread (in 4 of
    // ~20 full runs); macOS and devices are fine.
    #if targetEnvironment(simulator)
        @Test(.disabled("The iOS simulator's AVAssetWriter hangs intermittently"))
    #else
        @Test
    #endif
    func theFaceShowsTheFirstFrameOfTheFileAndFillsTheSameSizeAsWithoutOne() async throws {
        let url = FileManager.default.temporaryDirectory.appending(path: "\(UUID().uuidString).mp4")
        defer { try? FileManager.default.removeItem(at: url) }
        try #require(SampleVideo.mp4()).write(to: url)

        let face = try #require(await VideoFirstFrame.face(of: url).image)
        let empty = try #require(VideoFace.render(frame: nil, length: nil))

        #expect((face.width, face.height) == (empty.width, empty.height))
        // Left of the play button, inside the square frame, which the sample paints grey.
        #expect(pixel(face, x: 480, y: 360)[0] > 45)
        #expect(pixel(empty, x: 480, y: 360)[0] < 40)
    }

    @Test func aVideoWhoseFileIsMissingIsNotDrawn() {
        let source = AttachmentSource(add: { _ in nil }, read: { _ in nil }, file: { _ in nil })
        #expect(VideoAttachments(source).attachment(for: "aaaaaaaaaaaa.mp4") == nil)
    }

    @Test func backspaceAtTheStartOfTheLineAfterAVideoRemovesItsLineWhole() {
        let text = "one\n![](aaaaaaaaaaaa.mp4)\ntwo"
        let caret = ("one\n![](aaaaaaaaaaaa.mp4)\n" as NSString).length

        let range = BlockRemoval.range(in: text, caret: caret)

        #expect(range == NSRange(location: 4, length: caret - 4))
        #expect((text as NSString).replacingCharacters(in: range!, with: "") == "one\ntwo")
    }

    @Test func backspaceAfterAnImageRemovesItToo() {
        #expect(BlockRemoval.range(in: "![](a.png)\nx", caret: 11) == NSRange(location: 0, length: 11))
    }

    @Test func backspaceElsewhereIsLeftToTheTextView() {
        #expect(BlockRemoval.range(in: "one\n![](a.mp4)\ntwo", caret: 3) == nil)
        #expect(BlockRemoval.range(in: "one\n![](a.mp4)\ntwo", caret: 13) == nil)  // on the line itself
        #expect(BlockRemoval.range(in: "text ![](a.mp4)\ntwo", caret: 16) == nil)  // not a block
    }
}
