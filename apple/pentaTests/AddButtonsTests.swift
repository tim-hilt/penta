import SwiftUI
import Testing

@testable import penta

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
        buttons.update(nil, from: screen, in: .tasks)
        #expect(buttons.button(for: .tasks) == nil)
        buttons.update(button("task"), from: screen, in: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "task")
    }

    @Test func aPushedScreensButtonWinsUntilItIsGone() {
        let buttons = AddButtons()
        let first = UUID()
        let pushed = UUID()
        buttons.report(button("filters"), from: first, in: .tasks)
        buttons.report(button("task"), from: pushed, in: .tasks)
        // The first screen's button changes: still below.
        buttons.update(button("filters"), from: first, in: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "task")
        buttons.withdraw(pushed, from: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "filters")
    }

    @Test func aCoveredScreenThatChangesItsButtonStaysBelow() {
        let buttons = AddButtons()
        let first = UUID()
        let pushed = UUID()
        buttons.report(button("add-filter"), from: first, in: .tasks)
        buttons.withdraw(first, from: .tasks)
        buttons.report(button("add-task"), from: pushed, in: .tasks)
        // A sheet over the pushed screen covers both, then closes.
        buttons.update(nil, from: first, in: .tasks)
        buttons.update(nil, from: pushed, in: .tasks)
        buttons.update(button("add-filter"), from: first, in: .tasks)
        buttons.update(button("add-task"), from: pushed, in: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "add-task")
        buttons.withdraw(pushed, from: .tasks)
        buttons.report(button("add-filter"), from: first, in: .tasks)
        #expect(buttons.button(for: .tasks)?.identifier == "add-filter", "popped back to the first")
    }

    @Test func aPushedScreenWithoutOneLeavesNoneOverTheFirst() {
        let buttons = AddButtons()
        let first = UUID()
        buttons.report(button("add-note"), from: first, in: .notes)
        buttons.withdraw(first, from: .notes)
        #expect(buttons.button(for: .notes) == nil)
    }
}
