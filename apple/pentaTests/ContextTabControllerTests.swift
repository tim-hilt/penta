#if os(iOS)
    import SwiftUI
    import Testing
    import UIKit

    @testable import penta

    @MainActor @Suite struct ContextTabControllerTests {
        private func make(selected: AppContext = .tasks) -> (ContextTabController, AppNavigation, AddButtons) {
            let navigation = AppNavigation(remembering: nil)
            navigation.selected = selected
            let buttons = AddButtons()
            let controller = ContextTabController(
                navigation: navigation, addButtons: buttons, gallerySwipe: GallerySwipe())
            controller.update(makeRoot: { _ in AnyView(EmptyView()) }, palette: Palette(.penta), style: .light)
            return (controller, navigation, buttons)
        }

        /// `controller` as the root of a window, once it has appeared.
        private func show(_ controller: ContextTabController) async throws {
            let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
            let window = scene.map(UIWindow.init(windowScene:)) ?? UIWindow()
            window.rootViewController = controller
            window.makeKeyAndVisible()
            TestWindows.keep(window)
            for _ in 0..<100 where !controller.isOnScreen { try await Task.sleep(for: .milliseconds(20)) }
            try #require(controller.isOnScreen)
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

        /// UIKit would switch at once, without the slide, which then never ends.
        @Test func noSwipeStartsBeforeTheTabsAppear() {
            let (controller, _, _) = make()
            #expect(controller.beginSwipe(step: 1) == nil)
            #expect(controller.selectedIndex == 0)
            #expect(controller.tabBarController(controller, shouldSelect: controller.viewControllers![2]))
        }

        @Test func noTabIsTappedWhileASwipeSettles() async throws {
            let (controller, _, _) = make()
            try await show(controller)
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
