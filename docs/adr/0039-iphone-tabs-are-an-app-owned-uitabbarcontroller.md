# iPhone tabs are an app-owned UITabBarController

On iPhone the Contexts are the tabs of a `UITabBarController` the app owns, one hosting controller each, so that a Context Swipe can use UIKit's interactive tab transition with both Contexts live side by side. SwiftUI's `TabView` draws only the selected tab, and a SwiftUI-only preview or snapshot of the neighbour can't be seamless. The cost: what `TabView` gave for free is rebuilt for iPhone (tab items, the "+" accessory, the environment of each Context, a tap on the selected tab). iPad and Mac keep `TabView` and the sidebar.
