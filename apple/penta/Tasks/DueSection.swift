import SwiftUI

extension Now {
    /// The current instant and the Device's zone, which the core judges a Filter's dates by.
    static var current: Now { Now(.now) }

    /// `moment` in `zone`.
    init(_ moment: Date, zone: TimeZone = .current) {
        self.init(
            unixSeconds: Int64(moment.timeIntervalSince1970.rounded(.down)),
            offsetMinutes: Int16(zone.secondsFromGMT(for: moment) / 60))
    }
}

extension TaskQuickAdd {
    /// The Due date the Shortcuts set at `now`, if any. The core gives a Due time the UTC offset of
    /// `now`; this one has the offset `calendar`'s zone has on the Due date, which differs across a
    /// daylight-saving change (`mon 14:00` typed on the Friday before).
    func due(at now: Date = .now, calendar: Calendar = .current) -> Due? {
        guard let due = self.due(now: Now(now, zone: calendar.timeZone)) else { return nil }
        guard let time = due.time,
            let moment = calendar.date(
                from: DateComponents(
                    year: Int(due.date.year), month: Int(due.date.month), day: Int(due.date.day),
                    hour: Int(time.hour), minute: Int(time.minute)))
        else { return due }
        return Due(moment: moment, withTime: true, calendar: calendar)
    }
}

extension Due {
    /// The hour a Due time starts at when the Time toggle is switched on; the hour a Due date alone notifies.
    static let defaultHour = 9

    /// `due` with the Time switched `on` or off: on, it starts at 9:00 on its day, today without one;
    /// off, the date stays.
    static func switchingTime(_ on: Bool, of due: Due?, now: Date = .now, calendar: Calendar = .current) -> Due? {
        guard on || due != nil else { return nil }
        let day = due?.moment(in: calendar) ?? calendar.startOfDay(for: now)
        let start = calendar.date(bySettingHour: defaultHour, minute: 0, second: 0, of: day) ?? day
        return Due(moment: on ? start : day, withTime: on, calendar: calendar)
    }

    /// The Due date that `moment` shows as in `calendar`'s zone: its day, and its time of day if
    /// `withTime`, which then keeps the zone's UTC offset.
    init(moment: Date, withTime: Bool, calendar: Calendar = .current) {
        let parts = calendar.dateComponents([.year, .month, .day, .hour, .minute], from: moment)
        let day = Day(
            year: UInt16(clamping: parts.year ?? 0), month: UInt8(clamping: parts.month ?? 0),
            day: UInt8(clamping: parts.day ?? 0))
        let time = TimeOfDay(
            hour: UInt8(clamping: parts.hour ?? 0), minute: UInt8(clamping: parts.minute ?? 0),
            offsetMinutes: Int16(calendar.timeZone.secondsFromGMT(for: moment) / 60))
        self.init(date: day, time: withTime ? time : nil)
    }

    /// The moment the pickers show: a date alone is the start of its day in `calendar`'s zone; a
    /// time is the instant it names, so that it shows in the Device's zone, whatever zone it was set in.
    func moment(in calendar: Calendar = .current) -> Date {
        var calendar = calendar
        var parts = DateComponents(year: Int(date.year), month: Int(date.month), day: Int(date.day))
        if let time {
            calendar.timeZone = TimeZone(secondsFromGMT: Int(time.offsetMinutes) * 60) ?? calendar.timeZone
            (parts.hour, parts.minute) = (Int(time.hour), Int(time.minute))
        }
        return calendar.date(from: parts) ?? .now
    }
}

/// A Task's Due date in its sheet, as in Reminders: a Date and a Time row, each with its value below
/// and a switch; a tap on a row that is on shows its picker. A Due time can't exist without the date:
/// switching the Time on without one dues today, switching the Date off clears both.
struct DueSection: View {
    @Binding var due: Due?
    var calendar: Calendar = .current
    /// The row whose picker shows.
    @State private var picking: Part?

    private enum Part { case date, time }

    var body: some View {
        let color = due.map { DueLabel($0, now: .now, calendar: calendar).urgency.color }
        Section("Due") {
            row(.date, "Date", systemImage: "calendar", tile: .red, value: due.map(dateText), color: color)
                .accessibilityIdentifier("task-due-toggle")
            if picking == .date, let current = due {
                DatePicker("Date", selection: moment(of: current), displayedComponents: .date)
                    .datePickerStyle(.graphical)
                    .labelsHidden()
                    .accessibilityIdentifier("task-due-date")
            }
            row(.time, "Time", systemImage: "clock", tile: .blue, value: due.flatMap(timeText), color: color)
                .accessibilityIdentifier("task-due-time-toggle")
            if picking == .time, let current = due, current.time != nil {
                DatePicker("Time", selection: moment(of: current), displayedComponents: .hourAndMinute)
                    #if os(iOS)
                        .datePickerStyle(.wheel)
                    #endif
                    .labelsHidden()
                    .frame(maxWidth: .infinity)
                    .accessibilityIdentifier("task-due-time")
            }
        }
        .themedRows()
    }

    /// A switch with an icon, the title and, if on, the value; switching it on shows its picker.
    private func row(
        _ part: Part, _ title: LocalizedStringKey, systemImage: String, tile: Color, value: String?, color: Color?
    ) -> some View {
        let isOn = value != nil
        return Toggle(isOn: Binding(get: { isOn }, set: { switchOn in withAnimation { set(part, on: switchOn) } })) {
            Label {
                VStack(alignment: .leading, spacing: 2) {
                    Text(title)
                    if let value {
                        Text(verbatim: value).font(.footnote).foregroundStyle(color ?? .secondary)
                    }
                }
            } icon: {
                Image(systemName: systemImage)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.white)
                    .frame(width: 28, height: 28)
                    .background(tile, in: .rect(cornerRadius: 7))
            }
            .contentShape(.rect)
            .onTapGesture { if isOn { withAnimation { toggle(part) } } }
        }
        .toggleStyle(.switch)
        .accessibilityAction(named: picking == part ? "Hide Picker" : "Show Picker") {
            if isOn { withAnimation { toggle(part) } }
        }
    }

    private func toggle(_ part: Part) { picking = picking == part ? nil : part }

    private func set(_ part: Part, on: Bool) {
        switch part {
        case .date: due = on ? Due(moment: .now, withTime: false, calendar: calendar) : nil
        case .time: due = Due.switchingTime(on, of: due, calendar: calendar)
        }
        picking = on ? part : nil
    }

    /// What the day and time pickers share: each changes only its own part of the moment.
    private func moment(of current: Due) -> Binding<Date> {
        Binding(
            get: { current.moment(in: calendar) },
            set: { due = Due(moment: $0, withTime: current.time != nil, calendar: calendar) })
    }

    /// `Today`, `Tomorrow`, otherwise the full date, in the Device's locale.
    private func dateText(_ due: Due) -> String {
        let formatter = DateFormatter()
        formatter.calendar = calendar
        formatter.timeZone = calendar.timeZone
        formatter.dateStyle = .full
        formatter.doesRelativeDateFormatting = true
        return formatter.string(from: due.moment(in: calendar))
    }

    private func timeText(_ due: Due) -> String? {
        guard due.time != nil else { return nil }
        let formatter = DateFormatter()
        formatter.calendar = calendar
        formatter.timeZone = calendar.timeZone
        formatter.timeStyle = .short
        return formatter.string(from: due.moment(in: calendar))
    }
}

/// How a Task's Due date reads in a row: `Today`, `Tomorrow`, a weekday within the week, otherwise
/// `3 Jun`, plus the time if it has one, in the Device's zone. Its `urgency` colours the text.
struct DueLabel: Equatable {
    enum Urgency: Equatable {
        case overdue, today, later

        var color: Color {
            switch self {
            case .overdue: .red
            case .today: .green
            case .later: .purple
            }
        }
    }

    let text: String
    /// The text as VoiceOver reads it, with the urgency in words: "Due tomorrow, 14:00, overdue".
    let spoken: String
    let urgency: Urgency

    /// A Due time already past counts as overdue, a date alone only once its day is.
    init(_ due: Due, now: Date, calendar: Calendar = .current) {
        let moment = due.moment(in: calendar)
        let days =
            calendar.dateComponents(
                [.day], from: calendar.startOfDay(for: now), to: calendar.startOfDay(for: moment)
            ).day ?? 0
        let day: String
        switch days {
        case 0: day = "Today"
        case 1: day = "Tomorrow"
        case 2...6: day = Self.format(moment, "EEEE", calendar)
        default: day = Self.format(moment, "dMMM", calendar)
        }
        let time = due.time == nil ? nil : Self.format(moment, "HH:mm", calendar, fixed: true)
        urgency = days < 0 || (due.time != nil && moment < now) ? .overdue : days == 0 ? .today : .later
        text = ([day, time].compactMap { $0 }).joined(separator: " ")
        // "Today" and "Tomorrow" read mid-sentence in lowercase; dates and weekdays stay as they are.
        let spokenDay = days == 0 || days == 1 ? day.lowercased() : day
        spoken = (["Due \(spokenDay)", time] + [urgency == .overdue ? "overdue" : nil])
            .compactMap { $0 }.joined(separator: ", ")
    }

    /// `pattern` in the calendar's zone and locale: a localized template, or the exact pattern if `fixed`.
    private static func format(_ moment: Date, _ pattern: String, _ calendar: Calendar, fixed: Bool = false) -> String {
        let formatter = DateFormatter()
        formatter.calendar = calendar
        formatter.timeZone = calendar.timeZone
        formatter.locale = fixed ? Locale(identifier: "en_US_POSIX") : calendar.locale ?? .current
        if fixed { formatter.dateFormat = pattern } else { formatter.setLocalizedDateFormatFromTemplate(pattern) }
        return formatter.string(from: moment)
    }
}

/// A Due date in a row: its text, coloured by urgency, read by VoiceOver with its meaning.
struct DueText: View {
    let due: Due
    var now: Date = .now

    var body: some View {
        let label = DueLabel(due, now: now)
        Text(verbatim: label.text)
            .foregroundStyle(label.urgency.color)
            .lineLimit(1)
            .fixedSize()
            .accessibilityLabel(label.spoken)
    }
}
