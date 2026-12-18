import Foundation
import Testing
import UniformTypeIdentifiers

@testable import penta

/// A PDF shared from a browser: the Share extension hands it over, the app takes it to Import.
@MainActor @Suite struct SharedBookTests {
    let handoff = ShareHandoff(
        folder: FileManager.default.temporaryDirectory.appending(path: UUID().uuidString, directoryHint: .isDirectory))

    private func taken() throws -> [URL] {
        let destination = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        return try handoff.takeBooks(into: destination)
    }

    private func item(_ providers: NSItemProvider...) -> NSExtensionItem {
        let item = NSExtensionItem()
        item.attachments = providers
        return item
    }

    @Test func aPDFTheBrowserShowsIsAPDFPage() {
        let pdf = SharedPage(preprocessed: ["url": "https://example.com/paper", "contentType": "application/pdf"])
        #expect(pdf?.isPDF == true)
        #expect(SharedPage(address: "https://example.com/paper.PDF").isPDF)
        #expect(!SharedPage(address: "https://example.com/a", html: "<p>Hi</p>").isPDF)
    }

    @Test func aHandedOverBookIsTakenOnceUnderItsName() throws {
        try handoff.handOver(book: try writePDF(named: "paper.pdf"))

        let books = try taken()

        #expect(books.map(\.lastPathComponent) == ["paper.pdf"])
        #expect(books.allSatisfy { FileManager.default.fileExists(atPath: $0.path) })
        #expect(try taken().isEmpty)
    }

    @Test func nothingHandedOverIsNothingTaken() throws {
        #expect(try taken().isEmpty)
    }

    @Test func aSharedPDFFileIsHandedOver() async throws {
        let provider = NSItemProvider(contentsOf: try writePDF(named: "paper.pdf"))!
        provider.suggestedName = "paper"
        let shared = SharedBook(handoff: handoff, download: { _ in throw URLError(.badURL) })

        #expect(try await shared.handOver([item(provider)]))
        #expect(try taken().map(\.lastPathComponent) == ["paper.pdf"])
    }

    @Test func thePDFABrowserShowsIsDownloadedAndHandedOver() async throws {
        let results: NSDictionary = [
            NSExtensionJavaScriptPreprocessingResultsKey: [
                "url": "https://example.com/files/paper.pdf", "contentType": "application/pdf",
            ]
        ]
        let pdf = try writePDF(named: "download")
        let shared = SharedBook(handoff: handoff) { url in
            #expect(url.absoluteString == "https://example.com/files/paper.pdf")
            return pdf
        }

        let provider = NSItemProvider(item: results, typeIdentifier: UTType.propertyList.identifier)
        #expect(try await shared.handOver([item(provider)]))
        #expect(try taken().map(\.lastPathComponent) == ["paper.pdf"])
    }

    @Test func aDownloadThatIsNoPDFIsNotHandedOver() async throws {
        let page = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        try Data("<html>Log in</html>".utf8).write(to: page)
        let shared = SharedBook(handoff: handoff) { _ in page }
        let provider = NSItemProvider(object: URL(string: "https://example.com/paper.pdf")! as NSURL)

        await #expect(throws: (any Error).self) { try await shared.handOver([item(provider)]) }
        #expect(try taken().isEmpty)
    }

    @Test func theLibraryTakesWhatWasHandedOverForTheGalleryToImport() throws {
        let home = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        let library = LibraryModel(
            core: try Library.open(root: home.appending(path: "Books").path),
            coversFolder: home.appending(path: "covers"), defaults: UserDefaults(suiteName: home.lastPathComponent)!)
        library.handoff = handoff
        #expect(!library.takeSharedBooks())

        try handoff.handOver(book: try writePDF(named: "paper.pdf"))

        #expect(library.takeSharedBooks())
        #expect(library.sharedFiles.map(\.lastPathComponent) == ["paper.pdf"])
        #expect(try taken().isEmpty)
    }

    @Test func aWebPageIsNoBook() async throws {
        let shared = SharedBook(handoff: handoff, download: { _ in throw URLError(.badURL) })
        let provider = NSItemProvider(object: URL(string: "https://example.com/a")! as NSURL)

        #expect(try await !shared.handOver([item(provider)]))
    }
}
