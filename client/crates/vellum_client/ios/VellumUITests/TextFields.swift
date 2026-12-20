import Vision
import XCTest

@available(iOS 16.4, *)
final class TextFields: XCTestCase {
    private struct MissingRenderedText: Error {
        let text: String
    }

    override func setUp() {
        super.setUp()
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
    }

    func testJoinCode() throws {
        let app = launch()
        app.open(URL(string: "vellum://j/424242")!)
        try tapText("424242", in: app)
        let field = try focusedField(in: app)
        XCTAssertEqual(field.value as? String, "424242")
        selectFirstWord(in: field)
        try rotateWithKeyboard(in: app, field: field)
        field.typeText("313131")
        XCTAssertEqual(field.value as? String, "313131")
        let done = app.keyboards.buttons["Done"]
        XCTAssertTrue(done.exists)
        done.tap()
        XCTAssertTrue(field.waitForNonExistence(timeout: 10), "Done dismissed the text view")
        // The smoke runner checks that the session rejected this malformed code locally.
    }

    func testReportDescription() throws {
        let app = launch()
        _ = try renderedText("Multiplayer", in: app)
        app.tap(withNumberOfTaps: 2, numberOfTouches: 2)
        _ = try renderedText("Drag to select", in: app)
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        let field = try focusedField(in: app)
        field.typeText("424242")
        XCTAssertEqual(field.value as? String, "424242")
        selectFirstWord(in: field)
        try rotateWithKeyboard(in: app, field: field)
        field.typeText("313131")
        XCTAssertEqual(field.value as? String, "313131")
        let returnKey = app.keyboards.buttons["Return"]
        XCTAssertTrue(returnKey.exists)
        returnKey.tap()
        field.typeText("505050")
        XCTAssertEqual(field.value as? String, "313131\n505050")
        XCTAssertTrue(app.keyboards.firstMatch.exists)
        app.terminate()
    }

    private func launch() -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-AppleLanguages", "(en-US)"]
        app.launchEnvironment["VELLUM_TEST_TEXT_ENTRY"] = "1"
        app.launchEnvironment["VELLUM_PROFILE"] = "ios-text-entry-smoke"
        app.launch()
        return app
    }

    private func focusedField(in app: XCUIApplication) throws -> XCUIElement {
        let field = app.textViews.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 20), "The native text view appeared")
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 20), "The keyboard appeared")
        XCTAssertTrue(field.isHittable, "The text view accepts touches above the keyboard")
        let probe = field.identifier.split(separator: "|")
        XCTAssertEqual(probe.count, 5)
        let requested = try XCTUnwrap(Double(probe[0]))
        let actual = try XCTUnwrap(Double(probe[1]))
        XCTAssertGreaterThan(requested, 0)
        XCTAssertEqual(actual, requested, accuracy: 0.01)
        XCTAssertEqual(probe[2], "244,242,250,255")
        let style = "UIKit font \(actual) pt, requested \(requested) pt, RGBA \(probe[2])"
        XCTContext.runActivity(named: style) { _ in }
        return field
    }

    private func selectFirstWord(in field: XCUIElement) {
        field.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: 10, dy: 10)).doubleTap()
    }

    private func rotateWithKeyboard(in app: XCUIApplication, field: XCUIElement) throws {
        let before = field.frame
        XCUIDevice.shared.orientation = .landscapeLeft
        let moved = XCTNSPredicateExpectation(predicate: NSPredicate { _, _ in
            app.frame.width > app.frame.height && field.exists && field.frame != before
        }, object: nil)
        XCTAssertEqual(XCTWaiter.wait(for: [moved], timeout: 10), .completed)
        XCTAssertTrue(app.keyboards.firstMatch.exists)
        let probe = field.identifier.split(separator: "|")
        XCTAssertEqual(probe.count, 5)
        XCTAssertEqual(probe[3], "6")
        XCTAssertEqual(probe[4], "true")
        let movement = "Moved from \(before) to \(field.frame) with six characters selected"
        XCTContext.runActivity(named: movement) { _ in }
    }

    private func tapText(_ text: String, in app: XCUIApplication) throws {
        let box = try renderedText(text, in: app)
        app.coordinate(withNormalizedOffset: CGVector(dx: box.midX, dy: 1 - box.midY)).tap()
    }

    // These labels are drawn into the Metal surface and have no XCTest element.
    private func renderedText(_ text: String, in app: XCUIApplication) throws -> CGRect {
        let deadline = Date().addingTimeInterval(15)
        repeat {
            let scan = VNRecognizeTextRequest()
            scan.recognitionLevel = .accurate
            let image = try XCTUnwrap(app.screenshot().image.cgImage)
            try VNImageRequestHandler(cgImage: image).perform([scan])
            if let match = scan.results?.first(where: {
                $0.topCandidates(1).first?.string.localizedCaseInsensitiveContains(text) == true
            }) {
                return match.boundingBox
            }
        } while Date() < deadline
        XCTFail("Could not locate \(text) on the rendered screen.")
        throw MissingRenderedText(text: text)
    }
}
