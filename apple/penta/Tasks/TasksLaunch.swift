import Foundation
import ImageIO
import UniformTypeIdentifiers

extension TasksModel {
    /// The Tasks folder in the app's Documents, which Files and Finder show.
    nonisolated static let documentsFolder = URL.documentsDirectory.appending(
        path: "Tasks", directoryHint: .isDirectory)

    /// What a `-UITesting…` Tasks launch argument sets up, on top of the sample Tasks and the Filters
    /// All Tasks (shown), Active and Backlog that every one adds. Setups of all given arguments
    /// combine; a new scenario is one row in `launchSetups`.
    fileprivate struct LaunchSetup {
        /// Filters enough to fill the Filters list on an iPhone.
        var moreFilters = false
        /// The Filters list is shown, where a Device starts; otherwise a Filter is.
        var showsFilters = false
        /// "Projects", Grouped by `@home` and `@backlog` (which its Query leaves empty), is the Filter shown.
        var groupedFilter = false
        /// The sheet of "Buy milk" is open.
        var opensSheet = false
        /// A Video is in the Description of "Buy milk".
        var withVideo = false
    }

    fileprivate static let launchSetups: [String: LaunchSetup] = [
        "-UITestingOpenTasks": LaunchSetup(),
        "-UITestingOpenTaskSheet": LaunchSetup(opensSheet: true),
        "-UITestingOpenVideoTaskSheet": LaunchSetup(opensSheet: true, withVideo: true),
        "-UITestingOpenFilters": LaunchSetup(moreFilters: true, showsFilters: true),
        "-UITestingOpenFilter": LaunchSetup(moreFilters: true),
        "-UITestingOpenGroupedFilter": LaunchSetup(groupedFilter: true),
    ]

    /// The Tasks for this launch: the Tasks folder. For UI tests and screenshots
    /// (`-UITesting…`) it is empty and temporary, plus what the arguments in
    /// `launchSetups` ask for.
    @MainActor
    static func forLaunch() -> TasksModel {
        let arguments = ProcessInfo.processInfo.arguments
        guard arguments.contains(where: { $0.hasPrefix("-UITesting") }) else {
            return TasksModel(
                store: openOrTemporary(documentsFolder), folder: documentsFolder, notifier: DueNotifier())
        }
        let folder = launchFolder() ?? temporaryFolder()
        let store = openOrTemporary(folder)
        let setups = arguments.compactMap { launchSetups[$0] }
        if !setups.isEmpty {
            addSamples(
                to: store, moreFilters: setups.contains { $0.moreFilters },
                withVideo: setups.contains { $0.withVideo })
        }
        if setups.contains(where: { $0.groupedFilter }) {
            _ = try? store.createFilter(
                title: "Projects", query: "!@backlog", groupBy: "@home @backlog", now: .current)
        }
        return TasksModel(store: store, folder: folder)
    }

    private static func addSamples(to store: TaskStore, moreFilters: Bool, withVideo: Bool) {
        for (title, query) in [("All Tasks", "*"), ("Active", "!@backlog"), ("Backlog", "@backlog")] {
            _ = try? store.createFilter(title: title, query: query, groupBy: "", now: .current)
        }
        let samples = [
            (
                "Buy milk",
                """
                Two litres of oat milk, and a loaf of bread if the bakery is still open.

                ## Shops
                - The **corner** [bakery](https://example.com), for *bread*
                - `Aldi` for the milk
                1. Bakery
                1. Aldi
                > Closes at six
                ```
                list = ["milk", "bread"]
                ```
                """, UInt8(1), ["home", "shopping"]
            ),
            ("Book the dentist", "", 2, ["health"]),
            ("Reply to Anna's email", "About the trip", 3, []),
        ]
        // Overdue, today and later, so that the rows show every colour; one has no Tags.
        let dues = ["Buy milk": -1, "Book the dentist": 0, "Reply to Anna's email": 3]
        for (title, var description, priority, tags) in samples {
            if title == "Buy milk", let reference = (try? store.addAttachment(bytes: sampleImage())) {
                description += "\n![](\(reference))\nThe shopping list"
            }
            if withVideo, title == "Buy milk", let video = SampleVideo.mp4(),
                let reference = try? store.addAttachment(bytes: video)
            {
                description += "\n![](\(reference))"
            }
            if let task = try? store.create(title: title, priority: 4, tags: []) {
                _ = try? store.edit(
                    id: task.id, title: title, description: description, priority: priority, tags: tags,
                    due: dues[title].map(sampleDue(inDays:)))
                if title == "Buy milk" {
                    _ = try? store.createSubtask(parent: task.id, title: "Find the oat milk", priority: 4, tags: [])
                }
            }
        }
        _ = try? store.create(title: "Learn Rust", priority: 4, tags: ["backlog"])
        _ = try? store.create(title: "Try *italic*, **bold** and `code`", priority: 4, tags: ["backlog"])
        _ = try? store.create(title: "Read the [docs](https://example.com) first", priority: 4, tags: ["health"])
        if moreFilters {
            for (title, query) in [
                ("Home and health", "@home | @health"), ("Shopping", "@shopping"), ("Work", "@work"),
                ("Errands", "@errands"), ("Someday", "@someday"),
            ] {
                _ = try? store.createFilter(title: title, query: query, groupBy: "", now: .current)
            }
        }
    }

    /// The Due date `days` from today.
    private static func sampleDue(inDays days: Int) -> Due {
        Due(moment: Calendar.current.date(byAdding: .day, value: days, to: .now) ?? .now, withTime: false)
    }

    /// A PNG of a gradient, for a sample Description's Image.
    private static func sampleImage() -> Data {
        let (width, height) = (600, 200)
        let context = CGContext(
            data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        let colors = [
            CGColor(red: 0.2, green: 0.5, blue: 1, alpha: 1), CGColor(red: 1, green: 0.5, blue: 0.2, alpha: 1),
        ]
        context.drawLinearGradient(
            CGGradient(colorsSpace: nil, colors: colors as CFArray, locations: nil)!, start: .zero,
            end: CGPoint(x: width, y: height), options: [])
        let png = NSMutableData()
        let destination = CGImageDestinationCreateWithData(png, UTType.png.identifier as CFString, 1, nil)!
        CGImageDestinationAddImage(destination, context.makeImage()!, nil)
        CGImageDestinationFinalize(destination)
        return png as Data
    }

    /// The folder `-UITestingTasksFolder <path>` names, which a UI test writes Task files into.
    private static func launchFolder() -> URL? {
        let arguments = ProcessInfo.processInfo.arguments
        return arguments.firstIndex(of: "-UITestingTasksFolder").map {
            URL(filePath: arguments[$0 + 1], directoryHint: .isDirectory)
        }
    }

    private static func temporaryFolder() -> URL {
        FileManager.default.temporaryDirectory.appending(
            path: "pentaUITests-\(UUID().uuidString)/Tasks", directoryHint: .isDirectory)
    }

    /// The store in `folder`, created if needed. Where that fails, a temporary one:
    /// the app still runs, its Tasks just don't stay.
    private static func openOrTemporary(_ folder: URL) -> TaskStore {
        (try? TaskStore.open(root: folder.path))
            ?? (try! TaskStore.open(root: temporaryFolder().path))
    }
}

extension TasksWindow {
    /// The Window's Tasks for this launch: it remembers the last list. For UI tests and screenshots
    /// (`-UITesting…`) it shows what the arguments in `launchSetups` ask for, and remembers nothing.
    static func forLaunch(over model: TasksModel) -> TasksWindow {
        let arguments = ProcessInfo.processInfo.arguments
        guard arguments.contains(where: { $0.hasPrefix("-UITesting") }) else {
            return TasksWindow(over: model, remembering: .standard)
        }
        let setups = arguments.compactMap { TasksModel.launchSetups[$0] }
        let window = TasksWindow(over: model)
        if !setups.contains(where: { $0.showsFilters }), let first = model.filters.first {
            window.list = .filter(first.id)
        }
        if setups.contains(where: { $0.groupedFilter }),
            let grouped = model.filters.first(where: { $0.title == "Projects" })
        {
            window.list = .filter(grouped.id)
        }
        if setups.contains(where: { $0.opensSheet }), let task = window.tasks.first { window.startEditing(task) }
        return window
    }
}
