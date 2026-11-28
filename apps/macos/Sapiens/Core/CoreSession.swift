// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

/// One session of the evidence rules. The rules live in the Rust core (core/), which the app
/// links as a static library; this class owns a session there and speaks its JSON protocol.
///
/// Not thread-safe: use one session from one thread, as the core requires.
final class CoreSession {
    enum Failure: Error, CustomStringConvertible {
        /// The core refused the request and said why.
        case refused(String)
        /// The reply was not the JSON the core promises. This would be a bug in the bridge.
        case unreadableReply(String)

        var description: String {
            switch self {
            case .refused(let reason): "The evidence rules refused the request: \(reason)"
            case .unreadableReply(let reason): "The reply from the evidence rules could not be read: \(reason)"
            }
        }
    }

    /// The two requests the core understands.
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

    /// The version of the rules this app was built with.
    static var coreVersion: String { String(cString: sapiens_core_version()) }

    init() {
        handle = sapiens_session_new()
    }

    deinit {
        sapiens_session_free(handle)
    }

    /// Forgets the session's history: call at clock-in.
    func reset() {
        sapiens_session_reset(handle)
    }

    /// Takes in one second of observations and returns the verdict for every app.
    func observe(_ snapshot: SecondSnapshot, context: SessionContext) throws -> Report {
        try send(.observe, json: encoder.encode(ObserveBody(snapshot: snapshot, context: context)))
    }

    /// Says where apps come from and returns the verdicts again. Time does not move.
    func learn(_ origins: [String: Provenance]) throws -> Report {
        try send(.learn, json: encoder.encode(LearnBody(origins: origins)))
    }

    /// Sends a request that is already JSON. `observe` and `learn` are the typed way in;
    /// this is for callers that hold JSON already, such as recorded scenarios.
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
