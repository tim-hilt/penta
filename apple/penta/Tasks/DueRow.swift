import SwiftUI

extension Due {
    /// The hour a Due time starts at when the Time toggle is switched on; the hour a Due date alone notifies.
    static let defaultHour = 9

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

/// A Task's Due date in its sheet: a button to add one, or the date's picker, a Time toggle with the
/// time's picker, and a button to clear both. The Due time can't exist without the date.
struct DueRow: View {
    @Binding var due: Due?
    var calendar: Calendar = .current

    var body: some View {
        if let current = due {
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    DatePicker("Due", selection: moment(of: current), displayedComponents: .date)
                        .accessibilityIdentifier("task-due-date")
                    Button("Clear Due date", systemImage: "xmark.circle.fill") { due = nil }
                        .labelStyle(.iconOnly)
                        .buttonStyle(.plain)
                        .foregroundStyle(.secondary)
                        .accessibilityIdentifier("task-due-clear")
                }
                HStack {
                    Toggle("Time", isOn: hasTime(of: current))
                        .fixedSize()
                        .accessibilityIdentifier("task-due-time-toggle")
                    if current.time != nil {
                        DatePicker("Time", selection: moment(of: current), displayedComponents: .hourAndMinute)
                            .labelsHidden()
                            .accessibilityIdentifier("task-due-time")
                    }
                }
            }
        } else {
            Button("Add Due date", systemImage: "calendar") {
                due = Due(moment: .now, withTime: false, calendar: calendar)
            }
            .buttonStyle(.glass)
            .accessibilityIdentifier("task-due-add")
        }
    }

    /// What the day and time pickers share: each changes only its own part of the moment.
    private func moment(of current: Due) -> Binding<Date> {
        Binding(
            get: { current.moment(in: calendar) },
            set: { due = Due(moment: $0, withTime: current.time != nil, calendar: calendar) })
    }

    /// Switching the time on starts at 9:00, the hour a date alone notifies.
    private func hasTime(of current: Due) -> Binding<Bool> {
        Binding(
            get: { current.time != nil },
            set: { on in
                let day = current.moment(in: calendar)
                let start = calendar.date(bySettingHour: Due.defaultHour, minute: 0, second: 0, of: day) ?? day
                due = Due(moment: on ? start : day, withTime: on, calendar: calendar)
            })
    }
}
