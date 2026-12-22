# A quick Context Swipe during a hitch springs back

Status: needs-triage

If the app stalls while the finger moves, the edge pan begins and ends at the same late point. `UIPanGestureRecognizer.translation` counts from there, so `ContextSwipeGesture` sees 0 pt of a 260 pt drag and cancels. Logged on the iPhone 15 Pro simulator with the app frozen for 0.3 s at a time; not seen on a device.

Possible fix: count the distance from where the touch went down. When the pan never begins at all (more frequent in the same runs), that's UIKit's.
