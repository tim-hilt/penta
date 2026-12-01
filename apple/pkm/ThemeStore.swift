import Foundation
import Observation

/// The user's Custom Themes, one file each in `<directory>/<id>.json`, in the format of
/// `crates/base/src/themes.rs`, whose `updated` decides which edit wins when Sync meets two.
/// Together with the provided Themes they are everything a Theme can be chosen from. Names are
/// trimmed and unique; provided Themes can be neither saved over nor removed. While a Theme is
/// being edited, `preview` is the Theme in effect, so the whole app shows the edit at once.
@MainActor @Observable final class ThemeStore {
    private let directory: URL
    /// The Custom Themes, by name.
    private(set) var custom: [Theme] = []
    /// The Theme being edited, unsaved; applied in place of the chosen one.
    var preview: Theme?
    /// The Theme or Appearance the Command Menu shows without keeping it; none when it is closed.
    var previewedLook: Look?

    /// The Custom Themes in `directory`, which need not exist yet.
    init(directory: URL) {
        self.directory = directory
        reload()
    }

    /// Where the Themes are kept: beside the Tasks folder, where Sync looks for them. Temporary for
    /// UI tests and screenshots (`-UITesting…`).
    static func forLaunch() -> ThemeStore {
        let isolated = ProcessInfo.processInfo.arguments.contains { $0.hasPrefix("-UITesting") }
        let folder =
            isolated
            ? FileManager.default.temporaryDirectory.appending(path: "pkm.themes.\(UUID().uuidString)")
            : TasksModel.documentsFolder.deletingLastPathComponent().appending(path: "Themes")
        return ThemeStore(directory: folder)
    }

    /// The provided Themes, then the Custom ones.
    var all: [Theme] { Theme.provided + custom }

    func find(_ id: String?) -> Theme? { all.first { $0.id == id } }

    /// The Theme in effect for the chosen `id`: the one being edited, else the one the Command Menu
    /// previews, else the chosen one, else Excalidraw (silently, when it was deleted here or elsewhere).
    func applied(_ id: String?) -> Theme {
        preview ?? previewedTheme ?? find(id) ?? .excalidraw
    }

    private var previewedTheme: Theme? {
        if case .theme(let id)? = previewedLook { find(id) } else { nil }
    }

    /// The Appearance in effect for the chosen one: the one the Command Menu previews, else it.
    func applied(_ appearance: Appearance) -> Appearance {
        if case .appearance(let previewed)? = previewedLook { previewed } else { appearance }
    }

    /// An unsaved copy of `theme` named "<Name> copy", for the editor to change and `save`.
    func draft(copying theme: Theme) -> Theme {
        Theme(
            id: "custom-\(UUID().uuidString.lowercased())", name: "\(theme.name) copy", light: theme.light,
            dark: theme.dark)
    }

    /// Saves `theme`, replacing the Custom Theme with its id. A blank name becomes "Theme"; a name
    /// taken by another Theme, ignoring case, gets a number from 2. Returns what was stored.
    @discardableResult
    func save(_ theme: Theme) -> Theme {
        let wanted = theme.name.trimmingCharacters(in: .whitespacesAndNewlines)
        let base = wanted.isEmpty ? "Theme" : wanted
        let taken = Set(all.filter { $0.id != theme.id }.map { $0.name.lowercased() })
        var name = base
        var n = 2
        while taken.contains(name.lowercased()) {
            name = "\(base) \(n)"
            n += 1
        }
        var saved = theme
        saved.name = name
        custom = (custom.filter { $0.id != theme.id } + [saved]).sorted(by: Self.byName)
        write(saved)
        return saved
    }

    /// Removes the Custom Theme `id`; provided Themes stay.
    func remove(_ id: String) {
        guard custom.contains(where: { $0.id == id }) else { return }
        custom.removeAll { $0.id == id }
        try? FileManager.default.removeItem(at: url(of: id))
    }

    /// Reads the files again, after Sync changed them.
    func reload() {
        let names = (try? FileManager.default.contentsOfDirectory(atPath: directory.path(percentEncoded: false))) ?? []
        custom = names.compactMap { name in
            guard name.hasSuffix(".json"), let data = try? Data(contentsOf: directory.appending(path: name)) else {
                return nil
            }
            return Self.parse(data, fileName: name)
        }.sorted(by: Self.byName)
    }

    private static func byName(_ a: Theme, _ b: Theme) -> Bool {
        a.name.localizedCompare(b.name) == .orderedAscending
    }

    private func url(of id: String) -> URL { directory.appending(path: "\(id).json") }

    private func write(_ theme: Theme) {
        let file = File(theme, updated: UInt64(Date.now.timeIntervalSince1970 * 1000))
        try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        if let data = try? JSONEncoder().encode(file) { try? data.write(to: url(of: theme.id), options: .atomic) }
    }

    /// The Custom Theme in `data`; none if it isn't one, is a provided one, or has an id that isn't
    /// its file's name.
    private static func parse(_ data: Data, fileName: String) -> Theme? {
        guard let file = try? JSONDecoder().decode(File.self, from: data), fileName == "\(file.id).json",
            !Theme.provided.contains(where: { $0.id == file.id }),
            let light = file.light.variant, let dark = file.dark.variant
        else { return nil }
        return Theme(id: file.id, name: file.name, light: light, dark: dark)
    }

    /// The file's JSON; colours as `#rrggbb`.
    private struct File: Codable {
        struct Colours: Codable {
            var background: String
            var text: String

            init(_ variant: Variant) {
                (background, text) = (Self.hex(variant.background), Self.hex(variant.text))
            }

            var variant: Variant? {
                guard let background = Self.rgb(background), let text = Self.rgb(text) else { return nil }
                return Variant(background: background, text: text)
            }

            private static func hex(_ rgb: UInt32) -> String { "#" + String(format: "%06x", rgb) }

            private static func rgb(_ hex: String) -> UInt32? {
                guard hex.count == 7, hex.first == "#", hex.dropFirst().allSatisfy(\.isHexDigit) else { return nil }
                return UInt32(hex.dropFirst(), radix: 16)
            }
        }

        var id: String
        var name: String
        var updated: UInt64
        var light: Colours
        var dark: Colours

        init(_ theme: Theme, updated: UInt64) {
            (id, name, self.updated) = (theme.id, theme.name, updated)
            (light, dark) = (Colours(theme.light), Colours(theme.dark))
        }
    }
}
