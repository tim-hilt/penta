#if os(iOS)
    import UIKit

    /// One finger's touches sent into a window through `UIApplication`, as the system does: gesture
    /// recognizers, scroll views and swipe actions all see a real touch sequence. UIKit has no public
    /// way to make touches, so this sets the private fields of `UITouch` and `UIEvent` by name; if a
    /// system update changes them, `GestureHarnessTests` fail at the first touch.
    ///
    /// Reaches what UIKit handles (lists, scroll views, navigation, edge pans). SwiftUI's own
    /// gestures (a `ScrollView`'s rows) ignore these touches.
    @MainActor final class TouchSynthesizer {
        /// How close to a side of the window a touch must begin to count as at its edge.
        private static let edgeWidth: CGFloat = 20

        private let window: UIWindow
        private let touch = (NSClassFromString("UITouch") as! UITouch.Type).init()
        private var isDown = false

        init(window: UIWindow) { self.window = window }

        /// Puts the finger down at `point` (in the window).
        func down(at point: CGPoint) {
            isDown = true
            touch.set("setTapCount:", 1)
            touch.set("_setPathIndex:", 1)
            touch.set("_setPathIdentity:", 2)
            touch.set("_setLocationInWindow:resetPrevious:", point, true)
            touch.set("setInitialTouchTimestamp:", ProcessInfo.processInfo.systemUptime)
            touch.set("setWindow:", window)
            touch.set("setView:", window.hitTest(point, with: nil) ?? window)
            touch.set("_setIsFirstTouchForView:", true)
            // The hardware flags a touch that begins at a screen edge, as edge pans need; which edge
            // they take from where it is.
            let isAtEdge = point.x < Self.edgeWidth || point.x > window.bounds.width - Self.edgeWidth
            touch.set("_setEdgeType:", isAtEdge ? 1 : 0)
            send(.began)
        }

        func move(to point: CGPoint) {
            guard isDown else { return }
            touch.set("_setLocationInWindow:resetPrevious:", point, false)
            send(.moved)
        }

        func up() {
            guard isDown else { return }
            isDown = false
            send(.ended)
        }

        private func send(_ phase: UITouch.Phase) {
            let now = ProcessInfo.processInfo.systemUptime
            let hid = HIDEvent.digitizer(at: touch.location(in: window), in: window.bounds, phase: phase)
            touch.set("setPhase:", phase.rawValue)
            touch.set("setTimestamp:", now)
            touch.set("_setHidEvent:", hid)
            let application = UIApplication.shared
            let event = application.value(forKey: "_touchesEvent") as! UIEvent
            event.set("_setTimestamp:", now)
            event.set("_setHIDEvent:", hid)
            event.set("_clearTouches")
            event.set("_addTouch:forDelayedDelivery:", touch, false)
            application.sendEvent(event)
        }
    }

    /// An IOHID digitizer event of one finger, which UIKit's recognizers read a touch's position and
    /// timing from. IOKit isn't linked, so its functions are found at run time.
    private enum HIDEvent {
        private typealias CreateHand =
            @convention(c) (
                CFAllocator?, UInt64, UInt32, UInt32, UInt32, UInt32, UInt32, Float, Float, Float, Float, Float,
                Bool, Bool, UInt32
            ) -> CFTypeRef?
        private typealias CreateFinger =
            @convention(c) (
                CFAllocator?, UInt64, UInt32, UInt32, UInt32, Float, Float, Float, Float, Float, Bool, Bool, UInt32
            ) -> CFTypeRef?
        private typealias Append = @convention(c) (CFTypeRef, CFTypeRef, UInt32) -> Void
        private typealias SetInteger = @convention(c) (CFTypeRef, UInt32, Int) -> Void

        private nonisolated(unsafe) static let iokit = dlopen(
            "/System/Library/Frameworks/IOKit.framework/IOKit", RTLD_NOW)

        private static func function<T>(_ name: String, as _: T.Type) -> T {
            unsafeBitCast(dlsym(iokit, name), to: T.self)
        }

        /// A hand with one finger at `point` of a screen `bounds` big, its coordinates as fractions of it.
        static func digitizer(at point: CGPoint, in bounds: CGRect, phase: UITouch.Phase) -> AnyObject {
            let time = mach_absolute_time()
            let hand = function("IOHIDEventCreateDigitizerEvent", as: CreateHand.self)(
                kCFAllocatorDefault, time, 3, 0, 0, 2, 0, 0, 0, 0, 0, 0, false, false, 0)!
            function("IOHIDEventSetIntegerValue", as: SetInteger.self)(hand, 0xb0019, 1)
            // Range and touch while down, position alone while moving.
            let mask: UInt32 = phase == .moved ? 4 : 3
            let isDown = phase != .ended
            let finger = function("IOHIDEventCreateDigitizerFingerEvent", as: CreateFinger.self)(
                kCFAllocatorDefault, time, 1, 2, mask, Float(point.x / bounds.width), Float(point.y / bounds.height),
                0, 0, 0, isDown, isDown, 0)!
            function("IOHIDEventAppendEvent", as: Append.self)(hand, finger, 0)
            return hand as AnyObject
        }
    }

    extension NSObject {
        /// Calls the private method `name`, failing the test run loudly if the system no longer has it.
        private func implementation<T>(of name: String, as _: T.Type) -> (T, Selector) {
            let selector = NSSelectorFromString(name)
            precondition(responds(to: selector), "\(type(of: self)) has no \(name) any more")
            return (unsafeBitCast(method(for: selector), to: T.self), selector)
        }

        fileprivate func set(_ name: String) {
            let (call, selector) = implementation(of: name, as: (@convention(c) (AnyObject, Selector) -> Void).self)
            call(self, selector)
        }

        fileprivate func set(_ name: String, _ value: Int) {
            let (call, selector) = implementation(
                of: name, as: (@convention(c) (AnyObject, Selector, Int) -> Void).self)
            call(self, selector, value)
        }

        fileprivate func set(_ name: String, _ value: Double) {
            let (call, selector) = implementation(
                of: name, as: (@convention(c) (AnyObject, Selector, Double) -> Void).self)
            call(self, selector, value)
        }

        fileprivate func set(_ name: String, _ value: AnyObject) {
            let (call, selector) = implementation(
                of: name, as: (@convention(c) (AnyObject, Selector, AnyObject) -> Void).self)
            call(self, selector, value)
        }

        fileprivate func set(_ name: String, _ point: CGPoint, _ flag: Bool) {
            let (call, selector) = implementation(
                of: name, as: (@convention(c) (AnyObject, Selector, CGPoint, Bool) -> Void).self)
            call(self, selector, point, flag)
        }

        fileprivate func set(_ name: String, _ object: AnyObject, _ flag: Bool) {
            let (call, selector) = implementation(
                of: name, as: (@convention(c) (AnyObject, Selector, AnyObject, Bool) -> Void).self)
            call(self, selector, object, flag)
        }

        fileprivate func set(_ name: String, _ flag: Bool) {
            let (call, selector) = implementation(
                of: name, as: (@convention(c) (AnyObject, Selector, Bool) -> Void).self)
            call(self, selector, flag)
        }
    }
#endif
