import ImageIO
import SwiftUI
import UniformTypeIdentifiers

#if canImport(UIKit)
    import UIKit
#else
    import AppKit
#endif

/// Something to attach: a picture as the bytes of any file ImageIO reads, or a file (a Video), which is
/// copied and never read into memory. `isTemporary` is a file made for the attaching, Deleted once taken.
enum AttachmentItem {
    case picture(Data)
    case file(URL, isTemporary: Bool = false)
}

/// The Attachments of a Description (ADR-0029), as the editor needs them: it never knows where they are
/// kept. Something goes in as an `AttachmentItem` and its reference comes out, nil if it is refused.
/// `file` is where an Attachment is, for those too big to read into memory (a Video); nil if it
/// isn't on this Device.
struct AttachmentSource {
    var add: (Data) -> String?
    var read: (String) -> Data?
    var file: (String) -> URL? = { _ in nil }
    /// Like `add`, for a file; refuses all by default.
    var addFile: (URL) -> String? = { _ in nil }

    /// Keeps `item`; its reference, or nil if it is refused (a format that is no Image, MP4 or MOV).
    func add(_ item: AttachmentItem) -> String? {
        switch item {
        case .picture(let data):
            return add(data)
        case .file(let url, let isTemporary):
            defer { if isTemporary { try? FileManager.default.removeItem(at: url) } }
            return addFile(url)
        }
    }
}

extension String {
    /// Where the Attachment this reference names is in `folder`, beside the Tasks or Notes that show
    /// it; nil without a folder, or for text that is no plain file name, so that it can't reach other files.
    func attachmentURL(in folder: URL?) -> URL? {
        guard let folder, !isEmpty, self == (self as NSString).lastPathComponent, !hasPrefix(".") else { return nil }
        return folder.appending(path: self, directoryHint: .notDirectory)
    }
}

/// The bytes an Image is stored as.
enum StoredImage {
    /// The formats kept byte for byte: those every browser reads.
    private static let kept: Set<UTType> = [.png, .jpeg, .gif, .webP]

    /// Quality of a JPEG made from a HEIC.
    private static let jpegQuality = 0.9

    /// `picture` as it is stored: as it is if it's a PNG, JPEG, GIF or WebP, a HEIC as high-quality
    /// JPEG, else (TIFF...) as PNG. Nil if it is no image ImageIO reads.
    static func bytes(of picture: Data) -> Data? {
        guard let source = CGImageSourceCreateWithData(picture as CFData, nil) else { return nil }
        let type = CGImageSourceGetType(source).flatMap { UTType($0 as String) }
        if let type, kept.contains(type) { return picture }
        guard let image = CGImageSourceCreateImageAtIndex(source, 0, nil) else { return nil }
        if type == .heic || type == .heif {
            return encode(image, as: .jpeg, quality: jpegQuality)
        }
        return encode(image, as: .png)
    }

    private static func encode(_ image: CGImage, as type: UTType, quality: Double? = nil) -> Data? {
        let data = NSMutableData()
        guard let destination = CGImageDestinationCreateWithData(data, type.identifier as CFString, 1, nil)
        else { return nil }
        let options = quality.map { [kCGImageDestinationLossyCompressionQuality: $0] as CFDictionary }
        CGImageDestinationAddImage(destination, image, options)
        return CGImageDestinationFinalize(destination) ? data as Data : nil
    }

    /// Puts the stored `bytes` of an Image on `pasteboard` as the type they are; on the Mac also as
    /// TIFF unless PNG, the picture types every app there reads.
    static func copy(_ bytes: Data, to pasteboard: Pasteboard) {
        let type =
            CGImageSourceCreateWithData(bytes as CFData, nil).flatMap(CGImageSourceGetType)
            .flatMap { UTType($0 as String) } ?? .png
        #if canImport(UIKit)
            pasteboard.setData(bytes, forPasteboardType: type.identifier)
        #else
            pasteboard.clearContents()
            pasteboard.setData(bytes, forType: NSPasteboard.PasteboardType(type.identifier))
            if type != .png, type != .tiff, let tiff = NSImage(data: bytes)?.tiffRepresentation {
                pasteboard.setData(tiff, forType: .tiff)
            }
        #endif
    }
}

/// An Image or Video shown in the text, at most as wide as the line.
class FittedAttachment: NSTextAttachment {
    let reference: String

    init(reference: String) {
        self.reference = reference
        super.init(data: nil, ofType: nil)
    }

    required init?(coder: NSCoder) { nil }

    override func attachmentBounds(
        for attributes: [NSAttributedString.Key: Any], location: any NSTextLocation,
        textContainer: NSTextContainer?, proposedLineFragment: CGRect, position: CGPoint
    ) -> CGRect {
        guard let size = image?.size, size.width > 0 else { return .zero }
        let width = min(size.width, proposedLineFragment.width)
        return CGRect(x: 0, y: 0, width: width, height: size.height * width / size.width)
    }
}

/// The attachments that draw a Description's Images, each decoded once.
final class ImageAttachments {
    /// Longest side decoded, so that a huge picture doesn't fill the memory.
    private static let maxPixelSize = 2048
    private let source: AttachmentSource
    private var attachments: [String: NSTextAttachment] = [:]
    private let videos: VideoAttachments

    init(_ source: AttachmentSource) {
        self.source = source
        videos = VideoAttachments(source)
    }

    /// Told when the frame of a Video is read, for the text to be drawn again.
    var onVideoChange: (@MainActor () -> Void)? {
        get { videos.onChange }
        set { videos.onChange = newValue }
    }

    /// What draws the Video `reference` names; nil if its file isn't here.
    func video(for reference: String) -> NSTextAttachment? { videos.attachment(for: reference) }

    /// What draws the Image `reference` names; nil if it can't be read, as before it has Synced.
    func attachment(for reference: String) -> NSTextAttachment? {
        if let known = attachments[reference] { return known }
        guard let data = source.read(reference), let image = Self.decode(data) else { return nil }
        let attachment = FittedAttachment(reference: reference)
        attachment.image = image
        attachments[reference] = attachment
        return attachment
    }

    /// Puts the Image `attachment` draws on the general pasteboard, as it is stored.
    func copy(_ attachment: NSTextAttachment) {
        guard let reference = (attachment as? FittedAttachment)?.reference, let bytes = source.read(reference)
        else { return }
        StoredImage.copy(bytes, to: .general)
    }

    private static func decode(_ data: Data) -> PlatformImage? {
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceShouldCacheImmediately: true,
            kCGImageSourceThumbnailMaxPixelSize: maxPixelSize,
        ]
        guard let source = CGImageSourceCreateWithData(data as CFData, nil),
            let image = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
        else { return nil }
        #if canImport(UIKit)
            return UIImage(cgImage: image)
        #else
            return NSImage(cgImage: image, size: NSSize(width: image.width, height: image.height))
        #endif
    }
}

#if canImport(UIKit)
    typealias PlatformImage = UIImage
    typealias Pasteboard = UIPasteboard
#else
    typealias PlatformImage = NSImage
    typealias Pasteboard = NSPasteboard
#endif
