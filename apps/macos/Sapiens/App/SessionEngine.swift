// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation

@Observable
final class SessionEngine {
    enum Failure: Equatable {
        case sessionNotBegun(reason: String)
        case rehearsalNotBegun(reason: String)
        case sessionEndedWithoutReport(reason: String)
        case rehearsalEndedWithoutReport(reason: String)
        case reportNotSaved(reason: String)

        var reason: String {
            switch self {
            case .sessionNotBegun(let reason), .rehearsalNotBegun(let reason), .sessionEndedWithoutReport(let reason),
                 .rehearsalEndedWithoutReport(let reason), .reportNotSaved(let reason): reason
            }
        }
    }

    private static let levelOfARehearsalWithNoInvitation = ObservationLevel.standard
    private static let titleOfARehearsalWithNoInvitation = "Rehearsal"
    private static let secondsInAMinute: TimeInterval = 60
    private static let secondsBetweenLooksAtTheSchedule: TimeInterval = 1
    private static let lengthOfTheDateInATimestamp = "2026-12-04".count

    private(set) var state = SessionState.noInvitation
    private(set) var failure: Failure?
    private(set) var linkSetAside: URL?
    private var fileOfTheLastReport: URL?
    @ObservationIgnored private var sealedReportOfTheLastSession: SealedReport?
    @ObservationIgnored var whenASessionEndsOnSchedule: () -> Void = {}

    @ObservationIgnored private let session: CoreSession
    @ObservationIgnored private let observation: SessionObservation
    @ObservationIgnored private let networkCollection: Collector
    @ObservationIgnored private let reports: ReportFiles
    @ObservationIgnored private let heldInvitation: HeldInvitation
    @ObservationIgnored private let now: () -> Date
    @ObservationIgnored private var scheduleTimer: Timer?
    @ObservationIgnored private var terminationObserver: NSObjectProtocol?

    init(session: CoreSession, observation: SessionObservation, networkCollection: Collector, reports: ReportFiles,
         heldInvitation: HeldInvitation, now: @escaping () -> Date = Date.init) {
        self.session = session
        self.observation = observation
        self.networkCollection = networkCollection
        self.reports = reports
        self.heldInvitation = heldInvitation
        self.now = now
        if let held = heldInvitation.read() { state = .gettingReady(held) }
        terminationObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification, object: nil, queue: .main
        ) { [weak self] _ in
            self?.endSession()
        }
    }

    deinit {
        scheduleTimer?.invalidate()
        terminationObserver.map(NotificationCenter.default.removeObserver)
    }

    var isSessionRunning: Bool {
        state.isObserving
    }

    private var isRehearsing: Bool {
        if case .rehearsing = state { true } else { false }
    }

    var momentTheMinutesRunOut: Date? {
        guard case .inSession(let invitation, let startedAt) = state else { return nil }
        return Self.momentTheMinutesRunOut(of: invitation, startedAt: startedAt)
    }

    static func momentTheMinutesRunOut(of invitation: Invitation, startedAt: Date) -> Date {
        startedAt.addingTimeInterval(TimeInterval(invitation.minutes) * secondsInAMinute)
    }

    var reportFile: URL? {
        guard case .finished = state else { return nil }
        return fileOfTheLastReport
    }

    var nameOfTheReportFile: String? {
        guard case .finished(let concluded) = state else { return nil }
        return ReportFiles.fileName(title: Self.title(of: concluded.report), date: Self.date(of: concluded.report),
                                    isRehearsal: concluded.report.session.isRehearsal)
    }

    func receive(link: URL) {
        guard state.takesALink else {
            linkSetAside = link
            return
        }
        do {
            let invitation = try Invitation(link: link.absoluteString)
            try? state.receive(invitation)
        } catch let refusal as LinkRefusal {
            try? state.refuseLink(refusal)
        } catch {
            try? state.refuseLink(LinkRefusal(reason: .unreadable, problems: [Self.reason(of: error)]))
        }
        failure = nil
    }

    func dismissRefusedLink() {
        try? state.dismissRefusedLink()
    }

    func agree() {
        guard (try? state.agree()) != nil, let invitation = state.invitation else { return }
        heldInvitation.hold(invitation)
    }

    func backToInvitation() {
        try? state.backToInvitation()
    }

    func decline() {
        guard (try? state.decline()) != nil else { return }
        heldInvitation.release()
    }

    func dismissFailure() {
        failure = nil
    }

    func beginSession() {
        let startedAt = now()
        begin(at: startedAt, isRehearsal: false) { try $0.beginSession(at: startedAt) }
    }

#if DEBUG
    func beginRehearsal() {
        let startedAt = now()
        begin(at: startedAt, isRehearsal: true) { try $0.beginRehearsal(at: startedAt) }
    }
#endif

    func endSession() {
        end(by: .candidate)
    }

    func endSessionIfItsMinutesHaveRunOut() {
        guard let momentTheMinutesRunOut else { return }
        if now() >= momentTheMinutesRunOut { end(by: .schedule) }
    }

    func leaveReport() {
        guard (try? state.leaveReport()) != nil else { return }
        failure = nil
        forgetTheLastReport()
        if let link = linkSetAside {
            linkSetAside = nil
            receive(link: link)
        }
    }

    func saveReportAgain() {
        guard case .finished(let concluded) = state else { return }
        save(concluded)
    }

    func reportFileSavedAgainIfItIsGone() -> URL? {
        guard case .finished(let concluded) = state, let file = fileOfTheLastReport else { return nil }
        if !reports.holds(file) { save(concluded) }
        return failure == nil ? fileOfTheLastReport : nil
    }

    func saveReport(to file: URL) {
        guard case .finished(let concluded) = state else { return }
        do {
            try reports.write(whatIsSaved(of: concluded), to: file)
            fileOfTheLastReport = file
            failure = nil
        } catch {
            failure = .reportNotSaved(reason: Self.reason(of: error))
        }
    }

    private func begin(at startedAt: Date, isRehearsal: Bool, by transition: (inout SessionState) throws -> Void) {
        var begun = state
        guard (try? transition(&begun)) != nil else { return }
        failure = nil
        forgetTheLastReport()
        do {
            try session.begin(invitation: begun.invitation, startedAt: startedAt, isRehearsal: isRehearsal)
        } catch {
            failure = isRehearsal ? .rehearsalNotBegun(reason: Self.reason(of: error)) : .sessionNotBegun(reason: Self.reason(of: error))
            return
        }
        observation.start()
        let level = begun.invitation?.level ?? Self.levelOfARehearsalWithNoInvitation
        if level == .full { networkCollection.start() }
        state = begun
        if !isRehearsal { lookAtTheScheduleEverySecond() }
    }

    private func lookAtTheScheduleEverySecond() {
        scheduleTimer = Timer.repeating(every: Self.secondsBetweenLooksAtTheSchedule) { [weak self] in
            self?.endSessionIfItsMinutesHaveRunOut()
        }
    }

    private func end(by endedBy: EndedBy) {
        guard isSessionRunning else { return }
        let wasARehearsal = isRehearsing
        scheduleTimer?.invalidate()
        scheduleTimer = nil
        failure = nil
        let conclusion = Result { try concludeAnsweringQuestionsAboutOrigins(endedBy: endedBy) }
        networkCollection.stop()
        observation.stop()
        switch conclusion {
        case .success(let concluded):
            try? state.finish(with: concluded)
            if !concluded.report.session.isRehearsal { heldInvitation.release() }
            save(concluded)
        case .failure(let error):
            try? state.endWithoutReport()
            failure = wasARehearsal ? .rehearsalEndedWithoutReport(reason: Self.reason(of: error))
                : .sessionEndedWithoutReport(reason: Self.reason(of: error))
        }
        if endedBy == .schedule { whenASessionEndsOnSchedule() }
    }

    private func concludeAnsweringQuestionsAboutOrigins(endedBy: EndedBy) throws -> CoreSession.ConcludedSession {
        let endedAt = now()
        do {
            return try session.conclude(endedAt: endedAt, endedBy: endedBy)
        } catch let refusal {
            guard let questions = try? session.learn([:]), !questions.originsWanted.isEmpty else { throw refusal }
            _ = try session.learnOrigins(wantedIn: questions, from: observation.origin(of:))
            return try session.conclude(endedAt: endedAt, endedBy: endedBy)
        }
    }

    private func save(_ concluded: CoreSession.ConcludedSession) {
        let report = concluded.report
        do {
            fileOfTheLastReport = try reports.write(whatIsSaved(of: concluded), title: Self.title(of: report),
                                                    date: Self.date(of: report), isRehearsal: report.session.isRehearsal)
            failure = nil
        } catch {
            failure = .reportNotSaved(reason: Self.reason(of: error))
        }
    }

    private func whatIsSaved(of concluded: CoreSession.ConcludedSession) throws -> Data {
        if concluded.report.session.isRehearsal { return concluded.reportAsTheCoreWroteIt }
        if let sealedReportOfTheLastSession { return sealedReportOfTheLastSession.bytes }
        guard let invitation = concluded.report.invitation else { throw SealedReport.Failure.noInvitationToSealUnder }
        let sealed = try SealedReport(sealing: concluded.reportAsTheCoreWroteIt, under: invitation)
        sealedReportOfTheLastSession = sealed
        return sealed.bytes
    }

    private func forgetTheLastReport() {
        fileOfTheLastReport = nil
        sealedReportOfTheLastSession = nil
    }

    private static func title(of report: SessionReport) -> String {
        report.invitation?.title ?? titleOfARehearsalWithNoInvitation
    }

    private static func date(of report: SessionReport) -> String {
        String(report.session.startedAt.prefix(lengthOfTheDateInATimestamp))
    }

    private static func reason(of error: Error) -> String {
        switch error {
        case CoreCall.Failure.refused(let reason): reason
        case let failure as CoreCall.Failure: failure.description
        default: error.localizedDescription
        }
    }
}
