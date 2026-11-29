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
}
