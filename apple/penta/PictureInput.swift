import Foundation
import UniformTypeIdentifiers

#if os(macOS)
    import AppKit
#else
    import UIKit
#endif

/// Pictures that reach a view from outside, pasted or dropped: the bytes of image files in any
/// format ImageIO reads. What is done with them is up to the view (the Canvas's `insertImages`,
/// the Description's Images).
enum PictureInput {
    #if os(macOS)
        /// The pictures on a pasteboard: the files copied or dragged from the Finder if they are
        /// images, else the picture itself (what a screenshot is).
        static func pictures(in pasteboard: NSPasteboard) -> [Data] {
            let urls = pasteboard.readObjects(forClasses: [NSURL.self], options: files(of: [.image])) as? [URL] ?? []
            let images = urls.compactMap { try? Data(contentsOf: $0) }
            return images.isEmpty ? picture(in: pasteboard).map { [$0] } ?? [] : images
        }

        /// The picture itself on a pasteboard, as its first type holds it.
        private static func picture(in pasteboard: NSPasteboard) -> Data? {
            pictureTypes.lazy.compactMap { pasteboard.data(forType: $0) }.first
        }

        /// What to attach on a pasteboard: the image and video files copied or dragged from the Finder
        /// (a video stays a file), else the picture itself.
        static func attachmentItems(in pasteboard: NSPasteboard) -> [AttachmentItem] {
            let urls = pasteboard.readObjects(forClasses: [NSURL.self], options: files(of: [.image, .movie])) as? [URL]
            let items = (urls ?? []).compactMap(AttachmentItem.init(file:))
            return items.isEmpty ? picture(in: pasteboard).map { [.picture($0)] } ?? [] : items
        }

        /// Whether `attachmentItems(in:)` finds anything, without reading it.
        static func hasAttachmentItems(in pasteboard: NSPasteboard) -> Bool {
            pasteboard.canReadObject(forClasses: [NSURL.self], options: files(of: [.image, .movie]))
                || pasteboard.availableType(from: pictureTypes) != nil
        }

        /// Whether `pictures(in:)` finds anything, without reading it: asked on every drag movement
        /// and menu validation.
        static func hasPictures(in pasteboard: NSPasteboard) -> Bool {
            pasteboard.canReadObject(forClasses: [NSURL.self], options: files(of: [.image]))
                || pasteboard.availableType(from: pictureTypes) != nil
        }

        /// The types a view registers for to take drops of pictures.
        static let droppedTypes: [NSPasteboard.PasteboardType] = [.fileURL, .png, .tiff]

        /// Files of a pasteboard that conform to one of `types`.
        private static func files(of types: [UTType]) -> [NSPasteboard.ReadingOptionKey: Any] {
            [.urlReadingFileURLsOnly: true, .urlReadingContentsConformToTypes: types.map(\.identifier)]
        }

        /// The picture itself on a pasteboard, best first.
        private static let pictureTypes: [NSPasteboard.PasteboardType] = [.png, .tiff]
    #else
        /// What to attach in `providers` (those of a paste or a drop), in order: a video as a copy of its
        /// file, a picture as its bytes.
        @MainActor static func attachmentItems(of providers: [NSItemProvider]) async -> [AttachmentItem] {
            var items: [AttachmentItem] = []
            for provider in providers {
                if provider.hasItemConformingToTypeIdentifier(UTType.movie.identifier) {
                    if let copy = await copyOfFile(of: provider) { items.append(.file(copy, isTemporary: true)) }
                } else if provider.hasItemConformingToTypeIdentifier(UTType.image.identifier) {
                    if let data = await data(of: provider) { items.append(.picture(data)) }
                }
            }
            return items
        }

        /// The pictures `providers` hold.
        @MainActor static func pictures(of providers: [NSItemProvider]) async -> [Data] {
            var pictures: [Data] = []
            for provider in providers where provider.hasItemConformingToTypeIdentifier(UTType.image.identifier) {
                if let data = await data(of: provider) { pictures.append(data) }
            }
            return pictures
        }

        @MainActor private static func data(of provider: NSItemProvider) async -> Data? {
            await withCheckedContinuation { continuation in
                provider.loadDataRepresentation(forTypeIdentifier: UTType.image.identifier) { data, _ in
                    continuation.resume(returning: data)
                }
            }
        }

        /// A copy of the video file `provider` holds, which is only there while it loads.
        @MainActor private static func copyOfFile(of provider: NSItemProvider) async -> URL? {
            await withCheckedContinuation { continuation in
                provider.loadFileRepresentation(forTypeIdentifier: UTType.movie.identifier) { url, _ in
                    guard let url else { return continuation.resume(returning: nil) }
                    let copy = FileManager.default.temporaryDirectory
                        .appending(path: "\(UUID().uuidString).\(url.pathExtension)")
                    continuation.resume(
                        returning: (try? FileManager.default.copyItem(at: url, to: copy)) == nil ? nil : copy)
                }
            }
        }

        /// Whether the pasteboard holds an image or a video.
        static func hasAttachmentItems(in pasteboard: UIPasteboard) -> Bool {
            pasteboard.hasImages || pasteboard.types.contains { UTType($0)?.conforms(to: .movie) == true }
        }
    #endif
}

extension AttachmentItem {
    /// What the file at `url` is attached as: an image as its bytes, a video as the file; nil for
    /// anything else.
    init?(file url: URL) {
        guard let type = try? url.resourceValues(forKeys: [.contentTypeKey]).contentType else { return nil }
        if type.conforms(to: .movie) {
            self = .file(url)
        } else if type.conforms(to: .image), let data = try? Data(contentsOf: url) {
            self = .picture(data)
        } else {
            return nil
        }
    }
}
