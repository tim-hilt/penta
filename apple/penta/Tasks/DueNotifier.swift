import Foundation
import Observation
import UserNotifications

/// Registers the core's notification plan as local notifications (ADR-0042) and asks for permission.
/// It decides nothing: the plan has every rule. Also hears the user's answer to a notification: a tap
/// (`tappedTask`) or its Done action (`onDone`), the only one: Rejecting is not offered.
@MainActor @Observable
final class DueNotifier: NSObject, UNUserNotificationCenterDelegate {
    /// Whether the user refused notifications, which Settings points out.
    private(set) var isDenied = false
    /// The Task whose notification was tapped, until `handledTap`.
    private(set) var tappedTask: String?
    /// Closes the Task the Done action names; may run with the app in the background.
    @ObservationIgnored var onDone: ((String) -> Void)?
    private nonisolated static let doneCategory = "due", doneAction = "done"
    @ObservationIgnored private var registered: [DueNotification]?
    @ObservationIgnored private let center = UNUserNotificationCenter.current()

    override init() {
        super.init()
        center.delegate = self
        let done = UNNotificationAction(
            identifier: Self.doneAction, title: String(localized: "Done"), options: [])
        center.setNotificationCategories([
            UNNotificationCategory(identifier: Self.doneCategory, actions: [done], intentIdentifiers: [])
        ])
    }

    /// Forgets the tap once the Task's sheet is open.
    func handledTap() { tappedTask = nil }

    nonisolated func userNotificationCenter(
        _ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse
    ) async {
        guard let id = response.notification.request.content.userInfo["task"] as? String else { return }
        let action = response.actionIdentifier
        await MainActor.run {
            if action == Self.doneAction {
                onDone?(id)
            } else if action == UNNotificationDefaultActionIdentifier {
                tappedTask = id
            }
        }
    }

    /// Replaces the registered notifications with `plan`; quiet if it is the one registered already.
    func register(_ plan: [DueNotification]) {
        guard plan != registered else { return }
        registered = plan
        center.removeAllPendingNotificationRequests()
        for item in plan {
            let content = UNMutableNotificationContent()
            content.title = item.title
            content.sound = .default
            content.categoryIdentifier = Self.doneCategory
            content.userInfo = ["task": item.taskId]
            let moment = Date(timeIntervalSince1970: TimeInterval(item.unixSeconds))
            let parts = Calendar.current.dateComponents(in: .current, from: moment)
            let trigger = UNCalendarNotificationTrigger(
                dateMatching: DateComponents(
                    year: parts.year, month: parts.month, day: parts.day, hour: parts.hour,
                    minute: parts.minute, second: parts.second),
                repeats: false)
            center.add(UNNotificationRequest(identifier: item.id, content: content, trigger: trigger))
        }
    }

    /// Asks for permission the first time (the system asks only once) and keeps `isDenied` current.
    /// Called when a Due date is set, never at launch.
    func requestPermission() {
        Task {
            _ = try? await center.requestAuthorization(options: [.alert, .sound])
            await refreshStatus()
        }
    }

    /// Reads whether the user refused, for Settings.
    func refreshStatus() async {
        isDenied = await center.notificationSettings().authorizationStatus == .denied
    }
}
