// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    private struct InvitationLinkRequest: Encodable {
        let link: String
    }

    struct LinkReply: Decodable {
        let invitation: Invitation
        let secondsASessionLasts: Int
    }

    private struct LinkRefused: Decodable {
        let refusal: LinkRefusal
    }

    static func reply(toLink link: String) throws -> CoreCall.Reply {
        try CoreCall.reply(to: JSONEncoder().encode(InvitationLinkRequest(link: link))) { sapiens_invitation_from_link($0, $1) }
    }

    init(link: String) throws {
        let reply = try Self.reply(toLink: link)
        if let refused = try? reply.read(LinkRefused.self) { throw refused.refusal }
        let invitation = try reply.read(LinkReply.self).invitation
        try invitation.refuseAReportKeyThatIsNoPointOnTheCurve()
        self = invitation
    }

    func refuseAReportKeyThatIsNoPointOnTheCurve() throws {
        do {
            _ = try ReportKey(reportKey)
        } catch {
            throw LinkRefusal(reason: .invalid, problems: [error.localizedDescription])
        }
    }
}
