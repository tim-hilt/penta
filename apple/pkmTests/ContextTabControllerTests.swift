#if os(iOS)
    import SwiftUI
    import Testing
    import UIKit

    @testable import pkm

    /// Counts the changes of `AppNavigation.selected`.
    @MainActor private final class Changes {
        private(set) var count = 0
        private let navigation: AppNavigation
        init(_ navigation: AppNavigation) {
            self.navigation = navigation
            watch()
        }
        private func watch() {
            withObservationTracking {
                _ = navigation.selected
            } onChange: { [self] in
                Task { @MainActor in
                    count += 1
                    watch()
                }
            }
        }
    }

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

        @Test func aTwoContextSwipeSelectsTheContextTwoOnOnce() async {
            let (controller, navigation, _) = make(selected: .notes)
            let changes = Changes(navigation)
            let slide = controller.beginSwipe(step: 1)!
            slide.finish(completes: true, velocity: 3000, contexts: 2)
            controller.slideEnded(slide, completed: true)
            await Task.yield()
            await Task.yield()
            #expect(navigation.selected == .bookmarks)
            #expect(controller.selectedIndex == 3)
            #expect(changes.count == 1)
        }

        @Test func aCancelledTwoContextSwipeLeavesTheSelection() {
            let (controller, navigation, _) = make(selected: .notes)
            let slide = controller.beginSwipe(step: 1)!
            slide.finish(completes: false, velocity: 0, contexts: 2)
            controller.slideEnded(slide, completed: false)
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

        @Test func anAccessibilityScrollSelectsTheNeighbour() {
            let (controller, navigation, _) = make(selected: .notes)
            #expect(controller.accessibilityScroll(.left))
            #expect(navigation.selected == .drawings)
            #expect(controller.accessibilityScroll(.right))
            #expect(controller.accessibilityScroll(.right))
            #expect(navigation.selected == .tasks)
            #expect(controller.selectedIndex == 0)
        }

        @Test func anAccessibilityScrollPastTheEndsDoesNothing() {
            let (controller, navigation, _) = make()
            #expect(!controller.accessibilityScroll(.right))
            navigation.selected = .books
            #expect(!controller.accessibilityScroll(.left))
            #expect(navigation.selected == .books)
        }

        @Test func anAccessibilityScrollOnAFilterGoesOnButNotBack() {
            let (controller, navigation, _) = make()
            controller.pushedPath = { _ in .constant(["filter"]) }
            #expect(!controller.accessibilityScroll(.right))
            #expect(controller.accessibilityScroll(.left))
            #expect(navigation.selected == .notes)
        }

        @Test func anAccessibilityScrollLeavesAnimationsAsTheyAre() {
            let (controller, _, _) = make()
            UIView.setAnimationsEnabled(false)
            defer { UIView.setAnimationsEnabled(true) }
            #expect(controller.accessibilityScroll(.left))
            #expect(!UIView.areAnimationsEnabled, "as UI tests turn them off")
        }

        @Test func tappingTheSelectedTabAgainPopsItToItsFirstScreen() {
            let (controller, _, _) = make(selected: .notes)
            var paths: [AppContext: [String]] = [.tasks: ["filter"], .notes: ["note"]]
            controller.pushedPath = { context in
                Binding(get: { paths[context] ?? [] }, set: { paths[context] = $0 })
            }
            #expect(!controller.showsFirstScreen)
            let tabs = controller.viewControllers!
            #expect(controller.tabBarController(controller, shouldSelect: tabs[1]))
            #expect(controller.tabBarController(controller, shouldSelect: tabs[0]))
            #expect(paths == [.tasks: ["filter"], .notes: []], "only the selected one")
            #expect(controller.showsFirstScreen)
        }

        @Test func noTabIsTappedWhileASwipeSettles() {
            let (controller, _, _) = make()
            #expect(controller.beginSwipe(step: 1) != nil)
            #expect(!controller.tabBarController(controller, shouldSelect: controller.viewControllers![2]))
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
