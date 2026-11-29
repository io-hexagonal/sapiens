// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class CoverageWordingTests: XCTestCase {
    private struct Readings: Decodable {
        struct Reading: Decodable {
            let scenario: String
            let report: SessionReport
        }

        let readings: [Reading]
    }

    private func report(of scenario: String) throws -> SessionReport {
        let readings = try JSONDecoder().decode(Readings.self, from: SharedFixtures.wording("report-readings.json")).readings
        return try XCTUnwrap(readings.first { $0.scenario == scenario }?.report, scenario)
    }

    private func coverage(of scenario: String) throws -> String {
        CoverageWording(session: try report(of: scenario).session).inWords(locale: Locale(identifier: "en_GB"),
                                                                           timeZone: TimeZone(identifier: "Etc/UTC") ?? .gmt)
    }

    func testTheCoverageSaysFromWhenToWhenHowLongWasObservedAndThatItEndedOnSchedule() throws {
        XCTAssertEqual(try coverage(of: "timeline-merges-consecutive-seconds"),
                       "From 10:02 to 10:45 (UTC). 1m 15s observed. It ended on schedule.")
    }

    func testASessionTheCandidateEndedIsSaidToThemAsTheirs() throws {
        XCTAssertEqual(try coverage(of: "session-ended-by-the-candidate"), "From 10:02 to 10:02 (UTC). 20s observed. You ended it.")
    }

    func testATimeOverAnHourIsWrittenAsTheCoreWritesIt() throws {
        XCTAssertEqual(try coverage(of: "one-second-hidden-window"), "From 10:00 to 10:45 (UTC). 2h 00m observed. It ended on schedule.")
    }
}
