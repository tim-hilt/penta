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

    @Test func switchingTheTimeOnStartsAtNineOnItsDayOrTodayWithoutADate() {
        let berlin = calendar("Europe/Berlin")
        let now = berlin.date(from: DateComponents(year: 2025, month: 6, day: 3, hour: 15))!
        let nine = TimeOfDay(hour: 9, minute: 0, offsetMinutes: 120)
        let day = Day(year: 2025, month: 6, day: 10)

        #expect(Due.switchingTime(true, of: nil, now: now, calendar: berlin)?.date == Day(year: 2025, month: 6, day: 3))
        #expect(Due.switchingTime(true, of: nil, now: now, calendar: berlin)?.time == nine)
        #expect(
            Due.switchingTime(true, of: Due(date: day, time: nil), now: now, calendar: berlin)
                == Due(date: day, time: nine))
    }

    @Test func switchingTheTimeOffKeepsTheDate() {
        let berlin = calendar("Europe/Berlin")
        let day = Day(year: 2025, month: 6, day: 10)
        let timed = Due(date: day, time: TimeOfDay(hour: 14, minute: 30, offsetMinutes: 120))
        #expect(Due.switchingTime(false, of: timed, calendar: berlin) == Due(date: day, time: nil))
        #expect(Due.switchingTime(false, of: nil, calendar: berlin) == nil)
    }

    @Test func aQuickAddTimeTakesTheOffsetOfItsDayAcrossADaylightSavingChange() {
        let berlin = calendar("Europe/Berlin")
        // Friday 28 March 2025 in winter time (+01:00); Monday 31 March is in summer time (+02:00).
        let friday = berlin.date(from: DateComponents(year: 2025, month: 3, day: 28, hour: 10))!
        let quickAdd = TaskQuickAdd()
        quickAdd.replace(start: 0, end: 0, with: "Call mom mon 14:00 ")
        let due = quickAdd.due(at: friday, calendar: berlin)
        #expect(due?.date == Day(year: 2025, month: 3, day: 31))
        #expect(due?.time == TimeOfDay(hour: 14, minute: 0, offsetMinutes: 120))
    }
}

@Suite struct DueLabelTests {
    private let berlin: Calendar = {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(identifier: "Europe/Berlin")!
        calendar.locale = Locale(identifier: "en_GB")
        return calendar
    }()

    /// Tuesday 3 June 2025, 10:00 in Berlin.
    private var now: Date { berlin.date(from: DateComponents(year: 2025, month: 6, day: 3, hour: 10))! }

    private func label(_ day: Int, month: Int = 6, time: (Int, Int)? = nil) -> DueLabel {
        let day = Day(year: 2025, month: UInt8(month), day: UInt8(day))
        let time = time.map { TimeOfDay(hour: UInt8($0.0), minute: UInt8($0.1), offsetMinutes: 120) }
        return DueLabel(Due(date: day, time: time), now: now, calendar: berlin)
    }

    @Test func namesTodayAndTomorrow() {
        #expect(label(3).text == "Today")
        #expect(label(3).urgency == .today)
        #expect(label(4).text == "Tomorrow")
        #expect(label(4).urgency == .later)
    }

    @Test func namesTheWeekdayWithinTheWeekAndTheDateBeyond() {
        #expect(label(5).text == "Thursday")
        #expect(label(9).text == "Monday")
        #expect(label(10).text == "10 Jun")
        #expect(label(1, month: 7).text == "1 Jul")
    }

    @Test func aPastDayIsOverdueAndShowsItsDate() {
        #expect(label(2).text == "2 Jun")
        #expect(label(2).urgency == .overdue)
    }

    @Test func addsTheTimeInTheDevicesZone() {
        #expect(label(4, time: (14, 0)).text == "Tomorrow 14:00")
        // 23:30 in Berlin is already the next morning in Tokyo.
        var tokyo = berlin
        tokyo.timeZone = TimeZone(identifier: "Asia/Tokyo")!
        let due = Due(
            date: Day(year: 2025, month: 6, day: 3), time: TimeOfDay(hour: 23, minute: 30, offsetMinutes: 120))
        let shown = DueLabel(due, now: now, calendar: tokyo)
        #expect(shown.text == "Tomorrow 06:30")
    }

    @Test func aTimeAlreadyPassedTodayIsOverdue() {
        #expect(label(3, time: (9, 0)).urgency == .overdue)
        #expect(label(3, time: (11, 0)).urgency == .today)
    }

    @Test func voiceOverReadsTheMeaning() {
        #expect(label(4, time: (14, 0)).spoken == "Due tomorrow, 14:00")
        #expect(label(2).spoken == "Due 2 Jun, overdue")
        #expect(label(3).spoken == "Due today")
    }
}
