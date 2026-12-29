#if os(macOS)
    import Foundation
    import Testing

    @testable import penta

    /// The Gallery and a Drawing's controls. A Drawing's container decides its layout, so at an iPhone's size
    /// a Mac shows the phone's: its Action row and popovers (ADR-0013), where one tap switches and a Canvas
    /// touch only closes.
    @MainActor @Suite struct DrawingViewsTests {
        private static let portrait = CGSize(width: 393, height: 852)
        private static let landscape = CGSize(width: 852, height: 393)

        private func openDrawing(_ size: CGSize = portrait) throws -> AppHarness {
            try AppHarness(showing: .drawings, as: .drawing, size: size) { $0.drawingsWindow.createDrawing() }
        }

        /// A new Drawing with a rectangle, which drawing it leaves selected.
        private func openWithARectangleSelected(_ size: CGSize = portrait) async throws -> AppHarness {
            let app = try openDrawing(size)
            try await drawARectangle(in: app, size: size)
            _ = try await app.find("Actions")
            return app
        }

        private func drawARectangle(in app: AppHarness, size: CGSize) async throws {
            try await app.press("Rectangle")
            #expect(await eventually { app.screen.first("Rectangle")?.isSelected == true })
            try app.click(
                at: CGPoint(x: size.width * 0.4, y: size.height * 0.4),
                thenDragTo: CGPoint(x: size.width * 0.6, y: size.height * 0.6))
            #expect(await eventually { app.drawingsWindow.open?.editor.elementCount() == 1 })
        }

        /// Arms the rectangle Tool, whose style triggers need no Selection, and opens the Stroke popover.
        private func openStroke() async throws -> (app: AppHarness, tap: (String) throws -> Void) {
            let app = try openDrawing()
            try await app.press("Rectangle")
            let tap = try await triggers(in: app)
            try tap("Stroke")
            _ = try await app.find("Shades")
            return (app, tap)
        }

        /// Clicks an empty spot of the Canvas, clear of the popovers.
        private func touchCanvas(_ app: AppHarness) throws {
            try app.click(at: CGPoint(x: Self.portrait.width - 20, y: 40))
        }

        /// Clicks the Action row's trigger `name`. Not a press: an open popover is modal to VoiceOver, so the
        /// triggers' places are taken before.
        private func triggers(in app: AppHarness) async throws -> (String) throws -> Void {
            _ = try await app.find("Properties")
            let places = ["Stroke", "Properties"].reduce(into: [:]) {
                $0[$1] = app.screen.first(.text($1))?.frame
            }
            return { name in try app.click(at: try #require(places[name])) }
        }

        private func gone(_ text: String, in app: AppHarness) async -> Bool {
            await eventually { !app.shows(.text(text)) }
        }

        // MARK: The Font row

        @Test func theFontRowShowsAndSetsTheFontOfTheNextText() async throws {
            let app = try openDrawing(CGSize(width: 1100, height: 800))
            try await app.press("Text")
            #expect(try await app.find("Hand-drawn").isSelected)

            try await app.press("Code")

            #expect(await eventually { app.screen.first("Code")?.isSelected == true })
            #expect(app.drawingsWindow.open?.editor.properties().font == .code)
            #expect(app.screen.first("Hand-drawn")?.isSelected == false)
        }

        // MARK: The phone's Action row

        @Test func withAnElementSelectedTriggersSwitchInOneTapAndACanvasTouchKeepsTheSelection() async throws {
            let app = try await openWithARectangleSelected()
            let tap = try await triggers(in: app)
            try tap("Stroke")
            _ = try await app.find("Shades")
            try tap("Properties")
            _ = try await app.find("Opacity")
            #expect(await gone("Shades", in: app))

            // Without a popover, a click there clears the Selection.
            try touchCanvas(app)
            #expect(await gone("Opacity", in: app))
            _ = try await app.find("Actions")
            #expect(app.drawingsWindow.open?.editor.selection().count == 1, "the Element is still selected")
            try touchCanvas(app)
            #expect(await gone("Actions", in: app))
        }

        @Test func inLandscapeDeleteAndDuplicateSitOnTheRowAndLeaveTheActionsPopover() async throws {
            let app = try await openWithARectangleSelected(Self.landscape)
            func count(_ text: String) -> Int { app.screen.all.filter { $0.matches(.text(text)) }.count }
            #expect(count("Delete") == 1 && count("Duplicate") == 1)
            try await app.press("Actions")
            _ = try await app.find("Layers")
            let popover = try #require(app.screen.all.last { $0.shows("Layers") && $0.children.count > 1 })
            #expect(!popover.shows("Delete") && !popover.shows("Duplicate"), "on the row only")
        }

        @Test func tappingAnotherTriggerSwitchesPopoversInOneTap() async throws {
            let (app, tap) = try await openStroke()
            try tap("Properties")
            _ = try await app.find("Opacity")
            #expect(await gone("Shades", in: app))
        }

        @Test func aTapOnTheOpenTriggerClosesItAndACanvasTouchOnlyCloses() async throws {
            let (app, tap) = try await openStroke()
            try tap("Stroke")
            #expect(await gone("Shades", in: app))

            try tap("Properties")
            _ = try await app.find("Opacity")
            try touchCanvas(app)
            #expect(await gone("Opacity", in: app))
            #expect(await eventually { app.screen.first("Rectangle")?.isSelected == true }, "the Tool is unchanged")
            #expect(app.drawingsWindow.open?.editor.elementCount() == 0)
        }

        // MARK: The phone's Tool family picker

        private func openShapePicker() async throws -> AppHarness {
            let app = try openDrawing()
            try await app.press("Rectangle")
            #expect(await eventually { app.screen.first("Rectangle")?.isSelected == true })
            try await app.press("Rectangle")
            _ = try await app.find("Ellipse")
            return app
        }

        @Test func aTapOnTheCanvasOnlyClosesThePicker() async throws {
            let app = try await openShapePicker()
            try touchCanvas(app)
            #expect(await gone("Ellipse", in: app))
            #expect(await eventually { app.screen.first("Rectangle")?.isSelected == true }, "the Tool is unchanged")
        }

        @Test func choosingAToolClosesThePickerAndArmsIt() async throws {
            let app = try await openShapePicker()
            try await app.press("Ellipse")
            #expect(await gone("Diamond", in: app))
            #expect(await eventually { app.screen.first("Ellipse")?.isSelected == true })
        }

        // MARK: The large layout

        @Test func theZoomGroupResetsAndZoomsToFit() async throws {
            let size = CGSize(width: 1024, height: 768)
            let app = try openDrawing(size)
            try await drawARectangle(in: app, size: size)
            func zoom() -> String? { app.screen.first("Reset zoom")?.texts.last }
            for button in ["Reset zoom", "Zoom to fit"] as [AppHarness.Name] {
                let canvas = try #require(app.view(CanvasMetalView.self))
                canvas.send(MagnifyEvent(x: 500, y: 400, magnification: 1))
                #expect(await eventually { zoom() == "200%" })
                try await app.press(button)
                #expect(await eventually { zoom() == "100%" })
            }
        }

        // MARK: The Gallery

        @Test func aNewDrawingOpensTheCanvasIsListedOnceLeftAndOpensAgain() async throws {
            let app = try AppHarness(showing: .drawings)
            try await app.press(.id("new-drawing"))
            try await drawARectangle(in: app, size: CGSize(width: 1100, height: 800))
            #expect(await eventually { !app.shows(.id("new-drawing")) }, "the Gallery is gone")
            let name = try #require(app.drawingsWindow.open?.name)

            app.drawingsWindow.close()
            _ = try await app.find(.id("drawing-\(name)"))
            _ = try await app.find(.id("new-drawing"))

            try await app.press(.id("drawing-\(name)"))
            #expect(await eventually { app.shows("Rectangle") && !app.shows(.id("new-drawing")) })
            #expect(app.drawingsWindow.open?.editor.elementCount() == 1)
        }
    }
#endif
