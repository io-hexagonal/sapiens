// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class CoreSession {
    enum Request {
        case observe, learn
    }

    struct ConcludedSession: Equatable {
        let report: SessionReport
        let reportAsJSON: Data

        static func == (one: ConcludedSession, other: ConcludedSession) -> Bool {
            one.reportAsJSON == other.reportAsJSON
        }
    }

    private struct ObserveBody: Encodable {
        let snapshot: SecondSnapshot
        let context: SessionContext
    }

    private struct LearnBody: Encodable {
        let origins: [String: Provenance]
    }

    private struct BeginReply: Decodable {
        let session: SessionOpening
    }

    private struct ReportReply: Decodable {
        let report: Report
    }

    private struct ConcludeReply: Decodable {
        static let nameOfTheSessionReport = CodingKeys.sessionReport.stringValue

        let sessionReport: SessionReport
    }

    private let handle: OpaquePointer
    private let encoder = JSONEncoder()

    init() {
        handle = sapiens_session_new()
    }

    deinit {
        sapiens_session_free(handle)
    }

    func reset() {
        sapiens_session_reset(handle)
    }

    @discardableResult
    func begin(invitation: Invitation?, startedAt: Date, isRehearsal: Bool) throws -> SessionOpening {
        let opening = SessionOpening(invitation: invitation, startedAt: Self.utcTimestamp(startedAt), isRehearsal: isRehearsal)
        return try begin(json: encoder.encode(opening))
    }

    @discardableResult
    func begin(json: Data) throws -> SessionOpening {
        try CoreCall.reply(to: json) { sapiens_session_begin(self.handle, $0, $1) }.read(BeginReply.self).session
    }

    func observe(_ snapshot: SecondSnapshot, context: SessionContext) throws -> Report {
        try send(.observe, json: encoder.encode(ObserveBody(snapshot: snapshot, context: context)))
    }

    func learn(_ origins: [String: Provenance]) throws -> Report {
        try send(.learn, json: encoder.encode(LearnBody(origins: origins)))
    }

    func learnOrigins(wantedIn report: Report, from origin: (String) -> Provenance) throws -> Report {
        guard !report.wantsOrigin.isEmpty else { return report }
        let answers = report.wantsOrigin.map { ($0, origin($0)) }
        let keepingTheFirstAnswerForNamesSwiftTreatsAsEqual = { (first: Provenance, _: Provenance) in first }
        return try learn(Dictionary(answers, uniquingKeysWith: keepingTheFirstAnswerForNamesSwiftTreatsAsEqual))
    }

    func send(_ request: Request, json: Data) throws -> Report {
        let reply = try CoreCall.reply(to: json) { start, count in
            switch request {
            case .observe: sapiens_session_observe(self.handle, start, count)
            case .learn: sapiens_session_learn(self.handle, start, count)
            }
        }
        return try reply.read(ReportReply.self).report
    }

    func conclude(endedAt: Date, endedBy: EndedBy) throws -> ConcludedSession {
        try conclude(json: encoder.encode(SessionClosing(endedAt: Self.utcTimestamp(endedAt), endedBy: endedBy)))
    }

    func conclude(json: Data) throws -> ConcludedSession {
        let reply = try CoreCall.reply(to: json) { sapiens_session_conclude(self.handle, $0, $1) }
        let report = try reply.read(ConcludeReply.self).sessionReport
        return ConcludedSession(report: report, reportAsJSON: try Self.sessionReportAsTheCoreWroteIt(in: reply.bytes))
    }

    private static func utcTimestamp(_ date: Date) -> String {
        ISO8601DateFormatter().string(from: date)
    }

    private static func sessionReportAsTheCoreWroteIt(in reply: Data) throws -> Data {
        let fields = try JSONSerialization.jsonObject(with: reply) as? [String: Any]
        guard let report = fields?[ConcludeReply.nameOfTheSessionReport] else {
            throw CoreCall.Failure.unreadableReply("the reply holds no session report")
        }
        return try JSONSerialization.data(withJSONObject: report, options: [.sortedKeys, .withoutEscapingSlashes])
    }
}
