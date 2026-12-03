#if os(iOS)
    import SwiftUI
    import Testing
    import UIKit

    @testable import pkm

    @MainActor @Suite struct ContextTabControllerTests {
        private func make(selected: AppContext = .tasks) -> (ContextTabController, AppNavigation, AddButtons) {
            let navigation = AppNavigation(remembering: nil)
            navigation.selected = selected
            let buttons = AddButtons()
            let controller = ContextTabController(navigation: navigation, addButtons: buttons)
            controller.update(makeRoot: { _ in AnyView(EmptyView()) }, palette: Palette(.excalidraw), style: .light)
            return (controller, navigation, buttons)
        }

        @Test func thereIsOneTabPerContextInOrderOpenOnTheSelectedOne() {
            let (controller, _, _) = make(selected: .drawings)
            #expect(
                controller.viewControllers?.map(\.tabBarItem.title)
                    == AppContext.allCases.map { String(localized: $0.title) })
            #expect(controller.selectedIndex == 2)
        }

        @Test func tappingATabSelectsItsContext() {
            let (controller, navigation, _) = make()
            let notes = controller.viewControllers![1]
            controller.selectedIndex = 1
            controller.tabBarController(controller, didSelect: notes)
            #expect(navigation.selected == .notes)
        }

        @Test func anOutsideChangeSelectsTheTab() async {
            let (controller, navigation, _) = make()
            navigation.selected = .books
            await Task.yield()
            #expect(controller.selectedIndex == 4)
            navigation.selected = .tasks
            await Task.yield()
            #expect(controller.selectedIndex == 0, "and again")
        }

        @Test func aCompletedSwipeSelectsItsContext() {
            let (controller, navigation, _) = make()
            controller.swipeEnded(to: .notes, completed: true)
            #expect(navigation.selected == .notes)
        }

        @Test func aCancelledSwipeLeavesTheSelection() {
            let (controller, navigation, _) = make()
            controller.swipeEnded(to: .notes, completed: false)
            #expect(navigation.selected == .tasks)
        }

        @Test func noSwipeStartsPastTheEnds() {
            let (controller, _, _) = make()
            #expect(controller.beginSwipe(step: -1) == nil)
        }

        @Test func tappingTheSelectedTabAgainAsksForItsFirstScreen() {
            let (controller, _, _) = make(selected: .notes)
            var asked: [AppContext] = []
            controller.showFirstScreen = { asked.append($0) }
            let vcs = controller.viewControllers!
            #expect(controller.tabBarController(controller, shouldSelect: vcs[1]))
            #expect(controller.tabBarController(controller, shouldSelect: vcs[0]))
            #expect(asked == [.notes])
        }

        @Test func theAccessoryIsThereWhileTheSelectedContextHasAPlus() async {
            let (controller, _, buttons) = make()
            #expect(controller.bottomAccessory == nil)
            buttons.report(AddButton(title: "Add", identifier: "add", action: {}), from: UUID(), in: .tasks)
            await Task.yield()
            #expect(controller.bottomAccessory != nil)
        }
    }

#endif
