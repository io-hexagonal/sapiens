// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    private struct LinkRequest: Encodable {
        let link: String
    }

    private struct LinkReply: Decodable {
        let invitation: Invitation
    }

    init(link: String) throws {
        let request = try JSONEncoder().encode(LinkRequest(link: link))
        self = try CoreCall.reply(to: request) { sapiens_invitation_from_link($0, $1) }.read(LinkReply.self).invitation
    }
}
