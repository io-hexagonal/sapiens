// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class CoreSession {
    private enum Call {
        case observe, learn
    }

    struct ConcludedSession: Equatable {
        let report: SessionReport
        let reportAsTheCoreWroteIt: Data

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

    private struct BeginReply: Decodable {
        let opening: SessionOpening
    }

    private struct EvidenceReply: Decodable {
        let evidenceThisSecond: EvidenceThisSecond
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
    func begin(invitation: Invitation?, startedAt: Date, isRehearsal: Bool) throws -> SessionOpening {
        let opening = SessionOpening(invitation: invitation, startedAt: Self.utcTimestamp(startedAt), isRehearsal: isRehearsal)
        return try self.opening(repliedTo: encoder.encode(opening))
    }

    private func opening(repliedTo request: Data) throws -> SessionOpening {
        try CoreCall.reply(to: request) { sapiens_session_begin(self.handle, $0, $1) }.read(BeginReply.self).opening
    }

    func observe(_ snapshot: SecondSnapshot, environment: MachineEnvironment) throws -> EvidenceThisSecond {
        try evidence(repliedTo: encoder.encode(ObserveRequest(snapshot: snapshot, environment: environment)), by: .observe)
    }

    func learn(_ origins: [String: Origin]) throws -> EvidenceThisSecond {
        try evidence(repliedTo: encoder.encode(LearnRequest(origins: origins)), by: .learn)
    }

    func learnOrigins(wantedIn evidence: EvidenceThisSecond, from origin: (String) -> Origin) throws -> EvidenceThisSecond {
        guard !evidence.originsWanted.isEmpty else { return evidence }
        let answers = evidence.originsWanted.map { ($0, origin($0)) }
        let keepingTheFirstAnswerForNamesSwiftTreatsAsEqual = { (first: Origin, _: Origin) in first }
        return try learn(Dictionary(answers, uniquingKeysWith: keepingTheFirstAnswerForNamesSwiftTreatsAsEqual))
    }

    func learnTheOriginsWantedNow(from origin: (String) -> Origin) throws -> Bool {
        guard let questions = try? learn([:]), !questions.originsWanted.isEmpty else { return false }
        _ = try learnOrigins(wantedIn: questions, from: origin)
        return true
    }

    private func evidence(repliedTo request: Data, by call: Call) throws -> EvidenceThisSecond {
        let reply = try CoreCall.reply(to: request) { start, count in
            switch call {
            case .observe: sapiens_session_observe(self.handle, start, count)
            case .learn: sapiens_session_learn(self.handle, start, count)
            }
        }
        return try reply.read(EvidenceReply.self).evidenceThisSecond
    }

    func conclude(endedAt: Date, endedBy: EndedBy) throws -> ConcludedSession {
        try concludedSession(repliedTo: encoder.encode(SessionClosing(endedAt: Self.utcTimestamp(endedAt), endedBy: endedBy, writtenBy: writtenBy)))
    }

    private func concludedSession(repliedTo request: Data) throws -> ConcludedSession {
        let reply = try CoreCall.reply(to: request) { sapiens_session_conclude(self.handle, $0, $1) }
        return ConcludedSession(report: try reply.read(SessionReport.self), reportAsTheCoreWroteIt: reply.bytes)
    }

    private static func utcTimestamp(_ date: Date) -> String {
        ISO8601DateFormatter().string(from: date)
    }
}

#if DEBUG
extension CoreSession {
    @discardableResult
    func begin(json: Data) throws -> SessionOpening {
        try opening(repliedTo: json)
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
