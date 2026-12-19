import Foundation
import Testing

@testable import penta

/// What a Window shows of Books, over the shared `LibraryModel`.
@MainActor @Suite struct LibraryWindowTests {
    let home = FileManager.default.temporaryDirectory
        .appending(path: UUID().uuidString, directoryHint: .isDirectory)

    func openModel() throws -> LibraryModel {
        LibraryModel(
            core: try Library.open(root: home.appending(path: "Books").path),
            coversFolder: home.appending(path: "covers"), defaults: UserDefaults(suiteName: home.lastPathComponent)!)
    }

    func importBook(into model: LibraryModel) async throws -> Book {
        guard case .imported(let book) = await model.import(try writePDF(named: "\(UUID().uuidString).pdf"))
        else { throw ImportFailed() }
        return book
    }

    @Test func openingABookFillsTheWindowUntilItIsClosed() async throws {
        let model = try openModel()
        let window = LibraryWindow(over: model)
        let book = try await importBook(into: model)
        #expect(window.open == nil)

        window.openBook(id: book.id)
        #expect(window.open == book)

        window.closeBook()
        #expect(window.open == nil)
    }

    @Test func openingAnUnknownBookDoesNothing() throws {
        let window = LibraryWindow(over: try openModel())

        window.openBook(id: "unknown")

        #expect(window.open == nil)
    }

    @Test func aBookDeletedWhileOpenClosesItself() async throws {
        let model = try openModel()
        let window = LibraryWindow(over: model)
        let book = try await importBook(into: model)
        window.openBook(id: book.id)

        await model.delete(book)

        #expect(window.open == nil)
    }

    @Test func twoWindowsKeepTheirOwnOpenBookAndFilePicker() async throws {
        let model = try openModel()
        let (first, second) = (LibraryWindow(over: model), LibraryWindow(over: model))
        let a = try await importBook(into: model)
        let b = try await importBook(into: model)

        first.openBook(id: a.id)
        second.openBook(id: b.id)
        first.isChoosingFiles = true

        #expect(first.open == a && second.open == b)
        #expect(!second.isChoosingFiles)

        first.closeBook()
        #expect(first.open == nil && second.open == b)
    }

    @Test func readingProgressSavedThroughOneWindowIsWhatTheLibraryHoldsForAll() async throws {
        let model = try openModel()
        let (first, second) = (LibraryWindow(over: model), LibraryWindow(over: model))
        let book = try await importBook(into: model)
        first.openBook(id: book.id)
        second.openBook(id: book.id)
        let place = Place.pdf(pageIndex: 3, x: 0, y: 0)

        await first.model.saveProgress(place, of: book)

        #expect(second.open?.place == place && first.open?.place == place)
        #expect(model.book(id: book.id)?.place == place)
    }
}
