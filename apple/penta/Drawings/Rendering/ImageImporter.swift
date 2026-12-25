import CryptoKit
import Foundation
import ImageIO
import UniformTypeIdentifiers

/// Prepares a pasted or dropped image for the core (ADR-0003). What it becomes, and which sizes and
/// qualities to try, the core decides (`importImage`); this decodes and encodes with ImageIO.
enum ImageImporter {
    /// The image in `data` ready to be inserted into a Drawing, or nil if the
    /// bytes are not an image ImageIO understands, or none that can be made small enough.
    static func prepare(_ data: Data) -> ImageFile? {
        guard let source = CGImageSourceCreateWithData(data as CFData, nil),
            let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
            let width = properties[kCGImagePropertyPixelWidth] as? UInt32,
            let height = properties[kCGImagePropertyPixelHeight] as? UInt32,
            width > 0, height > 0
        else { return nil }
        // Sideways pictures are shown upright by browsers: their natural size
        // is the turned one.
        let sideways = (properties[kCGImagePropertyOrientation] as? Int ?? 1) >= 5
        let natural = sideways ? (width: height, height: width) : (width: width, height: height)
        let plan = importImage(
            header: data.prefix(Int(pictureHeaderLength())), size: UInt64(data.count), width: natural.width,
            height: natural.height, hasAlpha: properties[kCGImagePropertyHasAlpha] as? Bool ?? false)

        switch plan {
        case .asIs(let mimeType):
            return ImageFile(
                fileId: fileID(for: data), mimeType: mimeType, bytes: data, width: natural.width,
                height: natural.height)
        case .encoded(let mimeType, let attempts, let maxSize):
            guard let type = UTType(mimeType: mimeType) else { return nil }
            var decoded: (side: UInt32, image: CGImage)?
            for attempt in attempts {
                if decoded?.side != attempt.longSide {
                    guard let image = thumbnail(of: source, maxPixelSize: Int(attempt.longSide)) else { return nil }
                    decoded = (attempt.longSide, image)
                }
                if let image = decoded?.image, let encoded = image.encoded(as: type, quality: attempt.quality),
                    encoded.count <= maxSize
                {
                    return ImageFile(
                        fileId: fileID(for: data), mimeType: mimeType, bytes: encoded, width: UInt32(image.width),
                        height: UInt32(image.height))
                }
            }
            return nil
        }
    }

    /// What excalidraw.com calls the file: the SHA-1 of its bytes, as lower-case
    /// hex. Taken of the original, before any downscaling, so that the same
    /// picture is stored once however it was shrunk.
    static func fileID(for data: Data) -> String {
        Insecure.SHA1.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    /// The picture at most `maxPixelSize` px on its long side, upright. ImageIO
    /// downsamples while decoding, so the full-size bitmap is never held.
    private static func thumbnail(of source: CGImageSource, maxPixelSize: Int) -> CGImage? {
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: maxPixelSize,
        ]
        return CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
    }
}
