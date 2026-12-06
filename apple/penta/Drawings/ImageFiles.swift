import Compression
import Foundation

/// Image Files (ADR-0041; not the core's `ImageFile`, a pasted picture): a PNG
/// of a Drawing with the Drawing embedded. The core owns the container; this
/// deflates and inflates with the system's zlib. Callers draw the picture
/// (`PNGExport`).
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

    /// The Image File of `drawing`: `picture` with the Drawing embedded. With no
    /// picture (nothing to draw) a small blank white one, so that the file stays a
    /// valid PNG.
    static func make(picture: RenderedImage?, drawing: Data) -> Data {
        // `pngData` always makes a PNG, so embedding cannot fail.
        embedDrawing(png: (picture ?? blank).pngData(), deflated: deflate(drawing))!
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
        // zlib's NMAX: the most bytes before `b` could overflow, so the modulo runs once per chunk.
        let chunk = 5552
        for start in stride(from: data.startIndex, to: data.endIndex, by: chunk) {
            for byte in data[start..<min(start + chunk, data.endIndex)] {
                a += UInt32(byte)
                b += a
            }
            a %= 65521
            b %= 65521
        }
        return b << 16 | a
    }
}
