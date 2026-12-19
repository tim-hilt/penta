#if os(iOS)
    import Observation
    import SwiftUI
    import UIKit

    /// The five Contexts as the tabs of an iPhone, in a tab bar controller the app owns rather than
    /// SwiftUI's `TabView`, which draws only the selected tab (ADR-0039). Each tab is one hosting
    /// controller, its view loaded on first show and kept, so a Context keeps its pushed screens and
    /// scroll position. The tab bar's selection and `AppNavigation.selected` follow each other; a Context
    /// Swipe (`ContextSwipeGesture`) slides the neighbouring tab in with the finger.
    @MainActor final class ContextTabController: UITabBarController, UITabBarControllerDelegate {
        /// What is pushed over a Context's first screen (`AppContext.pushedPath`).
        var pushedPath: (AppContext) -> Binding<[String]> = { _ in .constant([]) }

        let navigation: AppNavigation
        /// The Context Swipe in flight, from the request of its transition to the end of its settling.
        private(set) var settling: ContextSlide?
        private var swipe: ContextSwipeGesture?
        private var animationsWereEnabled = true
        private let addButtons: AddButtons
        private var hosts: [UIHostingController<AnyView>] = []
        /// The Theme's text colour the tab items show while unselected; none without a Theme.
        private var itemColor: UIColor?

        init(navigation: AppNavigation, addButtons: AddButtons, gallerySwipe: GallerySwipe) {
            self.navigation = navigation
            self.addButtons = addButtons
            super.init(nibName: nil, bundle: nil)
            hosts = AppContext.allCases.map { context in
                let host = UIHostingController(rootView: AnyView(EmptyView()))
                host.tabBarItem = context.tabBarItem(unselected: nil)
                return host
            }
            setViewControllers(hosts, animated: false)
            delegate = self
            swipe = ContextSwipeGesture(tabs: self)
            tabBarMinimizeBehavior = .onScrollDown
            selectedIndex = index(of: navigation.selected)
            observe {
                navigation.selected
            } apply: { [unowned self] in
                show($0)
            }
            // Under an open Drawing or Book (`ItemCover`), but while a Gallery Swipe shows them.
            observe {
                navigation.isItemOpen && !gallerySwipe.isRevealing
            } apply: { [unowned self] in
                view.isHidden = $0
                // Hidden, its tab bar and Gallery still reach VoiceOver (and UI tests) through SwiftUI.
                view.accessibilityElements = $0 ? [] : nil
            }
            // Not under an open Drawing or Book: the accessory is outside the hidden view.
            observe {
                addButtons.button(for: navigation.selected) != nil && !navigation.isItemOpen
            } apply: { [unowned self] in
                setBottomAccessory(
                    $0 ? UITabAccessory(contentView: AccessoryView(addButtons, navigation)) : nil, animated: true)
            }
        }

        @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

        /// Between appearing and disappearing. Only then does UIKit switch tabs with a transition.
        private(set) var isOnScreen = false

        override func viewDidAppear(_ animated: Bool) {
            super.viewDidAppear(animated)
            isOnScreen = true
        }

        override func viewDidDisappear(_ animated: Bool) {
            super.viewDidDisappear(animated)
            isOnScreen = false
        }

        /// Gives every tab the root `makeRoot` builds for its Context, and the tab bar the Theme's
        /// look: unselected labels and symbols in its text colour, its accent as the tint. Called again
        /// when any of it changes.
        func update(makeRoot: (AppContext) -> AnyView, palette: Palette, style: UIUserInterfaceStyle) {
            let color =
                palette.isThemed
                ? palette.textColors.text.resolvedColor(with: UITraitCollection(userInterfaceStyle: style)) : nil
            for (context, host) in zip(AppContext.allCases, hosts) { host.rootView = makeRoot(context) }
            // New items only for a new colour: each update would otherwise redraw the tab bar.
            if color != itemColor {
                itemColor = color
                for (context, host) in zip(AppContext.allCases, hosts) {
                    host.tabBarItem = context.tabBarItem(unselected: color)
                }
            }
            tabBar.tintColor = palette.isThemed ? UIColor(palette.accent) : nil
        }

        /// Whether the selected Context shows its first screen, the only one a Context Swipe starts on.
        var showsFirstScreen: Bool { pushedPath(navigation.selected).wrappedValue.isEmpty }

        // MARK: Selection

        func tabBarController(_ tabBarController: UITabBarController, didSelect viewController: UIViewController) {
            guard let index = viewControllers?.firstIndex(of: viewController) else { return }
            navigation.selected = AppContext.allCases[index]
        }

        func tabBarController(_ tabBarController: UITabBarController, shouldSelect viewController: UIViewController)
            -> Bool
        {
            // A switch now would cut the settling Context Swipe's transition short.
            guard settling == nil else { return false }
            if viewController === selectedViewController { returnToTop() }
            return true
        }

        /// What a tap on the selected tab does in every app: back to the first screen or, there, up to its top.
        private func returnToTop() {
            let path = pushedPath(navigation.selected)
            guard path.wrappedValue.isEmpty else {
                path.wrappedValue = []
                return
            }
            guard let list = selectedViewController?.view.mainScrollView else { return }
            list.setContentOffset(CGPoint(x: list.contentOffset.x, y: -list.adjustedContentInset.top), animated: true)
        }

        /// Starts a Context Swipe `step` Contexts on (1 next, -1 previous); `nil` past the ends. The tab
        /// bar's selection moves with the transition, `AppNavigation.selected` only when it completes.
        /// `nil` too before the tabs are on screen: UIKit would switch at once, and the slide never end.
        func beginSwipe(step: Int) -> ContextSlide? {
            guard isOnScreen, let next = navigation.selected.neighbour(step) else { return nil }
            let slide = ContextSlide(
                step: step, transition: ContextSwipe.transition(reduceMotion: UIAccessibility.isReduceMotionEnabled)
            ) { [weak self] in self?.swipeEnded(to: next, completed: $0) }
            settling = slide
            // UIKit slides only with animations on, which UI tests turn off (`PentaApp`) until the swipe ends.
            animationsWereEnabled = UIView.areAnimationsEnabled
            UIView.setAnimationsEnabled(true)
            selectedIndex = index(of: next)
            return slide
        }

        /// VoiceOver's three-finger swipe, which reaches the controller along the responder chain from any
        /// element of its tabs: switches to the neighbour at once, without the slide, by the rule of a swipe
        /// from the edge it starts at, since a screen reader has no row swipe to conflict with. `direction` is
        /// the fingers': `.left` goes on to the next Context, as a swipe left does, `.right` back.
        override func accessibilityScroll(_ direction: UIAccessibilityScrollDirection) -> Bool {
            let step: Int
            switch direction {
            case .left: step = 1
            case .right: step = -1
            default: return super.accessibilityScroll(direction)
            }
            guard navigation.canSwitchContext, settling == nil,
                ContextSwipe.starts(
                    from: step > 0 ? .trailingEdge : .leadingEdge, in: navigation.selected,
                    isPushed: !showsFirstScreen, isOnRow: false),
                let next = navigation.selected.neighbour(step)
            else { return false }
            arrive(at: next)
            return true
        }

        func swipeEnded(to context: AppContext, completed: Bool) {
            settling = nil
            UIView.setAnimationsEnabled(animationsWereEnabled)
            if completed { arrive(at: context) }
        }

        /// Ends a switch by swipe on `context`: its tab, the selection, the haptic and VoiceOver's focus.
        private func arrive(at context: AppContext) {
            show(context)  // now, not on observing the selection, for the focus below
            navigation.selected = context
            UISelectionFeedbackGenerator().selectionChanged()
            // Moves VoiceOver's focus to the new Context's first screen, which it reads out.
            UIAccessibility.post(notification: .screenChanged, argument: selectedViewController?.view)
        }

        func tabBarController(
            _ tabBarController: UITabBarController,
            animationControllerForTransitionFrom fromVC: UIViewController, to toVC: UIViewController
        ) -> UIViewControllerAnimatedTransitioning? {
            settling.flatMap { $0.isStarted ? nil : $0 }
        }

        func tabBarController(
            _ tabBarController: UITabBarController,
            interactionControllerFor animationController: UIViewControllerAnimatedTransitioning
        ) -> UIViewControllerInteractiveTransitioning? {
            animationController as? ContextSlide
        }

        /// Selects the tab of `context` at once, as links, the Command Menu and the restore ask.
        private func show(_ context: AppContext) {
            let target = index(of: context)
            guard selectedIndex != target else { return }
            UIView.performWithoutAnimation { selectedIndex = target }
        }

        private func index(of context: AppContext) -> Int { AppContext.allCases.firstIndex(of: context)! }

        /// Calls `apply` with what `read` gives now and after every change of it.
        private func observe<T>(_ read: @escaping @MainActor () -> T, apply: @escaping @MainActor (T) -> Void) {
            let value = withObservationTracking(read) { [weak self] in
                Task { @MainActor in self?.observe(read, apply: apply) }
            }
            apply(value)
        }
    }

    extension UIView {
        /// The screen's list or grid in this view: the outermost scroll view at least half as high, not
        /// one in a bar.
        fileprivate var mainScrollView: UIScrollView? {
            var level = [self]
            while !level.isEmpty {
                let found = level.lazy.compactMap { $0 as? UIScrollView }.first {
                    $0.bounds.height >= self.bounds.height / 2
                }
                if let found { return found }
                level = level.flatMap(\.subviews)
            }
            return nil
        }
    }

    extension AppContext {
        /// The Context's tab: its title and symbol, the symbol in `unselected`, if any, while the tab is
        /// not selected, as the tab bar of iOS 26 draws it in its own colour otherwise.
        @MainActor fileprivate func tabBarItem(unselected color: UIColor?) -> UITabBarItem {
            let symbolImage = UIImage(systemName: symbol)
            let item = UITabBarItem(
                title: String(localized: title), image: color.flatMap(tabIcon) ?? symbolImage,
                selectedImage: color == nil ? nil : UIImage(systemName: "\(symbol).fill") ?? symbolImage)
            item.setTitleTextAttributes(color.map { [.foregroundColor: $0] }, for: .normal)
            item.accessibilityIdentifier = rawValue
            return item
        }
    }

    /// The accessory's "+" of the selected Context, which also learns whether the accessory is expanded
    /// (above the tab bar) or inline (beside the minimised one).
    private final class AccessoryView: UIView {
        init(_ buttons: AddButtons, _ navigation: AppNavigation) {
            super.init(frame: .zero)
            let content = UIHostingConfiguration { AccessoryContent(buttons: buttons, navigation: navigation) }
                .margins(.all, 0).makeContentView()
            content.translatesAutoresizingMaskIntoConstraints = false
            addSubview(content)
            NSLayoutConstraint.activate([
                content.leadingAnchor.constraint(equalTo: leadingAnchor),
                content.trailingAnchor.constraint(equalTo: trailingAnchor),
                content.topAnchor.constraint(equalTo: topAnchor),
                content.bottomAnchor.constraint(equalTo: bottomAnchor),
            ])
            registerForTraitChanges([UITraitTabAccessoryEnvironment.self]) { (view: AccessoryView, _) in
                buttons.isExpanded = view.traitCollection.tabAccessoryEnvironment != .inline
            }
        }

        @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }
    }

    private struct AccessoryContent: View {
        let buttons: AddButtons
        let navigation: AppNavigation

        var body: some View {
            if let button = buttons.button(for: navigation.selected) { AccessoryButton(button: button) }
        }
    }

    /// The five Contexts as an iPhone's tabs. `makeRoot` builds a Context's whole content with the
    /// environment it needs, as hosting controllers don't inherit SwiftUI's.
    struct ContextTabs: UIViewControllerRepresentable {
        let navigation: AppNavigation
        let addButtons: AddButtons
        let gallerySwipe: GallerySwipe
        let makeRoot: (AppContext) -> AnyView
        @Environment(TasksWindow.self) private var tasks
        @Environment(NotesWindow.self) private var notes
        @Environment(BookmarksWindow.self) private var bookmarks
        @Environment(\.palette) private var palette
        @Environment(\.colorScheme) private var colorScheme

        func makeUIViewController(context: Context) -> ContextTabController {
            ContextTabController(navigation: navigation, addButtons: addButtons, gallerySwipe: gallerySwipe)
        }

        func updateUIViewController(_ controller: ContextTabController, context: Context) {
            controller.pushedPath = { [tasks, notes, bookmarks] in
                $0.pushedPath(tasks: tasks, notes: notes, bookmarks: bookmarks)
            }
            controller.update(makeRoot: makeRoot, palette: palette, style: colorScheme == .dark ? .dark : .light)
        }
    }

#endif
