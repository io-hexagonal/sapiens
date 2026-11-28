// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension MachineEnvironment {
    private struct MachineRequest: Encodable {
        let environment: MachineEnvironment
    }

    private struct NotCoveredReply: Decodable {
        let notCovered: [BlindSpot]
    }

    func notCoveredByTheMachine() throws -> [BlindSpot] {
        let request = try JSONEncoder().encode(MachineRequest(environment: self))
        return try CoreCall.reply(to: request) { sapiens_not_covered_by_the_machine($0, $1) }.read(NotCoveredReply.self).notCovered
    }
}
