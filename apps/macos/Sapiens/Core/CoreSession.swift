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

    private struct ObserveBody: Encodable {
        let snapshot: SecondSnapshot
        let context: SessionContext
    }

    private struct LearnBody: Encodable {
        let origins: [String: Provenance]
    }

    private struct Reply: Decodable {
        let report: Report?
        let error: String?
    }

    private let handle: OpaquePointer
    private let encoder = JSONEncoder()
    private let decoder = JSONDecoder()

    static var coreVersion: String { String(cString: sapiens_core_version()) }

    init() {
        handle = sapiens_session_new()
    }

    deinit {
        sapiens_session_free(handle)
    }

    func reset() {
        sapiens_session_reset(handle)
    }

    func observe(_ snapshot: SecondSnapshot, context: SessionContext) throws -> Report {
        try send(.observe, json: encoder.encode(ObserveBody(snapshot: snapshot, context: context)))
    }

    func learn(_ origins: [String: Provenance]) throws -> Report {
        try send(.learn, json: encoder.encode(LearnBody(origins: origins)))
    }

    func send(_ request: Request, json: Data) throws -> Report {
        let pointer = json.withUnsafeBytes { bytes -> UnsafeMutablePointer<CChar>? in
            let start = bytes.bindMemory(to: UInt8.self).baseAddress
            switch request {
            case .observe: return sapiens_session_observe(handle, start, bytes.count)
            case .learn: return sapiens_session_learn(handle, start, bytes.count)
            }
        }
        guard let pointer else { throw Failure.unreadableReply("no reply at all") }
        defer { sapiens_string_free(pointer) }

        let reply: Reply
        do {
            reply = try decoder.decode(Reply.self, from: Data(bytes: pointer, count: strlen(pointer)))
        } catch {
            throw Failure.unreadableReply(String(describing: error))
        }
        if let report = reply.report { return report }
        throw Failure.refused(reply.error ?? "no reason given")
    }
}
