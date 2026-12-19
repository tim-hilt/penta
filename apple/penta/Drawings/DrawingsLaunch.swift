import Foundation

extension DrawingStore {
    /// The Drawings folder in the app's Documents, which Files and Finder
    /// show, with the caches in Caches. UI tests ask for empty temporary
    /// folders instead.
    static let documentsFolder = URL.documentsDirectory.appending(path: "Drawings", directoryHint: .isDirectory)

    static var appDrawings: DrawingStore {
        appDrawings(temporary: ProcessInfo.processInfo.arguments.contains("-UITestingTemporaryStore"))
    }

    static func appDrawings(temporary: Bool) -> DrawingStore {
        if temporary {
            let root = FileManager.default.temporaryDirectory
                .appending(path: "pentaUITests-\(UUID().uuidString)", directoryHint: .isDirectory)
            let directory = root.appending(path: "Documents", directoryHint: .isDirectory)
            try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            return DrawingStore(directory: directory, cacheDirectory: root.appending(path: "Caches"))
        }
        try? FileManager.default.createDirectory(at: documentsFolder, withIntermediateDirectories: true)
        return DrawingStore(
            directory: documentsFolder,
            cacheDirectory: .cachesDirectory.appending(path: "Drawings", directoryHint: .isDirectory),
            diskFiles: DiskFileTies(
                directory: .applicationSupportDirectory.appending(path: "DiskFiles", directoryHint: .isDirectory)))
    }
}

extension DrawingsModel {
    /// The Drawings for this launch. `-UITestingOpenSampleDrawing` (used by `make screenshot`) starts in
    /// an empty temporary store holding the sample Drawing, so agents can see the Canvas without tapping.
    @MainActor
    static func forLaunch() -> DrawingsModel {
        let arguments = ProcessInfo.processInfo.arguments
        if AppNavigation.opensSettingsAtLaunch { return DrawingsModel(store: .appDrawings(temporary: true)) }
        guard arguments.contains("-UITestingOpenSampleDrawing") else { return DrawingsModel(store: .appDrawings) }
        let store = DrawingStore.appDrawings(temporary: true)
        _ = try? store.add(Data(contentsOf: SampleDrawing.url), named: "sample")
        return DrawingsModel(store: store)
    }
}

extension DrawingsWindow {
    /// The Window's Drawings for this launch: with `-UITestingOpenSampleDrawing` the sample is open.
    @MainActor
    static func forLaunch(over model: DrawingsModel) -> DrawingsWindow {
        let window = DrawingsWindow(over: model)
        if ProcessInfo.processInfo.arguments.contains("-UITestingOpenSampleDrawing"),
            let sample = model.drawings.first(where: { $0.name == "sample" })
        {
            window.openDrawing(itemID: sample.id)
        }
        return window
    }
}
