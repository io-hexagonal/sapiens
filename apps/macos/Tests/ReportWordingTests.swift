// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class ReportWordingTests: XCTestCase {
    private struct Readings: Decodable {
        struct Place: Decodable, Equatable {
            let locale: String
            let timeZone: String
        }

        struct Reading: Decodable {
            let scenario: String
            let report: SessionReport
            let reading: Words
        }

        struct Words: Decodable, Equatable {
            struct App: Decodable, Equatable {
                let name: String
                let use: String
            }

            struct Lane: Decodable, Equatable {
                struct Stretch: Decodable, Equatable {
                    let startShare: Double
                    let widthShare: Double
                }

                let app: String
                let timeInFront: String
                let inWords: String
                let stretches: [Stretch]
            }

            let title: String
            let summary: String
            let coverage: String
            let hasNoFindings: Bool
            let appsWithAFinding: [App]
            let appsWithNothingFound: [App]
            let focusLanes: [Lane]
        }

        let readAt: Place
        let readings: [Reading]
    }

    private let britain = Locale(identifier: "en_GB")
    private let utcAsTheSiteNamesIt = TimeZone(identifier: "Etc/UTC") ?? .gmt

    private func words(of report: SessionReport) -> Readings.Words {
        let wording = ReportWording(report: report)
        let app = { (app: AppReport) in Readings.Words.App(name: app.name, use: ReportWording.use(of: app)) }
        return Readings.Words(
            title: wording.title,
            summary: wording.summary(locale: britain, timeZone: utcAsTheSiteNamesIt),
            coverage: wording.coverage(locale: britain, timeZone: utcAsTheSiteNamesIt),
            hasNoFindings: wording.hasNoFindings,
            appsWithAFinding: wording.appsWithAFinding.map(app),
            appsWithNothingFound: wording.appsWithNothingFound.map(app),
            focusLanes: wording.focusLanes.map { lane in
                Readings.Words.Lane(app: lane.app, timeInFront: lane.timeInFront, inWords: lane.inWords,
                                    stretches: lane.stretches.map { .init(startShare: $0.startShare, widthShare: $0.widthShare) })
            })
    }

    func testEveryReportTheCoreWroteIsReadInTheWordsTheSiteReadsItIn() throws {
        let readings = try JSONDecoder().decode(Readings.self, from: SharedFixtures.wording("report-readings.json"))
        XCTAssertEqual(readings.readAt, Readings.Place(locale: "en-GB", timeZone: "UTC"))
        XCTAssertGreaterThan(readings.readings.count, 3)
        for reading in readings.readings {
            XCTAssertEqual(words(of: reading.report), reading.reading, reading.scenario)
        }
    }

    func testTheAppsLeftOutOfTheListAreCountedInWords() {
        XCTAssertEqual(ReportWording.otherApps(1), "1 other app")
        XCTAssertEqual(ReportWording.otherApps(3), "3 other apps")
    }
}
