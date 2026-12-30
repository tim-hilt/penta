import CoreTransferable
import Foundation
import Observation
import UniformTypeIdentifiers

/// What one Window shows of Drawings: the open Drawing, the file picker and what went wrong. Each
/// Window creates its own over the shared `DrawingsModel`, which keeps the Drawings for all of them.
/// Opening a Drawing shows it in the Canvas; going back saves it and lists it again.
@MainActor @Observable
final class DrawingsWindow {
    let model: DrawingsModel

    /// The Drawing shown in the Canvas, or `nil` while the Gallery is shown.
    private(set) var open: OpenDrawing?
    /// What went wrong with the last attempt to change a Drawing, to
    /// tell the user.
    private(set) var failure: String?
    /// A short note on what happened to a file that was opened, until dismissed.
    private(set) var notice: String?

    /// The file picker that a Disk File Command (a button, a menu item or the Command Menu) asks
    /// for; the view of the Drawings that shows it resets it. Save As… and Save a Copy… need an
    /// open Drawing.
    var picking: FilePick? {
        didSet { if let picking { pickedFor = picking } }
    }
    /// What the last picker was for: SwiftUI resets `picking` before it reports the file.
    private var pickedFor: FilePick?

    enum FilePick { case open, importCopy, saveAs, saveACopy }

    init(over model: DrawingsModel) { self.model = model }

    /// Makes a new empty Drawing, named `name` unless that is blank or cannot be a name, and opens it.
    func createDrawing(named name: String = "") {
        attempt("Could not create a Drawing.") { show(try model.create(named: name)) }
    }

    /// Makes the `.excalidraw` file or Image File at `url` a Drawing named after it. Open…
    /// (`tied`) opens it, kept in step with the file from then on (ADR-0040);
    /// Import… only lists a copy.
    func addFile(at url: URL, tied: Bool) {
        attempt("Could not open “\(url.lastPathComponent)”.") {
            let name = try model.addFile(at: url, tied: tied)
            if tied { show(try model.open(name: name)) }
        }
    }

    /// A file handed to the app by the system (Open With in Finder, Open in /
    /// share from Files): opens as Open… does, except that a file of the app's
    /// own `Drawings` folder just opens that Drawing, and one of the Cloud
    /// Provider's `cloudFolder` (its Drawings, on this Device) is Imported, with
    /// a notice: tied, it would race Cloud Backing.
    func openFile(at url: URL, cloudFolder: URL? = nil) {
        close()
        model.reload()  // the file may have arrived just now
        notice = nil
        if url.isDirectChild(of: model.directory) {
            let name = url.deletingPathExtension().lastPathComponent
            attempt("Could not open “\(url.lastPathComponent)”.") { show(try model.open(name: name)) }
        } else if let cloud = cloudFolder, url.isInside(cloud) {
            addFile(at: url, tied: false)
            if failure == nil {
                notice = String(
                    localized:
                        "“\(url.lastPathComponent)” was imported: files in the cloud folder are not kept in step."
                )
            }
        } else {
            addFile(at: url, tied: true)
        }
    }

    /// The last file picker picked `url`.
    func picked(_ url: URL) {
        defer { pickedFor = nil }
        switch pickedFor {
        case .open: addFile(at: url, tied: true)
        case .importCopy: addFile(at: url, tied: false)
        case .saveAs: saveAs(to: url)
        case .saveACopy, nil: break
        }
    }

    /// Save As… of the open Drawing to `url` (see `OpenDrawing.saveAs`).
    func saveAs(to url: URL) {
        guard let open else { return }
        attempt("Could not save “\(open.name)” as “\(url.lastPathComponent)”.") {
            try open.saveAs(to: url)
            model.reload()
        }
    }

    /// The Image File of the whole Drawing (see `DrawingsModel.imageFile`). Tells the user and
    /// returns `nil` if it cannot be made.
    func imageFile(named name: String) async -> Data? {
        guard let data = await model.imageFile(named: name) else {
            failure = String(localized: "Could not export “\(name)”.")
            return nil
        }
        return data
    }

    /// Gives a Drawing another name; tells the user if that name is taken or
    /// cannot be used.
    func renameDrawing(named name: String, to newName: String) {
        attempt("Could not rename “\(name)”.") { try model.rename(name, to: newName) }
    }

    func duplicateDrawing(named name: String) {
        attempt("Could not duplicate “\(name)”.") { try model.duplicate(name) }
    }

    /// Deletes a Drawing for good; the caller confirms with the user first.
    func deleteDrawing(named name: String) {
        attempt("Could not delete “\(name)”.") { try model.delete(name) }
    }

    /// Opens the Drawing with the Item ID `id` (an `Entry.id`).
    func openDrawing(itemID id: String) {
        attempt("Could not open the Drawing.") {
            guard let name = model.name(forItemID: id) else { throw CocoaError(.fileNoSuchFile) }
            if open?.name == name { return }
            show(try model.open(name: name))
        }
    }

    /// Opens the Drawing a link names; an unknown Item ID leaves the Gallery shown.
    func openDrawing(linkedItemID id: String) {
        guard model.name(forItemID: id) != nil else { return }
        openDrawing(itemID: id)
    }

    private func show(_ drawing: OpenDrawing) {
        if open !== drawing { close() }
        // Deleted outside the app: back to the Gallery, without saving.
        drawing.onDeleted = { [weak self, weak drawing] in
            guard let self, open === drawing else { return }
            open = nil
            model.reload()
        }
        open = drawing
    }

    /// Saves the open Drawing and returns to the Gallery.
    func close() {
        guard let drawing = open else { return }
        open = nil
        if !model.close(drawing) {
            failure = String(
                localized:
                    "“\(drawing.name)” could not be saved. Its changes are kept until you quit Penta, and saved once there is space."
            )
        }
    }

    func dismissFailure() { failure = nil }
    func dismissNotice() { notice = nil }

    private func attempt(_ message: LocalizedStringResource, _ work: () throws -> Void) {
        do {
            failure = nil
            try work()
        } catch let taken as DrawingStore.NameTaken {
            failure = String(localized: "“\(taken.name)” already exists. Choose another name.")
        } catch let none as DrawingStore.NoDrawing {
            failure = String(localized: "“\(none.file)” has no Drawing in it")
        } catch is DrawingStore.InvalidName {
            failure = String(localized: "That name cannot be used. Choose another name.")
        } catch {
            failure = String(localized: message)
        }
    }
}

/// A Drawing handed on (Save a Copy…, a Gallery card's share) as its Image File, made when it is written.
struct DrawingCopy: Transferable {
    let name: String
    let window: DrawingsWindow

    /// `<Drawing>.excalidraw.png`
    var fileName: String { imageFileName(name: name) }

    static var transferRepresentation: some TransferRepresentation {
        DataRepresentation(exportedContentType: .png) { copy in
            guard let file = await copy.window.imageFile(named: copy.name) else {
                throw CocoaError(.fileNoSuchFile)
            }
            return file
        }
        .suggestedFileName { $0.fileName }
    }
}

extension UTType {
    /// A `.excalidraw` file, as declared in the app's Info.plist.
    static let excalidraw = UTType(importedAs: "com.excalidraw.drawing", conformingTo: .json)
}

extension URL {
    /// Whether the file is in `folder` itself (links resolved).
    fileprivate func isDirectChild(of folder: URL) -> Bool {
        deletingLastPathComponent().resolvingSymlinksInPath().path == folder.resolvingSymlinksInPath().path
    }

    /// Whether the file is in `folder` or below it (links resolved).
    fileprivate func isInside(_ folder: URL) -> Bool {
        resolvingSymlinksInPath().path.hasPrefix(folder.resolvingSymlinksInPath().path + "/")
    }
}
