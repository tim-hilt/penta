// Throwaway spike: does UITabBarController (iOS 26+) honour a custom interactive transition?
// Build + run: ./run.sh [hold|finish|cancel|interrupt]   (autodrive mode drives it without a finger)
import SwiftUI
import UIKit

struct Page: View {
    let title: String, color: Color
    var body: some View {
        NavigationStack {
            List(0..<60, id: \.self) { Text("\(title) row \($0)").listRowBackground(color.opacity(0.35)) }
                .navigationTitle(title)
        }
    }
}

final class Slide: NSObject, UIViewControllerAnimatedTransitioning {
    func transitionDuration(using c: UIViewControllerContextTransitioning?) -> TimeInterval { 0.4 }
    func animateTransition(using c: UIViewControllerContextTransitioning) {
        print("SPIKE animateTransition interactive=\(c.isInteractive)")
        guard let from = c.view(forKey: .from), let to = c.view(forKey: .to),
              let fromVC = c.viewController(forKey: .from), let toVC = c.viewController(forKey: .to) else { return }
        let w = c.containerView.bounds.width
        let dir: CGFloat = toVC.tabBarController!.viewControllers!.firstIndex(of: toVC)! >
            toVC.tabBarController!.viewControllers!.firstIndex(of: fromVC)! ? 1 : -1
        c.containerView.addSubview(to)
        to.frame = c.finalFrame(for: toVC)
        to.transform = CGAffineTransform(translationX: dir * w, y: 0)
        UIView.animate(withDuration: 0.4, delay: 0, options: .curveLinear) {
            from.transform = CGAffineTransform(translationX: -dir * w, y: 0)
            to.transform = .identity
        } completion: { _ in
            from.transform = .identity
            c.completeTransition(!c.transitionWasCancelled)
        }
    }
}

final class Tabs: UITabBarController, UITabBarControllerDelegate {
    let interaction = UIPercentDrivenInteractiveTransition()
    var interactive = false

    override func viewDidLoad() {
        super.viewDidLoad()
        delegate = self
        let a = UIHostingController(rootView: Page(title: "Tasks", color: .red))
        let b = UIHostingController(rootView: Page(title: "Notes", color: .blue))
        a.tabBarItem = UITabBarItem(title: "Tasks", image: UIImage(systemName: "checkmark.circle"), tag: 0)
        b.tabBarItem = UITabBarItem(title: "Notes", image: UIImage(systemName: "note.text"), tag: 1)
        viewControllers = [a, b]
        tabBarMinimizeBehavior = .onScrollDown
        let label = UILabel(); label.text = "+ accessory"; label.textAlignment = .center
        bottomAccessory = UITabAccessory(contentView: label)
        view.addGestureRecognizer(UIPanGestureRecognizer(target: self, action: #selector(pan(_:))))
        if let mode = ProcessInfo.processInfo.environment["AUTODRIVE"] {
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { self.autodrive(mode) }
        }
    }

    func tabBarController(_ t: UITabBarController, animationControllerForTransitionFrom f: UIViewController,
                          to: UIViewController) -> UIViewControllerAnimatedTransitioning? { print("SPIKE delegate: animationController asked"); return Slide() }
    func tabBarController(_ t: UITabBarController,
                          interactionControllerFor a: UIViewControllerAnimatedTransitioning) -> UIViewControllerInteractiveTransitioning? {
        print("SPIKE delegate: interactionController asked, interactive=\(interactive)"); return interactive ? interaction : nil
    }

    @objc func pan(_ g: UIPanGestureRecognizer) {
        let p = abs(g.translation(in: view).x) / view.bounds.width
        switch g.state {
        case .began:
            let next = selectedIndex + (g.velocity(in: view).x < 0 ? 1 : -1)
            guard next >= 0, next < viewControllers!.count else { return }
            interactive = true; selectedIndex = next
        case .changed: interaction.update(p)
        case .ended, .cancelled:
            guard interactive else { return }
            interactive = false
            p > 0.5 || abs(g.velocity(in: view).x) > 500 ? interaction.finish() : interaction.cancel()
        default: break
        }
    }

    func autodrive(_ mode: String) {
        func log(_ s: String) { print("SPIKE", s, "selected=\(selectedIndex)") }
        if mode == "minimise" { scrollDown() }
        DispatchQueue.main.asyncAfter(deadline: .now() + (mode == "minimise" ? 2 : 0)) { self.start(mode, log) }
    }

    func scrollDown() {   // minimise needs a real user scroll; drive the list's UIScrollView instead
        func find(_ v: UIView) -> UIScrollView? { (v as? UIScrollView) ?? v.subviews.lazy.compactMap(find).first }
        if let sv = find(selectedViewController!.view) { sv.setContentOffset(CGPoint(x: 0, y: 600), animated: true) }
    }

    func start(_ mode: String, _ log: @escaping (String) -> Void) {
        interactive = true; selectedIndex = 1
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { self.interaction.update(0.5); log("mid-drag 0.5") }
        DispatchQueue.main.asyncAfter(deadline: .now() + 3.5) {
            self.interactive = false
            switch mode {
            case "cancel": self.interaction.cancel()
            case "interrupt":
                self.interaction.finish()
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) {
                    self.interactive = true; self.selectedIndex = 0   // new transition mid-settle
                    log("interrupt: second transition requested")
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { self.interaction.update(0.3) }
                    DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { self.interactive = false; self.interaction.finish(); log("interrupt done") }
                }
            case "hold", "minimise": break
            default: self.interaction.finish()
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { log("after \(mode)") }
        }
    }
}

@main final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(_ a: UIApplication, configurationForConnecting s: UISceneSession, options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let c = UISceneConfiguration(name: nil, sessionRole: s.role); c.delegateClass = SceneDelegate.self; return c
    }
}
final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    func scene(_ s: UIScene, willConnectTo: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let ws = s as? UIWindowScene else { return }
        window = UIWindow(windowScene: ws); window?.rootViewController = Tabs(); window?.makeKeyAndVisible()
    }
}
