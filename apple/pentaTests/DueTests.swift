import Foundation
import Testing

@testable import penta

@Suite struct DueTests {
    private func calendar(_ zone: String) -> Calendar {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(identifier: zone)!
        return calendar
    }

    @Test func aDateAloneIsTheDayInTheDevicesZone() {
        let berlin = calendar("Europe/Berlin")
        let evening = berlin.date(from: DateComponents(year: 2025, month: 6, day: 3, hour: 23, minute: 30))!
        let due = Due(moment: evening, withTime: false, calendar: berlin)
        #expect(due == Due(date: Day(year: 2025, month: 6, day: 3), time: nil))
        #expect(due.moment(in: berlin) == berlin.startOfDay(for: evening))
    }

    @Test func aTimeKeepsTheOffsetItWasSetInAndIsTheSameMomentElsewhere() {
        let berlin = calendar("Europe/Berlin")
        let setAt = berlin.date(from: DateComponents(year: 2025, month: 6, day: 3, hour: 14))!
        let due = Due(moment: setAt, withTime: true, calendar: berlin)
        #expect(due.time == TimeOfDay(hour: 14, minute: 0, offsetMinutes: 120))

        let newYork = calendar("America/New_York")
        let shown = newYork.dateComponents([.day, .hour], from: due.moment(in: newYork))
        #expect((shown.day, shown.hour) == (3, 8))
    }
}
