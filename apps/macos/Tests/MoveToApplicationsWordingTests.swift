// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class MoveToApplicationsWordingTests: XCTestCase {
    private typealias Wording = MoveToApplicationsWording

    private let downloads = URL(fileURLWithPath: "/Users/candidate/Downloads/Sapiens.app")
    private let applications = URL(fileURLWithPath: "/Applications/Sapiens.app")

    private func plan(replacing replaced: ApplicationsFolderCopy.Version?,
                      with source: ApplicationsFolderCopy.Version = .init(short: "0.1", build: "5")) -> ApplicationsFolderCopy.Plan {
        ApplicationsFolderCopy.Plan(source: downloads, destination: applications, sourceVersion: source, replacedVersion: replaced)
    }

    func testBeforeMovingItSaysWhyAndOffersTheMove() {
        let wording = Wording(progress: .notStarted, isInAReadOnlyPlace: false)
        XCTAssertEqual(wording.sentence, "macOS runs the network observer only for an app in the Applications folder.")
        XCTAssertEqual(wording.state, .offer("Move to Applications", .move))
        XCTAssertEqual(wording.details, [])
    }

    func testFromADiskImageItSaysToUseTheCopyInApplicationsFromThenOn() {
        XCTAssertEqual(Wording(progress: .notStarted, isInAReadOnlyPlace: true).sentence,
                       "macOS runs the network observer only for an app in the Applications folder. "
                           + "Sapiens is running from a disk image or a read-only copy. Once it is moved, use the copy in Applications from now on.")
    }

    func testWhileMovingTheOfferIsReplacedByWhatIsHappening() {
        XCTAssertEqual(Wording(progress: .moving, isInAReadOnlyPlace: false).state, .said("Moving…"))
    }

    func testARefusedCopySaysSoAndOffersToDragItInFinder() {
        let wording = Wording(progress: .failed(.notPermitted(reason: "NSCocoaErrorDomain 513")), isInAReadOnlyPlace: false)
        XCTAssertEqual(wording.sentence,
                       "macOS did not let Sapiens copy itself into Applications. In Finder, drag Sapiens into the Applications folder.")
        XCTAssertEqual(wording.state, .offer("Show in Finder", .showInFinder))
        XCTAssertEqual(wording.details, ["NSCocoaErrorDomain 513"])
    }

    func testAnyOtherFailedCopySaysSoAndOffersTheSameWayOut() {
        let wording = Wording(progress: .failed(.notCopied(reason: "NSCocoaErrorDomain 4")), isInAReadOnlyPlace: false)
        XCTAssertEqual(wording.sentence, "Sapiens could not be copied into Applications. In Finder, drag Sapiens into the Applications folder.")
        XCTAssertEqual(wording.state, .offer("Show in Finder", .showInFinder))
    }

    func testACopyThatCouldNotBeOpenedAsksToQuitThisOne() {
        let wording = Wording(progress: .movedButNotReopened, isInAReadOnlyPlace: false)
        XCTAssertEqual(wording.sentence, "Sapiens is now in Applications. Quit this copy, then open Sapiens from Applications.")
        XCTAssertEqual(wording.state, .offer("Quit Sapiens", .quit))
    }

    func testTheReplacementNamesBothVersions() {
        XCTAssertEqual(Wording.whatIsReplaced(by: plan(replacing: .init(short: "0.1", build: "4"))),
                       "Applications already has Sapiens 0.1 (4). This copy, 0.1 (5), will take its place.")
    }

    func testAReplacementWhoseVersionIsUnknownIsStillNamed() {
        XCTAssertEqual(Wording.whatIsReplaced(by: plan(replacing: .init(short: nil, build: nil))),
                       "Applications already has a copy of Sapiens. This copy will take its place.")
    }

    func testEverySentenceItMayShowIsListedSoARowCanReserveItsHeight() {
        let progresses: [MoveToApplications.Progress] = [.notStarted, .moving, .failed(.notPermitted(reason: "")),
                                                         .failed(.notCopied(reason: "")), .movedButNotReopened]
        for progress in progresses {
            for isInAReadOnlyPlace in [false, true] {
                XCTAssertTrue(Wording.everySentence.contains(Wording(progress: progress, isInAReadOnlyPlace: isInAReadOnlyPlace).sentence))
            }
        }
    }
}
