import AVFoundation
import CoreText
import SwiftUI

/// How long a Video runs, as shown on its first frame.
enum VideoLength {
    /// `m:ss`, or `h:mm:ss` from an hour on; seconds round to the nearest.
    static func text(seconds: Double) -> String {
        let total = Int(seconds.rounded())
        let (hours, minutes, rest) = (total / 3600, total / 60 % 60, total % 60)
        let padded = rest < 10 ? "0\(rest)" : "\(rest)"
        if hours == 0 { return "\(minutes):\(padded)" }
        return "\(hours):\(minutes < 10 ? "0" : "")\(minutes):\(padded)"
    }
}

/// What a Video shows in the text: its first frame with a play button and its length. The size is
/// the same for every Video, so that a frame arriving later never changes the layout.
enum VideoFace {
    /// In pixels; shown at half that, at 2x.
    static let size = CGSize(width: 1280, height: 720)
    static let scale: CGFloat = 2

    /// The face of a Video whose first `frame` and `length` are known, or not yet.
    static func render(frame: CGImage?, length: String?) -> CGImage? {
        let (width, height) = (Int(size.width), Int(size.height))
        guard
            let context = CGContext(
                data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return nil }
        context.setFillColor(CGColor(gray: 0.1, alpha: 1))
        context.fill(CGRect(origin: .zero, size: size))
        if let frame { context.draw(frame, in: fit(CGSize(width: frame.width, height: frame.height))) }
        drawPlayButton(in: context)
        if let length { drawLength(length, in: context) }
        return context.makeImage()
    }

    /// The largest rect of the face's aspect that `content` fits in, centred.
    private static func fit(_ content: CGSize) -> CGRect {
        let factor = min(size.width / content.width, size.height / content.height)
        let fitted = CGSize(width: content.width * factor, height: content.height * factor)
        return CGRect(
            x: (size.width - fitted.width) / 2, y: (size.height - fitted.height) / 2, width: fitted.width,
            height: fitted.height)
    }

    private static func drawPlayButton(in context: CGContext) {
        let diameter = size.height * 0.28
        let centre = CGPoint(x: size.width / 2, y: size.height / 2)
        context.setFillColor(CGColor(gray: 0, alpha: 0.55))
        context.fillEllipse(
            in: CGRect(x: centre.x - diameter / 2, y: centre.y - diameter / 2, width: diameter, height: diameter))
        let half = diameter * 0.22
        context.setFillColor(CGColor(gray: 1, alpha: 1))
        context.move(to: CGPoint(x: centre.x - half * 0.7, y: centre.y + half * 1.2))
        context.addLine(to: CGPoint(x: centre.x - half * 0.7, y: centre.y - half * 1.2))
        context.addLine(to: CGPoint(x: centre.x + half * 1.3, y: centre.y))
        context.fillPath()
    }

    private static func drawLength(_ length: String, in context: CGContext) {
        let font = CTFontCreateUIFontForLanguage(.emphasizedSystem, size.height * 0.06, nil)!
        let attributes: [CFString: Any] = [
            kCTFontAttributeName: font, kCTForegroundColorFromContextAttributeName: true,
        ]
        let line = CTLineCreateWithAttributedString(
            NSAttributedString(string: length, attributes: attributes as [NSAttributedString.Key: Any]))
        let text = CTLineGetBoundsWithOptions(line, [])
        let margin = size.height * 0.04
        let padding = size.height * 0.02
        let pill = CGRect(
            x: size.width - margin - text.width - 2 * padding, y: margin, width: text.width + 2 * padding,
            height: text.height + 2 * padding)
        context.setFillColor(CGColor(gray: 0, alpha: 0.6))
        context.addPath(
            CGPath(roundedRect: pill, cornerWidth: pill.height / 2, cornerHeight: pill.height / 2, transform: nil))
        context.fillPath()
        context.setFillColor(CGColor(gray: 1, alpha: 1))
        context.textPosition = CGPoint(x: pill.minX + padding - text.minX, y: pill.minY + padding - text.minY)
        CTLineDraw(line, context)
    }
}

/// The first frame and length of a Video, read from its file without loading it into memory.
enum VideoFirstFrame {
    /// A face as `VideoFace` draws it; its `CGImage` is immutable.
    struct Face: @unchecked Sendable { let image: CGImage? }

    /// The face of the Video at `url`, made off the main thread; without frame or length where the
    /// file has none to give.
    static func face(of url: URL) async -> Face {
        let asset = AVURLAsset(url: url)
        let generator = AVAssetImageGenerator(asset: asset)
        generator.appliesPreferredTrackTransform = true
        generator.maximumSize = VideoFace.size
        let frame = try? await generator.image(at: .zero).image
        let seconds = (try? await asset.load(.duration))?.seconds
        let length = seconds.flatMap { $0.isFinite ? VideoLength.text(seconds: $0) : nil }
        return Face(image: VideoFace.render(frame: frame, length: length))
    }
}

/// A Video shown in the text, which a tap plays.
final class VideoAttachment: FittedAttachment {
    let url: URL

    init(reference: String, url: URL, face: CGImage?) {
        self.url = url
        super.init(reference: reference)
        image = Self.image(face)
    }

    required init?(coder: NSCoder) { nil }

    fileprivate static func image(_ face: CGImage?) -> PlatformImage? {
        #if canImport(UIKit)
            face.map { UIImage(cgImage: $0, scale: VideoFace.scale, orientation: .up) }
        #else
            face.map {
                NSImage(
                    cgImage: $0,
                    size: NSSize(
                        width: VideoFace.size.width / VideoFace.scale, height: VideoFace.size.height / VideoFace.scale))
            }
        #endif
    }
}

/// The attachments that draw a Description's Videos, each made once. A Video shows as a face
/// without its frame until the frame is read, and `onChange` tells when it is there. Used on
/// the main thread only.
final class VideoAttachments: @unchecked Sendable {
    private let source: AttachmentSource
    private var attachments: [String: VideoAttachment] = [:]
    var onChange: (@MainActor () -> Void)?

    init(_ source: AttachmentSource) { self.source = source }

    /// What draws the Video `reference` names; nil if its file isn't here, as before it has Synced.
    func attachment(for reference: String) -> NSTextAttachment? {
        if let known = attachments[reference] { return known }
        guard let url = source.file(reference), FileManager.default.fileExists(atPath: url.path) else { return nil }
        let attachment = VideoAttachment(
            reference: reference, url: url, face: VideoFace.render(frame: nil, length: nil))
        attachments[reference] = attachment
        Task { @MainActor in
            let face = await VideoFirstFrame.face(of: url)
            attachments[reference] = VideoAttachment(reference: reference, url: url, face: face.image)
            onChange?()
        }
        return attachment
    }
}
