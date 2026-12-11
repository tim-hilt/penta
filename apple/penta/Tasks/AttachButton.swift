import PhotosUI
import SwiftUI

/// What the Attach button reaches the text view by: the view sets `insert`, the button calls it.
@MainActor final class PictureInserter {
    var insert: ([Data]) -> Void = { _ in }
}

/// Attaches photos from the library: the system picker, which needs no Photos permission. The
/// pictures go into the text in the order picked, which the picker numbers.
struct AttachButton: View {
    let inserter: PictureInserter
    @State private var picked: [PhotosPickerItem] = []

    var body: some View {
        PhotosPicker(selection: $picked, selectionBehavior: .ordered, matching: .images) {
            Label("Attach", systemImage: "paperclip").labelStyle(.iconOnly)
        }
        .buttonStyle(.borderless)
        .onChange(of: picked) { _, items in
            guard !items.isEmpty else { return }
            picked = []
            Task {
                var pictures: [Data] = []
                for item in items {
                    if let data = try? await item.loadTransferable(type: Data.self) { pictures.append(data) }
                }
                inserter.insert(pictures)
            }
        }
    }
}
