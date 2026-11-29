// SPDX-License-Identifier: AGPL-3.0-only
#if DEBUG
import SwiftUI

enum PreviewFixtures {
    private final class ObservationThatObservesNothing: SessionObservation {
        func start() {}
        func stop() {}
        func origin(of app: String) -> Origin { Origin() }
    }

    private final class CollectorThatCollectsNothing: Collector {
        func start() {}
        func stop() {}
    }

    private struct RemovalThatRemovesNothing: RemovingFromTheMac {
        func removeTheNetworkObserver(then whenDone: @escaping (_ failure: String?) -> Void) {}
        func moveTheAppToTheBin(then whenDone: @escaping (_ failure: String?) -> Void) {}
        func quit() {}
    }

    static let repositoryRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static let invitation: Invitation = decoded(Invitation.self, from: "core/fixtures/formats/invitation.json")

    static let companyLogo: String = {
        let image = (try? Data(contentsOf: repositoryRoot.appendingPathComponent("site/assets/sample-company-logo.webp"))) ?? Data()
        return "data:image/webp;base64,\(image.base64EncodedString())"
    }()

    static func invitation(level: ObservationLevel = .standard, policy: Policy = .notAllowed, hasALogo: Bool = true) -> Invitation {
        Invitation(version: invitation.version, id: invitation.id, company: invitation.company, logo: hasALogo ? companyLogo : nil,
                   interviewer: invitation.interviewer, interviewerEmail: invitation.interviewerEmail, title: invitation.title,
                   startsAt: invitation.startsAt, minutes: invitation.minutes, policy: policy, level: level,
                   reportKey: invitation.reportKey)
    }

    static let writerOfReports = ReportWriter(version: "0.1", build: "1")

    static let startedAt = invitation.startsAtDate ?? Date(timeIntervalSince1970: 0)
    static let endsAt = SessionEngine.momentTheMinutesRunOut(of: invitation, startedAt: startedAt)

    static let refusals: [LinkRefusal] = [
        LinkRefusal(reason: .missing, problems: ["the link is not an invitation link"]),
        LinkRefusal(reason: .unreadable, problems: ["the invitation in the link is not base64url without padding"]),
        LinkRefusal(reason: .unknownVersion, problems: ["version 2 is not known"]),
        LinkRefusal(reason: .invalid, problems: ["the invitation in the link is not valid: minutes must be 5 to 480 at line 1 column 214"]),
    ]

    static let rehearsalEndedWithoutReport = SessionEngine.Failure.rehearsalEndedWithoutReport(
        reason: "The evidence rules refused the request: no session was begun")
    static let sessionNotBegun = SessionEngine.Failure.sessionNotBegun(reason: "The evidence rules refused the request: a session needs an invitation")
    static let reportNotSaved = SessionEngine.Failure.reportNotSaved(reason: "You don't have permission to save the file in the folder Reports.")

    static func concluded(under invitation: Invitation?, isRehearsal: Bool) -> CoreSession.ConcludedSession? {
        let session = CoreSession(writtenBy: PreviewFixtures.writerOfReports)
        guard (try? session.begin(invitation: invitation, startedAt: startedAt, isRehearsal: isRehearsal)) != nil else { return nil }
        return try? session.conclude(endedAt: endsAt, endedBy: .schedule)
    }

    static let reportFile = URL(fileURLWithPath: "/Users/candidate/Library/Application Support/Sapiens/Reports")
        .appendingPathComponent(ReportFiles.fileName(title: invitation.title, date: String(invitation.startsAt.prefix(10)),
                                                     isRehearsal: false))

    static let readiness = ReadinessFacts()

    static let reports = ReportFiles(directory: FileManager.default.temporaryDirectory)

    static let removal = Removal(reports: reports,
                                 applicationFolder: FileManager.default.temporaryDirectory.appendingPathComponent("Sapiens removed in a preview"),
                                 networkObserver: { .on },
                                 mac: RemovalThatRemovesNothing())

    static let move = MoveToApplications(copy: ApplicationsFolderCopy(applicationsFolder: FileManager.default.temporaryDirectory),
                                         app: FileManager.default.temporaryDirectory.appendingPathComponent("Sapiens moved in a preview.app"),
                                         name: "Sapiens moved in a preview", reopen: { _ in false }, quit: {})

    static let engine = SessionEngine(session: CoreSession(writtenBy: PreviewFixtures.writerOfReports), observation: ObservationThatObservesNothing(),
                                      networkCollection: CollectorThatCollectsNothing(), reports: reports,
                                      heldInvitation: HeldInvitation(folder: reports.directory))

    private static func decoded<Value: Decodable>(_ type: Value.Type, from path: String) -> Value {
        do {
            return try JSONDecoder().decode(type, from: Data(contentsOf: repositoryRoot.appendingPathComponent(path)))
        } catch {
            fatalError("The fixture \(path) could not be read: \(error)")
        }
    }
}

extension View {
    func withThePreviewsObjects() -> some View {
        environment(\.glassIsDrawnByTheView, true)
            .environment(PreviewFixtures.engine)
            .environment(SessionEndQuestion(engine: PreviewFixtures.engine))
            .environment(Readiness())
            .environment(AppActions(reports: PreviewFixtures.reports))
            .environment(PreviewFixtures.removal)
            .environment(PreviewFixtures.move)
            .preferredColorScheme(.dark)
    }
}

struct OnGlass<Content: View>: View {
    var depth = GlassDepth.glass
    @ViewBuilder let content: Content

    var body: some View {
        content
            .padding(Spacing.windowSides)
            .background { WindowGlass(depth: depth) }
            .environment(\.glassIsDrawnByTheView, true)
            .preferredColorScheme(.dark)
    }
}
#endif
