import Foundation
import Testing

@testable import pkm

/// Image Files: a PNG with the Drawing embedded, and reading a Drawing from
/// a file's bytes.
@MainActor @Suite struct ImageFilesTests {
    private struct FakePainter: Painter {
        let picture: RenderedImage?
        func paint(_ scope: ExportScope) -> RenderedImage? { picture }
    }

    private let drawing = Data(
        #"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"rectangle","x":0,"y":0,"width":10,"height":10}]}"#
            .utf8)
    private let picture = RenderedImage(width: 2, height: 2, bgra: [UInt8](repeating: 255, count: 16))

    @Test func aDrawingPutIntoAnImageFileComesOutAgain() throws {
        let file = try #require(ImageFiles.make(FakePainter(picture: picture), drawing: drawing, scope: .scene))

        #expect(RenderedImage(pngData: file) == picture, "still the picture")
        #expect(ImageFiles.readDrawing(file) == drawing)
    }

    @Test func nothingToDrawMakesNoImageFile() {
        #expect(ImageFiles.make(FakePainter(picture: nil), drawing: drawing, scope: .selection) == nil)
    }

    @Test func anEmptyDrawingGetsABlankWhitePicture() throws {
        let file = ImageFiles.makeWhole(FakePainter(picture: nil), drawing: drawing)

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
