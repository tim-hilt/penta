import PhotosUI
import SwiftUI

/// What the Attach button reaches the text view by: the view sets `insert`, the button calls it.
@MainActor final class AttachmentInserter {
    var insert: ([AttachmentItem]) -> Void = { _ in }
}

/// A video the picker hands over: a copy of its file, which the picker deletes after the call.
private struct PickedVideo: Transferable {
    let url: URL

    static var transferRepresentation: some TransferRepresentation {
        FileRepresentation(importedContentType: .movie) { received in
            let copy = FileManager.default.temporaryDirectory
                .appending(path: "\(UUID().uuidString).\(received.file.pathExtension)")
            try FileManager.default.copyItem(at: received.file, to: copy)
            return PickedVideo(url: copy)
        }
    }
}

/// Attaches photos and videos from the library: the system picker, which needs no Photos permission.
/// They go into the text in the order picked, which the picker numbers. A video is loaded as a file,
/// never as bytes.
struct AttachButton: View {
    let inserter: AttachmentInserter
    @State private var picked: [PhotosPickerItem] = []

    var body: some View {
        PhotosPicker(selection: $picked, selectionBehavior: .ordered, matching: .any(of: [.images, .videos])) {
            Label("Attach", systemImage: "paperclip").labelStyle(.iconOnly)
        }
        .buttonStyle(.borderless)
        .onChange(of: picked) { _, items in
            guard !items.isEmpty else { return }
            picked = []
            Task {
                var attachmentItems: [AttachmentItem] = []
                for item in items {
                    if let item = await Self.load(item) { attachmentItems.append(item) }
                }
                inserter.insert(attachmentItems)
            }
        }
    }

    private static func load(_ item: PhotosPickerItem) async -> AttachmentItem? {
        if item.supportedContentTypes.contains(where: { $0.conforms(to: .movie) }) {
            let video = try? await item.loadTransferable(type: PickedVideo.self)
            return video.map { .file($0.url, isTemporary: true) }
        }
        return (try? await item.loadTransferable(type: Data.self)).map(AttachmentItem.picture)
    }
}
