// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class CoreSession {
    private enum Call {
        case observe, learn
    }

    struct ConcludedSession: Equatable {
        let report: ReportAsTheAppReadsIt
        let reportAsTheCoreWroteIt: Data

        init(repliedBy reply: CoreCall.Reply) throws {
            report = try reply.read(ReportAsTheAppReadsIt.self)
            reportAsTheCoreWroteIt = reply.bytes
        }

        static func == (one: ConcludedSession, other: ConcludedSession) -> Bool {
            one.reportAsTheCoreWroteIt == other.reportAsTheCoreWroteIt
        }
    }

    private struct ObserveRequest: Encodable {
        let snapshot: SecondSnapshot
        let environment: MachineEnvironment
    }

    private struct LearnRequest: Encodable {
        let origins: [String: Origin]
    }

    struct Begun: Decodable {
        let opening: SessionOpening
        let secondsUntilItsMinutesRunOut: Int?
        let level: ObservationLevel
    }

    private struct WriterOfReports: Codable {
        let writtenBy: ReportWriter
    }

    private struct EvidenceReply<Evidence: Decodable>: Decodable {
        let evidenceThisSecond: Evidence
    }

    private struct CoverageAndOriginsWanted: Decodable {
        let notCovered: [BlindSpot]
        let originsWanted: [String]
    }

    private let handle: OpaquePointer
    private let writtenBy: ReportWriter
    private let encoder = JSONEncoder()

    init(writtenBy: ReportWriter) {
        handle = sapiens_session_new()
        self.writtenBy = writtenBy
    }

    deinit {
        sapiens_session_free(handle)
    }

    func restartRules() {
        sapiens_session_restart_rules(handle)
    }

    @discardableResult
    func begin(invitation: Invitation?, startedAt: Date, isRehearsal: Bool) throws -> Begun {
        let opening = SessionOpening(invitation: invitation, startedAt: Self.utcTimestamp(startedAt), isRehearsal: isRehearsal)
        return try begun(repliedTo: encoder.encode(opening))
    }

    private func begun(repliedTo request: Data) throws -> Begun {
        try refuseAWriterTheReportCannotName()
        restartRules()
        return try CoreCall.reply(to: request) { sapiens_session_begin(self.handle, $0, $1) }.read(Begun.self)
    }

    private func refuseAWriterTheReportCannotName() throws {
        do {
            _ = try CoreCall.reply(to: encoder.encode(WriterOfReports(writtenBy: writtenBy))) { sapiens_report_writer($0, $1) }
                .read(WriterOfReports.self)
        } catch CoreCall.Failure.refused(let reason) {
            throw CoreCall.Failure.refused("This copy of Sapiens states its version in a way a report cannot hold, so no session can start: \(reason)")
        }
    }

    func whatIsNotCovered(observing snapshot: SecondSnapshot, environment: MachineEnvironment,
                          learningOriginsFrom origin: (String) -> Origin) throws -> [BlindSpot] {
        let observed: CoverageAndOriginsWanted = try evidence(
            repliedTo: encoder.encode(ObserveRequest(snapshot: snapshot, environment: environment)), by: .observe)
        return try learnOrigins(wantedIn: observed, from: origin).notCovered
    }

    func learnTheOriginsWantedNow(from origin: (String) -> Origin) throws -> Bool {
        let questions: CoverageAndOriginsWanted? = try? evidence(repliedTo: encoder.encode(LearnRequest(origins: [:])), by: .learn)
        guard let questions, !questions.originsWanted.isEmpty else { return false }
        _ = try learnOrigins(wantedIn: questions, from: origin)
        return true
    }

    private func learnOrigins(wantedIn evidence: CoverageAndOriginsWanted, from origin: (String) -> Origin) throws -> CoverageAndOriginsWanted {
        guard !evidence.originsWanted.isEmpty else { return evidence }
        return try self.evidence(repliedTo: encoder.encode(LearnRequest(origins: Self.answers(to: evidence.originsWanted, from: origin))),
                                 by: .learn)
    }

    private static func answers(to originsWanted: [String], from origin: (String) -> Origin) -> [String: Origin] {
        let keepingTheFirstAnswerForNamesSwiftTreatsAsEqual = { (first: Origin, _: Origin) in first }
        return Dictionary(originsWanted.map { ($0, origin($0)) }, uniquingKeysWith: keepingTheFirstAnswerForNamesSwiftTreatsAsEqual)
    }

    private func evidence<Evidence: Decodable>(repliedTo request: Data, by call: Call) throws -> Evidence {
        let reply = try CoreCall.reply(to: request) { start, count in
            switch call {
            case .observe: sapiens_session_observe(self.handle, start, count)
            case .learn: sapiens_session_learn(self.handle, start, count)
            }
        }
        return try restartingTheRulesIfTheyMust { try reply.read(EvidenceReply<Evidence>.self).evidenceThisSecond }
    }

    func conclude(endedAt: Date, endedBy: EndedBy) throws -> ConcludedSession {
        try concludedSession(repliedTo: encoder.encode(SessionClosing(endedAt: Self.utcTimestamp(endedAt), endedBy: endedBy, writtenBy: writtenBy)))
    }

    private func concludedSession(repliedTo request: Data) throws -> ConcludedSession {
        let conclude = { try ConcludedSession(repliedBy: CoreCall.reply(to: request) { sapiens_session_conclude(self.handle, $0, $1) }) }
        do {
            return try restartingTheRulesIfTheyMust(conclude)
        } catch CoreCall.Failure.refusedUntilTheRulesRestart {
            return try conclude()
        }
    }

    private func restartingTheRulesIfTheyMust<Answer>(_ call: () throws -> Answer) throws -> Answer {
        do {
            return try call()
        } catch CoreCall.Failure.refusedUntilTheRulesRestart(let reason) {
            restartRules()
            throw CoreCall.Failure.refusedUntilTheRulesRestart(reason)
        }
    }

    private static func utcTimestamp(_ date: Date) -> String {
        ISO8601DateFormatter().string(from: date)
    }
}

#if DEBUG
extension CoreSession.ConcludedSession {
    func reportInFull() throws -> SessionReport {
        try CoreCall.Reply(bytes: reportAsTheCoreWroteIt).read(SessionReport.self)
    }
}

extension CoreSession {
    func observe(_ snapshot: SecondSnapshot, environment: MachineEnvironment) throws -> EvidenceThisSecond {
        try evidence(repliedTo: encoder.encode(ObserveRequest(snapshot: snapshot, environment: environment)), by: .observe)
    }

    func learn(_ origins: [String: Origin]) throws -> EvidenceThisSecond {
        try evidence(repliedTo: encoder.encode(LearnRequest(origins: origins)), by: .learn)
    }

    func learnOrigins(wantedIn evidence: EvidenceThisSecond, from origin: (String) -> Origin) throws -> EvidenceThisSecond {
        guard !evidence.originsWanted.isEmpty else { return evidence }
        return try learn(Self.answers(to: evidence.originsWanted, from: origin))
    }

    @discardableResult
    func begin(json: Data) throws -> Begun {
        try begun(repliedTo: json)
    }

    func observe(json: Data) throws -> EvidenceThisSecond {
        try evidence(repliedTo: json, by: .observe)
    }

    func learn(json: Data) throws -> EvidenceThisSecond {
        try evidence(repliedTo: json, by: .learn)
    }

    func conclude(json: Data) throws -> ConcludedSession {
        try concludedSession(repliedTo: json)
    }
}
#endif
