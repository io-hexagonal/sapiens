// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class NetworkCollectorTests: XCTestCase {
    private typealias Reported = NetworkObserverRegistration.ReportedConnection

    private let pathOfTheProgramOfTheProcessStillRunning = "/Applications/Browser.app/Contents/MacOS/Browser"
    private let pidOfAProcessThatIsStillRunning: Int32 = 4_001
    private let pidOfAProcessThatHasExited: Int32 = 4_002
    private let pidOfAProcessWhosePathCannotBeRead: Int32 = 4_003

    private func collector() -> NetworkCollector {
        NetworkCollector(pathOfTheProgram: { [self] pid in pid == pidOfAProcessThatIsStillRunning ? pathOfTheProgramOfTheProcessStillRunning : "" },
                         nameInTheProcessTable: { [self] pid in pid == pidOfAProcessWhosePathCannotBeRead ? "Browser" : nil },
                         isTheFilterOn: { true })
    }

    func testConnectionsAreReportedOnlyWhileTheExtensionAnswersAndTheFilterIsOn() {
        XCTAssertTrue(NetworkCollector.areConnectionsReported(isRegisteredWithTheExtension: true, isTheFilterOn: true))
        XCTAssertFalse(NetworkCollector.areConnectionsReported(isRegisteredWithTheExtension: true, isTheFilterOn: false),
                       "an extension that answers while its filter is off is shown no connection, so none is in view")
        XCTAssertFalse(NetworkCollector.areConnectionsReported(isRegisteredWithTheExtension: false, isTheFilterOn: true))
    }

    func testACollectorThatHasNotStartedReceivesNoReports() {
        XCTAssertFalse(collector().isReceivingReports)
    }

    func testAConnectionIsCountedForTheAppItsProgramBelongsTo() {
        let collector = collector()
        collector.add(Reported(programPath: pathOfTheProgramOfTheProcessStillRunning, pid: 1, destination: "example.com"))
        collector.add(Reported(programPath: "", pid: pidOfAProcessThatIsStillRunning, destination: ""))
        let connections = collector.drainConnections()
        XCTAssertEqual(connections.byApp.keys.sorted(), ["Browser"], "an app has one name, whoever read its location")
        XCTAssertEqual(connections.byApp["Browser"]?.count, 2)
        XCTAssertEqual(connections.byApp["Browser"]?.destinations, ["example.com"])
        XCTAssertEqual(connections.ofProgramsThatCouldNotBeNamed, 0)
    }

    func testAConnectionOfAProcessWhosePathCannotBeReadIsNamedFromTheProcessTableAsItsWindowsAndProcessorTimeAre() {
        let collector = collector()
        collector.add(Reported(programPath: "", pid: pidOfAProcessWhosePathCannotBeRead, destination: "example.com"))
        let connections = collector.drainConnections()
        XCTAssertEqual(connections.byApp.keys.sorted(), ["Browser"])
        XCTAssertEqual(connections.byApp["Browser"]?.destinations, ["example.com"])
        XCTAssertEqual(connections.ofProgramsThatCouldNotBeNamed, 0)
    }

    func testAConnectionWhoseProgramCannotBeNamedIsCountedForNoAppAndNoAppIsInvented() {
        let collector = collector()
        collector.add(Reported(programPath: "", pid: pidOfAProcessThatHasExited, destination: "api.openai.com"))
        collector.add(Reported(programPath: "", pid: pidOfAProcessThatHasExited, destination: "example.com"))
        collector.add(Reported(programPath: "", pid: 0, destination: ""))
        let connections = collector.drainConnections()
        XCTAssertEqual(connections.byApp.count, 0, "no name is invented for a program that could not be named")
        XCTAssertEqual(connections.ofProgramsThatCouldNotBeNamed, 3)
    }

    func testDrainingStartsBothCountsAgain() {
        let collector = collector()
        collector.add(Reported(programPath: "", pid: pidOfAProcessThatHasExited, destination: ""))
        collector.add(Reported(programPath: pathOfTheProgramOfTheProcessStillRunning, pid: 1, destination: ""))
        _ = collector.drainConnections()
        let connections = collector.drainConnections()
        XCTAssertEqual(connections.byApp.count, 0)
        XCTAssertEqual(connections.ofProgramsThatCouldNotBeNamed, 0)
    }

    func testTheCoreStatesTheConnectionsCountedForNoAppWhileTheSessionRunsAndInTheReport() throws {
        let session = CoreSession(writtenBy: .example)
        try session.begin(invitation: .example(), startedAt: Date(timeIntervalSince1970: 0), isRehearsal: false)
        var snapshot = SecondSnapshot.quietWithTheNetworkInView()
        snapshot.connectionsOfProgramsThatCouldNotBeNamed = 2
        let evidence = try session.observe(snapshot, environment: .withNothingOutOfView())
        XCTAssertEqual(evidence.notCovered.map(\.what), ["Connections of programs that could not be named"])
        XCTAssertEqual(evidence.apps.count, 0)
        let report = try session.conclude(endedAt: Date(timeIntervalSince1970: 1), endedBy: .candidate).report
        XCTAssertTrue(report.notCovered.contains { $0.what == "Connections of programs that could not be named" }, "\(report.notCovered)")
    }
}
