#if os(macOS)
    import Foundation
    import Testing

    @testable import penta

    /// The Tasks Context's views: that its rows, sheets and menus are wired to the models.
    @MainActor @Suite struct TasksViewsTests {
        /// The sheet of the sample Task `title`, opened from its row.
        private func openSheet(of title: String) async throws -> AppHarness {
            let app = try AppHarness(showing: .tasks)
            try await click(title, in: app)
            return app
        }

        private func click(_ title: String, in app: AppHarness) async throws {
            try await app.click { app.row(title) }
            _ = try await app.find(.id("task-title"))
            #expect(self.title(in: app) == title)
        }

        /// The Title in the sheet's form on top.
        private func title(in app: AppHarness) -> String? { app.screen.first(.id("task-title"))?.texts.last }

        /// As the CLI does.
        @Test func aTaskWrittenIntoTheFolderWhileTheAppIsOpenAppears() async throws {
            let app = try AppHarness(showing: .tasks)
            #expect(await eventually { app.row("Book the dentist") != nil })
            let file = """
                ---
                id: ab2cd3ef4gh5
                title: Written by the CLI
                priority: 4
                state: active
                updated: 2026-01-01T00:00:00Z
                ---
                """
            let temporary = app.tasksFolder.appending(path: ".written")
            try file.write(to: temporary, atomically: false, encoding: .utf8)
            try FileManager.default.moveItem(at: temporary, to: app.tasksFolder.appending(path: "ab2cd3ef4gh5.md"))

            #expect(await eventually { app.row("Written by the CLI") != nil })
        }

        @Test func aRowShowsItsDueDate() async throws {
            let app = try AppHarness(showing: .tasks)
            _ = try await app.find("Due today")
            // The sample Tasks are due yesterday, today and in three days.
            #expect(app.screen.all.filter { $0.matches(.id("task-due-text")) }.count == 3)
            #expect(app.row("Book the dentist")?.shows("Due today") == true)
        }

        // MARK: Filters

        @Test func creatingAFilterFromTheToolbarPlusLandsOnIt() async throws {
            let app = try AppHarness(showing: .tasks) { $0.tasksWindow.list = .filters }
            try await app.press(.id("add-filter"))
            try await app.type("Everything", into: .id("filter-title"))
            try await app.type("*", into: .id("filter-query"))
            #expect(await eventually { app.screen.first("Add")?.isEnabled == true })
            try await app.press("Add")
            #expect(await eventually { app.front === app.window && app.window.title == "Everything" })
            #expect(app.row("Book the dentist") != nil)
        }

        /// As on an iPhone, where a Filter is pushed on the Filters list.
        @Test func aFilterIsPushedOnTheFiltersListAndBackLeavesIt() async throws {
            let app = try AppHarness(showing: .tasks, as: .phone(.tasks), size: CGSize(width: 500, height: 800)) {
                $0.tasksWindow.list = .filters
            }
            try await app.press(.starting("Backlog, @backlog"))
            #expect(await eventually { app.row("Learn Rust") != nil })
            #expect(app.row("Book the dentist") == nil)

            try await click("Learn Rust", in: app)  // its sheet shows over the pushed Filter
            try await app.press("Done")
            #expect(await eventually { app.front === app.window })
            try await app.press("Back")
            #expect(await eventually { app.row("Learn Rust") == nil && app.shows(.id("add-filter")) })
        }

        @Test func headingsShowEvenForAnEmptyGroup() async throws {
            let app = try groupedFilter()
            _ = try await app.find(.id("group-home"))
            #expect(app.shows(.id("group-backlog")), "empty: the Query leaves it out")
            #expect(app.row("Book the dentist") != nil && app.row("Learn Rust") == nil)
        }

        @Test func aRowShowsTheTagsPickedInItsSheetAfterMovingGroups() async throws {
            let app = try groupedFilter()
            try await click("Book the dentist", in: app)
            try await app.press(.id("task-tags"))
            try await app.press("home")
            #expect(await eventually { app.screen.first("home")?.isSelected == true })
            try await app.press("Done")
            #expect(await eventually { app.shows(.id("task-title")) })
            try await app.press("Done", last: true)
            #expect(await eventually { app.row("Book the dentist")?.shows("home") == true })
            #expect(
                app.tasksWindow.groups.first { $0.tag == "home" }?.tasks.map(\.title).contains("Book the dentist")
                    == true)
        }

        private func groupedFilter() throws -> AppHarness {
            try AppHarness(showing: .tasks) {
                #expect($0.tasksWindow.addFilter(title: "Projects", query: "!@backlog", groupBy: "@home @backlog"))
            }
        }

        // MARK: A row's context menu

        @Test func aPriorityIsSetFromARowsContextMenu() async throws {
            let app = try AppHarness(showing: .tasks)
            #expect(await eventually { app.row("Book the dentist") != nil })
            try app.contextMenu(of: try #require(app.row("Book the dentist"))).pick("P1")
            try await click("Book the dentist", in: app)
            #expect(app.screen.first(.id("task-priority"))?.shows("P1") == true)
        }

        @Test func aTagIsToggledFromARowsContextMenu() async throws {
            let app = try await tagPicker(of: "Book the dentist")
            #expect(!app.shows("Done"), "the first pick closes it")
            try await app.press("home")
            #expect(await eventually { app.front === app.window })
            #expect(await eventually { app.row("Book the dentist")?.shows("home") == true })
        }

        @Test func aTagCreatedInTheQuickPickerIsAdded() async throws {
            let app = try await tagPicker(of: "Book the dentist")
            try await app.search("errand")
            try await app.press("Create Tag 'errand'")
            #expect(await eventually { app.front === app.window })
            #expect(await eventually { app.row("Book the dentist")?.shows("errand") == true })
        }

        /// The quick Tag picker of the row `title`.
        private func tagPicker(of title: String) async throws -> AppHarness {
            let app = try AppHarness(showing: .tasks)
            #expect(await eventually { app.row(title) != nil })
            try app.contextMenu(of: try #require(app.row(title))).pick("Tags…")
            _ = try await app.find("Cancel")
            return app
        }

        // MARK: A Task's sheet

        @Test func aBlockerOpensOnTopAndBackReturns() async throws {
            let app = try await openSheet(of: "Book the dentist")
            try await app.pick("Reply to Anna's email", from: .id("task-add-blocker"))
            try await app.press("Reply to Anna's email")
            #expect(await eventually { title(in: app) == "Reply to Anna's email" })
            let blocked = app.tasksWindow.editing.first.flatMap(app.tasksWindow.task(id:))
            #expect(blocked?.blockedBy.map(\.title) == ["Reply to Anna's email"], "saved")

            try await app.press("Back")
            #expect(await eventually { title(in: app) == "Book the dentist" })
        }

        @Test func aSubtaskIsAddedFromTheSubtasksSection() async throws {
            let app = try await openSheet(of: "Book the dentist")
            try await app.press(.id("add-subtask"))
            try await app.type("Call\n", into: .id("subtask-title"))
            _ = try await app.find("Call")
            #expect(app.shows(.id("subtask-title")), "the field stays for the next Subtask")
            #expect(app.tasksWindow.subtasks(of: app.tasksWindow.editing[0]).map(\.title) == ["Call"])
        }

        @Test func theSheetsCircleClosesTheTaskAndTheToastRevertsIt() async throws {
            let app = try await openSheet(of: "Book the dentist")
            try await app.press(.id("task-done"))
            #expect(await eventually { app.front === app.window && app.row("Book the dentist") == nil })
            try await app.press("Revert")
            #expect(await eventually { app.row("Book the dentist") != nil })
        }

        @Test func aDueDateAndTimeAreAddedAndCleared() async throws {
            let app = try await openSheet(of: "Book the dentist")
            func isOn(_ id: String) -> Bool { app.screen.first(.id(id))?.isOn ?? false }
            let (date, time) = ("task-due-toggle", "task-due-time-toggle")

            // The sample is due today: clear it first.
            #expect(isOn(date))
            try await app.press(.id(date))
            #expect(await eventually { !isOn(date) })
            try await app.press(.id(date))
            _ = try await app.find(.id("task-due-date"))
            #expect(!app.shows(.id("task-due-time")))

            try await app.press(.id(time))
            _ = try await app.find(.id("task-due-time"))

            // Clearing the date takes the time with it.
            try await app.press(.id(date))
            #expect(await eventually { !isOn(time) && !app.shows(.id("task-due-time")) })
        }

        @Test func tagsArePickedInTheirOwnSheet() async throws {
            let app = try await openSheet(of: "Book the dentist")
            try await app.press(.id("task-tags"))
            try await app.search("ho")
            #expect(await eventually { !app.shows("backlog") }, "only what matches")
            try await app.press("home")
            try await app.press("Done")
            #expect(await eventually { app.shows(.id("task-title")) })
            #expect(await eventually { app.screen.first(.id("task-tags"))?.texts == ["health, home"] })
        }
    }

    /// The Tags page and the Accent Color in Settings.
    @MainActor @Suite struct SettingsViewsTests {
        private static let size = CGSize(width: 460, height: 460)

        @Test func aTapOffersTheTagsActions() async throws {
            let app = try AppHarness(showing: .tasks, as: .settings, size: Self.size)
            try await app.press(.id("manage-tags"))
            try await app.press(.starting("home, "))
            _ = try await app.find("Change Color…")
            #expect(app.shows("Reset to 0") && !app.shows("Delete"))
        }

        @Test func resetIsOfferedForAPickedAccentColorOnly() async throws {
            UserDefaults.look.set("#d6336c", forKey: AccentColor.key)
            defer { UserDefaults.look.removeObject(forKey: AccentColor.key) }
            let app = try AppHarness(showing: .tasks, as: .settings, size: Self.size)
            try await app.press(.id("accent-color-reset"))
            #expect(await eventually { !app.shows(.id("accent-color-reset")) })
        }
    }
#endif
