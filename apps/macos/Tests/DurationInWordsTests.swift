// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class DurationInWordsTests: XCTestCase {
    private struct Durations: Decodable {
        struct Duration: Decodable {
            let seconds: Int
            let inWords: String
        }

        let durations: [Duration]
    }

    func testEveryDurationIsWrittenAsTheCoreAndTheSiteWriteIt() throws {
        let durations = try JSONDecoder().decode(Durations.self, from: SharedFixtures.wording("durations.json")).durations
        XCTAssertFalse(durations.isEmpty)
        for duration in durations {
            XCTAssertEqual(DurationInWords.of(seconds: duration.seconds), duration.inWords, "\(duration.seconds) seconds")
        }
    }

    func testAMomentIntoTheSessionIsWrittenAsTheSiteWritesIt() {
        XCTAssertEqual(DurationInWords.offsetFromStart(seconds: 0), "0:00")
        XCTAssertEqual(DurationInWords.offsetFromStart(seconds: 75), "1:15")
        XCTAssertEqual(DurationInWords.offsetFromStart(seconds: 7206), "2:00:06")
    }
}
