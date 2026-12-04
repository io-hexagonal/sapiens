// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum CoreCall {
    enum Failure: Error, CustomStringConvertible {
        case refused(String)
        case refusedUntilTheRulesRestart(String)
        case unreadableReply(String)

        var description: String {
            switch self {
            case .refused(let reason), .refusedUntilTheRulesRestart(let reason): "The evidence rules refused the request: \(reason)"
            case .unreadableReply(let reason): "The reply from the evidence rules could not be read: \(reason)"
            }
        }
    }

    typealias Function = (UnsafePointer<UInt8>?, Int) -> UnsafeMutablePointer<CChar>?

    struct Reply {
        private struct Refusal: Decodable {
            let error: String
            let rulesMustRestart: Bool?
        }

        let bytes: Data

        func read<Answer: Decodable>(_ answer: Answer.Type) throws -> Answer {
            let decoder = JSONDecoder()
            do {
                return try decoder.decode(answer, from: bytes)
            } catch let notTheAnswer {
                if let refusal = try? decoder.decode(Refusal.self, from: bytes) {
                    throw refusal.rulesMustRestart == true ? Failure.refusedUntilTheRulesRestart(refusal.error) : Failure.refused(refusal.error)
                }
                throw Failure.unreadableReply(String(describing: notTheAnswer))
            }
        }
    }

    static func reply(to request: Data, from function: Function) throws -> Reply {
        let pointer = request.withUnsafeBytes { bytes in
            function(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
        }
        guard let pointer else { throw Failure.unreadableReply("no reply at all") }
        defer { sapiens_string_free(pointer) }
        return Reply(bytes: Data(bytes: pointer, count: strlen(pointer)))
    }
}
