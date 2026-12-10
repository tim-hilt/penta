import SwiftUI

extension View {
    /// Marks the row a `rowConfirmationDialog` anchors at, while `isAnchor`.
    func confirmationAnchor(_ isAnchor: Bool) -> some View {
        anchorPreference(key: ConfirmationAnchor.self, value: .bounds) { isAnchor ? $0 : nil }
    }

    /// A confirmation dialog for `item`, anchored at the row marked by `confirmationAnchor` but held
    /// by the list: a row's swipe ends by recycling its cell, which takes a dialog on the row with it.
    func rowConfirmationDialog<Item, Actions: View>(
        _ title: Text, item: Binding<Item?>, @ViewBuilder actions: @escaping (Item) -> Actions
    ) -> some View {
        overlayPreferenceValue(ConfirmationAnchor.self) { anchor in
            GeometryReader { proxy in
                DialogHost(rect: anchor.map { proxy[$0] }, title: title, item: item, actions: actions)
            }
        }
    }
}

private struct ConfirmationAnchor: PreferenceKey {
    static let defaultValue: SwiftUI.Anchor<CGRect>? = nil
    static func reduce(value: inout SwiftUI.Anchor<CGRect>?, nextValue: () -> SwiftUI.Anchor<CGRect>?) {
        value = value ?? nextValue()
    }
}

/// A clear stand-in for the row, which stays where the row was once its cell is recycled. The dialog
/// points at its layout frame: it's placed by `position`, not `offset`, with the dialog inside, as
/// `position` fills the overlay.
private struct DialogHost<Item, Actions: View>: View {
    let rect: CGRect?
    let title: Text
    @Binding var item: Item?
    let actions: (Item) -> Actions
    @State private var last = CGRect.zero

    var body: some View {
        let frame = rect ?? last
        Color.clear
            .frame(width: frame.width, height: frame.height)
            .onChange(of: rect, initial: true) { if let rect { last = rect } }
            .confirmationDialog(
                title, isPresented: Binding(get: { item != nil }, set: { if !$0 { item = nil } }), presenting: item,
                actions: actions
            )
            .position(x: frame.midX, y: frame.midY)
            .allowsHitTesting(false)
    }
}
