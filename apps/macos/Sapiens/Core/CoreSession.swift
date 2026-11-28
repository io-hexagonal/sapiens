// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

final class CoreSession {
    enum Failure: Error, CustomStringConvertible {
        case refused(String)
        case unreadableReply(String)

        var description: String {
            switch self {
            case .refused(let reason): "The evidence rules refused the request: \(reason)"
            case .unreadableReply(let reason): "The reply from the evidence rules could not be read: \(reason)"
            }
        }
    }

    enum Request {
        case observe, learn
    }

    struct ConcludedSession {
        let report: SessionReport
        let reportAsJSON: Data
    }

    private struct ObserveBody: Encodable {
        let snapshot: SecondSnapshot
        let context: SessionContext
    }

    private struct LearnBody: Encodable {
        let origins: [String: Provenance]
    }

    private struct InvitationLinkBody: Encodable {
        let link: String
    }

    private struct Reply: Decodable {
        let report: Report?
        let session: SessionOpening?
        let sessionReport: SessionReport?
        let invitation: Invitation?
        let error: String?
    }

    private typealias CoreCall = (UnsafePointer<UInt8>?, Int) -> UnsafeMutablePointer<CChar>?

    private static let nameOfTheSessionReportInTheReply = "sessionReport"

    private let handle: OpaquePointer
    private let encoder = JSONEncoder()

    static var coreVersion: String { String(cString: sapiens_core_version()) }

    static func invitation(fromLink link: String) throws -> Invitation {
        let request = try JSONEncoder().encode(InvitationLinkBody(link: link))
        let reply = try reply(to: request) { sapiens_invitation_from_link($0, $1) }
        return try answer(\.invitation, in: reply.decoded)
    }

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
        let reply = try Self.reply(to: json) { sapiens_session_begin(self.handle, $0, $1) }
        return try Self.answer(\.session, in: reply.decoded)
    }

    func observe(_ snapshot: SecondSnapshot, context: SessionContext) throws -> Report {
        try send(.observe, json: encoder.encode(ObserveBody(snapshot: snapshot, context: context)))
    }

    func learn(_ origins: [String: Provenance]) throws -> Report {
        try send(.learn, json: encoder.encode(LearnBody(origins: origins)))
    }

    func send(_ request: Request, json: Data) throws -> Report {
        let reply = try Self.reply(to: json) { start, count in
            switch request {
            case .observe: sapiens_session_observe(self.handle, start, count)
            case .learn: sapiens_session_learn(self.handle, start, count)
            }
        }
        return try Self.answer(\.report, in: reply.decoded)
    }

    func conclude(endedAt: Date, endedBy: EndedBy) throws -> ConcludedSession {
        try conclude(json: encoder.encode(SessionClosing(endedAt: Self.utcTimestamp(endedAt), endedBy: endedBy)))
    }

    func conclude(json: Data) throws -> ConcludedSession {
        let reply = try Self.reply(to: json) { sapiens_session_conclude(self.handle, $0, $1) }
        let report = try Self.answer(\.sessionReport, in: reply.decoded)
        return ConcludedSession(report: report, reportAsJSON: try Self.sessionReportAsTheCoreWroteIt(in: reply.bytes))
    }

    private static func utcTimestamp(_ date: Date) -> String {
        ISO8601DateFormatter().string(from: date)
    }

    private static func reply(to request: Data, from call: CoreCall) throws -> (decoded: Reply, bytes: Data) {
        let pointer = request.withUnsafeBytes { bytes in
            call(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
        }
        guard let pointer else { throw Failure.unreadableReply("no reply at all") }
        defer { sapiens_string_free(pointer) }

        let bytes = Data(bytes: pointer, count: strlen(pointer))
        do {
            return (try JSONDecoder().decode(Reply.self, from: bytes), bytes)
        } catch {
            throw Failure.unreadableReply(String(describing: error))
        }
    }

    private static func answer<Answer>(_ answer: KeyPath<Reply, Answer?>, in reply: Reply) throws -> Answer {
        if let answer = reply[keyPath: answer] { return answer }
        throw Failure.refused(reply.error ?? "no reason given")
    }

    private static func sessionReportAsTheCoreWroteIt(in reply: Data) throws -> Data {
        let fields = try JSONSerialization.jsonObject(with: reply) as? [String: Any]
        guard let report = fields?[nameOfTheSessionReportInTheReply] else {
            throw Failure.unreadableReply("the reply holds no session report")
        }
        return try JSONSerialization.data(withJSONObject: report, options: [.sortedKeys, .withoutEscapingSlashes])
    }
}
