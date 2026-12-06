import Foundation
import Testing

@testable import penta

/// Image Files: a PNG with the Drawing embedded, and reading a Drawing from
/// a file's bytes.
@MainActor @Suite struct ImageFilesTests {
    private let drawing = Data(
        #"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"rectangle","x":0,"y":0,"width":10,"height":10}]}"#
            .utf8)
    private let picture = RenderedImage(width: 2, height: 2, bgra: [UInt8](repeating: 255, count: 16))

    @Test func aDrawingPutIntoAnImageFileComesOutAgain() throws {
        let file = ImageFiles.make(picture: picture, drawing: drawing)

        #expect(RenderedImage(pngData: file) == picture, "still the picture")
        #expect(ImageFiles.readDrawing(file) == drawing)
    }

    /// The embedded Drawing is RFC 1950 zlib, as excalidraw.com's pako inflates it:
    /// header, deflate, then the Adler-32 of the Drawing.
    @Test func theEmbeddedDrawingIsAZlibStream() throws {
        for (bytes, adler) in [
            (Data("Wikipedia".utf8), 0x11E6_0398), (Data(repeating: 0xFF, count: 100_000), 0x149A_302C),
        ] {
            let file = ImageFiles.make(picture: picture, drawing: bytes)

            guard case .compressed(let zlib) = extractDrawing(png: file) else {
                Issue.record("no compressed Drawing")
                return
            }
            #expect(zlib.prefix(2) == Data([0x78, 0x9C]))
            #expect(zlib.suffix(4).reduce(0) { $0 << 8 | Int($1) } == adler)
        }
    }

    @Test func anEmptyDrawingGetsABlankWhitePicture() throws {
        let file = ImageFiles.make(picture: nil, drawing: drawing)

        let blank = try #require(RenderedImage(pngData: file))
        #expect(blank.pixel(0, 0) == (255, 255, 255))
        #expect(ImageFiles.readDrawing(file) == drawing)
    }

    @Test func readsExcalidrawJSON() {
        #expect(ImageFiles.readDrawing(drawing) == drawing)
    }

    @Test func otherBytesAreNotADrawing() {
        #expect(ImageFiles.readDrawing(Data("hello".utf8)) == nil)
        #expect(ImageFiles.readDrawing(picture.pngData()) == nil, "a PNG without a Drawing")
        #expect(ImageFiles.readDrawing(Data()) == nil)
    }

    @Test func aBrokenEmbeddedDrawingIsNotADrawing() throws {
        let file = try #require(embedDrawing(png: picture.pngData(), deflated: Data("not zlib at all".utf8)))

        #expect(ImageFiles.readDrawing(file) == nil)
    }
}
