// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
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

    private static let secondsBetweenLooksAtTheSchedule: TimeInterval = 1
    private static let replyToBeginWithNoEndForASession = "the reply to begin gave a session no moment its minutes run out"

    private(set) var state = SessionState.noInvitation
    private(set) var failure: Failure?
    private(set) var linkSetAside: URL?
    @ObservationIgnored var whenASessionEndsOnSchedule: () -> Void = {}

    @ObservationIgnored private let session: CoreSession
    @ObservationIgnored private let observation: SessionObservation
    @ObservationIgnored private let reports: ReportFiles
    @ObservationIgnored private let heldInvitation: HeldInvitation
    @ObservationIgnored private let now: () -> Date
    @ObservationIgnored private let secondsOnAClockThatIsNeverSetBack: () -> TimeInterval
    @ObservationIgnored private var secondsOnThatClockWhenItBegan: TimeInterval = 0
    @ObservationIgnored private var scheduleTimer: Timer?

    init(session: CoreSession, observation: SessionObservation, reports: ReportFiles, heldInvitation: HeldInvitation,
         now: @escaping () -> Date = Date.init,
         secondsOnAClockThatIsNeverSetBack: @escaping () -> TimeInterval = ClockThatIsNeverSetBack.secondsCountedWhileTheMacSleepsToo) {
        self.session = session
        self.observation = observation
        self.reports = reports
        self.heldInvitation = heldInvitation
        self.now = now
        self.secondsOnAClockThatIsNeverSetBack = secondsOnAClockThatIsNeverSetBack
        if let held = heldInvitation.read() {
            do {
                try held.refuseAReportKeyThatIsNoPointOnTheCurve()
                state = .gettingReady(held)
                if let startedAt = heldInvitation.momentASessionStillUnderwayStarted() {
                    failure = .sessionEndedWithoutReport(reason: FailureWording.reasonOfASessionCutOff(startedAt: startedAt))
                }
            } catch {
                heldInvitation.release()
            }
        }
        heldInvitation.forgetTheSessionUnderway()
    }

    deinit {
        scheduleTimer?.invalidate()
    }

    var isSessionRunning: Bool {
        state.isObserving
    }

    private var isRehearsing: Bool {
        if case .rehearsing = state { true } else { false }
    }

    var momentTheMinutesRunOut: Date? {
        guard case .inSession(_, _, let endsAt) = state else { return nil }
        return endsAt
    }

    private var finishedReport: FinishedReport? {
        guard case .finished(let report) = state else { return nil }
        return report
    }

    var holdsTheReportOfASessionThatIsNotSaved: Bool {
        guard let finishedReport, case .reportNotSaved = failure else { return false }
        return !finishedReport.isOfARehearsal
    }

#if DEBUG
    var reportAsTheCoreWroteIt: Data? {
        finishedReport?.concluded.reportAsTheCoreWroteIt
    }
#endif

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

    func questionBeforeBeginningASession(networkObserver: NetworkObserverState) -> SessionStartQuestion? {
        guard case .gettingReady(let invitation) = state else { return nil }
        let now = now()
        return ReasonToAskBeforeStarting.aSession(of: invitation, at: now, networkObserver: networkObserver)
            .map { SessionStartQuestion(asking: $0, in: SessionStartWording(invitation: invitation, now: now)) }
    }

    func beginSession() {
        let startedAt = now()
        begin(at: startedAt, isRehearsal: false) { state, inTheCore in
            try state.beginSession(at: startedAt) { invitation in
                guard let seconds = try inTheCore(invitation).secondsUntilItsMinutesRunOut else {
                    throw CoreCall.Failure.unreadableReply(Self.replyToBeginWithNoEndForASession)
                }
                return TimeInterval(seconds)
            }
        }
    }

#if DEBUG
    func beginRehearsal() {
        let startedAt = now()
        begin(at: startedAt, isRehearsal: true) { state, inTheCore in
            try state.beginRehearsal(at: startedAt) { _ = try inTheCore($0) }
        }
    }
#endif

    func endSession() {
        end(by: .candidate)
    }

    func endSessionIfItsMinutesHaveRunOut() {
        guard case .inSession(_, let startedAt, let endsAt) = state else { return }
        if secondsSinceItBegan >= endsAt.timeIntervalSince(startedAt) { end(by: .schedule) }
    }

    private var secondsSinceItBegan: TimeInterval {
        max(0, secondsOnAClockThatIsNeverSetBack() - secondsOnThatClockWhenItBegan)
    }

    func leaveReport() {
        guard (try? state.leaveReport()) != nil else { return }
        failure = nil
        if let link = linkSetAside {
            linkSetAside = nil
            receive(link: link)
        }
    }

    func saveReportAgain() {
        saveTheFinishedReport { try $0.save(in: reports) }
    }

    private func reportFileSavedAgainIfItIsGone() -> URL? {
        guard let file = finishedReport?.file else { return nil }
        if !reports.holds(file) { saveReportAgain() }
        return failure == nil ? finishedReport?.file : nil
    }

    func sendTheReport(openingADraftWith openADraft: (_ sealedReport: URL, _ invitation: Invitation) -> ReportSending) {
        guard let invitation = finishedReport?.concluded.report.invitation, let sealedReport = reportFileSavedAgainIfItIsGone(),
              var report = finishedReport else { return }
        report.sending = openADraft(sealedReport, invitation)
        state = .finished(report)
    }

    func saveTheReportElsewhere(askingWhereWith askWhere: (_ suggestedName: String, _ isSealed: Bool) -> URL?) {
        guard let finishedReport, let file = askWhere(finishedReport.nameOfTheFile, !finishedReport.isOfARehearsal) else { return }
        saveTheFinishedReport { try $0.save(to: file, in: reports) }
    }

    private func saveTheFinishedReport(_ save: (inout FinishedReport) throws -> Void) {
        guard var report = finishedReport else { return }
        do {
            try save(&report)
            failure = nil
        } catch {
            failure = .reportNotSaved(reason: Self.reason(of: error))
        }
        state = .finished(report)
    }

    private func begin(at startedAt: Date, isRehearsal: Bool,
                       by transition: (inout SessionState, _ inTheCore: (Invitation?) throws -> CoreSession.Begun) throws -> Void) {
        var begun = state
        var reply: CoreSession.Begun?
        do {
            try transition(&begun) { invitation in
                let begunInTheCore = try session.begin(invitation: invitation, startedAt: startedAt, isRehearsal: isRehearsal)
                reply = begunInTheCore
                return begunInTheCore
            }
        } catch is SessionState.TransitionRefused {
            return
        } catch {
            failure = isRehearsal ? .rehearsalNotBegun(reason: Self.reason(of: error)) : .sessionNotBegun(reason: Self.reason(of: error))
            return
        }
        guard let reply else { return }
        failure = nil
        observation.start(at: reply.level)
        secondsOnThatClockWhenItBegan = secondsOnAClockThatIsNeverSetBack()
        state = begun
        if !isRehearsal {
            heldInvitation.noteASessionUnderway(startedAt: startedAt)
            lookAtTheScheduleEverySecond()
        }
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
        let endedAt = momentItEndsByTheClockThatIsNeverSetBack
        let conclusion = Result { try concludeAnsweringQuestionsAboutOrigins(endedAt: endedAt, endedBy: endedBy) }
        observation.stop()
        heldInvitation.forgetTheSessionUnderway()
        switch conclusion {
        case .success(let concluded):
            try? state.finish(with: concluded)
            if !concluded.report.session.isRehearsal { heldInvitation.release() }
            saveTheFinishedReport { try $0.save(in: reports) }
        case .failure(let error):
            try? state.endWithoutReport()
            failure = wasARehearsal ? .rehearsalEndedWithoutReport(reason: Self.reason(of: error))
                : .sessionEndedWithoutReport(reason: Self.reason(of: error))
        }
        if endedBy == .schedule { whenASessionEndsOnSchedule() }
    }

    private var momentItEndsByTheClockThatIsNeverSetBack: Date {
        switch state {
        case .inSession(_, let startedAt, _), .rehearsing(_, let startedAt): startedAt.addingTimeInterval(secondsSinceItBegan)
        case .noInvitation, .invited, .gettingReady, .linkRefused, .finished: now()
        }
    }

    private func concludeAnsweringQuestionsAboutOrigins(endedAt: Date, endedBy: EndedBy) throws -> CoreSession.ConcludedSession {
        do {
            return try session.conclude(endedAt: endedAt, endedBy: endedBy)
        } catch let refusal {
            guard try observation.answerWhatTheRulesAskAboutOrigins() else { throw refusal }
            return try session.conclude(endedAt: endedAt, endedBy: endedBy)
        }
    }

    private static func reason(of error: Error) -> String {
        switch error {
        case CoreCall.Failure.refused(let reason): reason
        case let failure as CoreCall.Failure: failure.description
        default: error.localizedDescription
        }
    }
}
