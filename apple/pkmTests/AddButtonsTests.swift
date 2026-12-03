import SwiftUI
import Testing

@testable import pkm

@MainActor @Suite struct AddButtonsTests {
    private func button(_ identifier: String) -> AddButton {
        AddButton(title: "Add", identifier: identifier, action: {})
    }

    @Test func aContextShowsItsOwnButton() {
        let buttons = AddButtons()
        buttons.report(button("task"), from: UUID(), in: .tasks)
        buttons.report(button("note"), from: UUID(), in: .notes)
        #expect(buttons.button(for: .tasks)?.identifier == "task")
        #expect(buttons.button(for: .notes)?.identifier == "note")
        #expect(buttons.button(for: .books) == nil)
    }

    @Test func aCoveredScreenHasNoButton() {
        let buttons = AddButtons()
        let screen = UUID()
        buttons.report(button("task"), from: screen, in: .tasks)
        buttons.report(nil, from: screen, in: .tasks)
        #expect(buttons.button(for: .tasks) == nil)
        buttons.report(button("task"), from: screen, in: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "task")
    }

    @Test func aPushedScreensButtonWinsUntilItIsGone() {
        let buttons = AddButtons()
        let first = UUID()
        let pushed = UUID()
        buttons.report(button("filters"), from: first, in: .tasks)
        buttons.report(button("task"), from: pushed, in: .tasks)
        // The first screen reports again, as when its button changes: still below.
        buttons.report(button("filters"), from: first, in: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "task")
        buttons.withdraw(pushed, from: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "filters")
    }

    @Test func aPushedScreenWithoutOneLeavesNoneOverTheFirst() {
        let buttons = AddButtons()
        let first = UUID()
        buttons.report(button("add-note"), from: first, in: .notes)
        buttons.withdraw(first, from: .notes)
        #expect(buttons.button(for: .notes) == nil)
    }
}
