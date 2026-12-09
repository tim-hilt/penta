import SwiftUI
import WebKit

extension View {
    /// Web links (`http`, `https`) opened from this view show in a sheet with a web view, not in the browser.
    func opensWebLinksInApp() -> some View { modifier(PageSheet()) }
}

private struct PageSheet: ViewModifier {
    @State private var page: Page?

    func body(content: Content) -> some View {
        content
            .environment(
                \.openURL,
                OpenURLAction { url in
                    guard ["http", "https"].contains(url.scheme?.lowercased()) else { return .systemAction }
                    page = Page(url: url)
                    return .handled
                }
            )
            .sheet(item: $page) { PageView(url: $0.url) }
    }
}

private struct Page: Identifiable {
    let url: URL
    var id: String { url.absoluteString }
}

private struct PageView: View {
    @Environment(\.dismiss) private var dismiss
    @State private var page = WebPage()
    let url: URL

    var body: some View {
        NavigationStack {
            WebView(page)
                .navigationTitle(page.title)
                #if os(iOS)
                    .navigationBarTitleDisplayMode(.inline)
                #endif
                .toolbar { Button("Done") { dismiss() }.accessibilityIdentifier("page-done") }
        }
        .task { page.load(url) }
        #if os(macOS)
            .frame(minWidth: 720, minHeight: 560)
        #endif
    }
}
