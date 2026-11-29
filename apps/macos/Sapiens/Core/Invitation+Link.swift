// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    private struct InvitationLinkRequest: Encodable {
        let link: String
    }

    private struct LinkReply: Decodable {
        private enum CodingKeys: String, CodingKey {
            case invitation, refusal
        }

        let answer: Result<Invitation, LinkRefusal>

        init(from decoder: Decoder) throws {
            let fields = try decoder.container(keyedBy: CodingKeys.self)
            if let refusal = try fields.decodeIfPresent(LinkRefusal.self, forKey: .refusal) {
                answer = .failure(refusal)
            } else {
                answer = .success(try fields.decode(Invitation.self, forKey: .invitation))
            }
        }
    }

    init(link: String) throws {
        let request = try JSONEncoder().encode(InvitationLinkRequest(link: link))
        let invitation = try CoreCall.reply(to: request) { sapiens_invitation_from_link($0, $1) }.read(LinkReply.self).answer.get()
        do {
            _ = try ReportKey(invitation.reportKey)
        } catch {
            throw LinkRefusal(reason: .invalid, problems: [error.localizedDescription])
        }
        self = invitation
    }
}
