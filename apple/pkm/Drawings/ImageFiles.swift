import Compression
import Foundation

/// Draws the picture of a scope; nil if there is nothing to draw. A port, so
/// that tests need no GPU.
@MainActor protocol Painter {
    func paint(_ scope: ExportScope) -> RenderedImage?
}

/// The offscreen export renderer (`PNGExport`) as a `Painter`.
struct EditorPainter: Painter {
    let editor: Editor

    func paint(_ scope: ExportScope) -> RenderedImage? { PNGExport.render(editor, scope: scope) }
}

/// The offscreen export renderer for a Drawing that is not open: loads it into an
/// `Editor` of its own. Paints nothing for bytes that are no Drawing.
struct DrawingPainter: Painter {
    let drawing: Data

    func paint(_ scope: ExportScope) -> RenderedImage? {
        PNGExport.frame(ofDrawing: drawing, scope: scope).flatMap(PNGExport.draw)
    }
}

/// Image Files (ADR-0041; not the core's `ImageFile`, a pasted picture): a PNG of a Drawing with the Drawing embedded. The
/// core owns the container; this deflates and inflates with the system's zlib
/// and draws the picture.
enum ImageFiles {
    /// The suffix of an Image File's name.
    static let suffix = ".excalidraw.png"

    /// Whether the file is an Image File (or any PNG) by its name; decides what
    /// a Disk File is written as.
    static func isImageFile(_ url: URL) -> Bool { url.pathExtension.lowercased() == "png" }

    /// The name of a Drawing made from the file `fileName`: without
    /// `.excalidraw.png`, `.png` or `.excalidraw`.
    static func drawingName(ofFile fileName: String) -> String {
        for suffix in [Self.suffix, ".png", ".excalidraw"] where fileName.lowercased().hasSuffix(suffix) {
            return String(fileName.dropLast(suffix.count))
        }
        return fileName
    }

    /// The Image File of the Drawing `drawing`: the picture of `scope` with the
    /// Drawing embedded. Nil if there is nothing to draw.
    @MainActor static func make(_ painter: Painter, drawing: Data, scope: ExportScope) -> Data? {
        guard let picture = painter.paint(scope) else { return nil }
        return embed(picture.pngData(), drawing)
    }

    /// The Image File of the whole `drawing`. An empty Drawing gets a small
    /// blank white picture, so that the file stays a valid PNG.
    @MainActor static func makeWhole(_ painter: Painter, drawing: Data) -> Data {
        makeWhole(picture: painter.paint(.scene), drawing: drawing)
    }

    /// As `makeWhole(_:drawing:)` with the picture already drawn (nil: nothing to draw).
    nonisolated static func makeWhole(picture: RenderedImage?, drawing: Data) -> Data {
        embed((picture ?? blank).pngData(), drawing)!
    }

    /// The Drawing in a file: `.excalidraw` JSON, an Image File, or any PNG
    /// with a Drawing embedded. Nil for other bytes: not a Drawing.
    static func readDrawing(_ bytes: Data) -> Data? {
        var drawing = bytes
        switch extractDrawing(png: bytes) {
        case .compressed(let deflated):
            guard let inflated = inflate(deflated) else { return nil }  // a broken chunk
            drawing = inflated
        case .plain(let plain): drawing = plain
        case nil: break
        }
        return isDrawing(bytes: drawing) ? drawing : nil
    }

    private static let blankSide = 32
    private static let blank = RenderedImage(
        width: blankSide, height: blankSide,
        bgra: [UInt8](repeating: 255, count: blankSide * blankSide * RenderedImage.bytesPerPixel))

    /// Nil if `png` is no PNG.
    private static func embed(_ png: Data, _ drawing: Data) -> Data? {
        embedDrawing(png: png, deflated: deflate(drawing))
    }

    // Compression's `.zlib` is the raw deflate stream; the file format wants
    // RFC 1950 zlib, which adds a 2-byte header and an Adler-32 trailer.
    private static let zlibHeader = Data([0x78, 0x9C])

    private static func deflate(_ data: Data) -> Data {
        let raw = try! (data as NSData).compressed(using: .zlib) as Data
        var adler = adler32(data).bigEndian
        return zlibHeader + raw + Data(bytes: &adler, count: 4)
    }

    private static func inflate(_ data: Data) -> Data? {
        guard data.count > 6 else { return nil }
        let raw = data.dropFirst(2).dropLast(4)
        return (try? (Data(raw) as NSData).decompressed(using: .zlib)) as Data?
    }

    private static func adler32(_ data: Data) -> UInt32 {
        var a: UInt32 = 1
        var b: UInt32 = 0
        for byte in data {
            a = (a + UInt32(byte)) % 65521
            b = (b + a) % 65521
        }
        return b << 16 | a
    }
}
