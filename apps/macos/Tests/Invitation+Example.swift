// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    private static let inTheSharedFixture: Invitation = {
        do {
            return try JSONDecoder().decode(Invitation.self, from: SharedFixtures.format("invitation.json"))
        } catch {
            fatalError("The fixture invitation.json could not be read: \(error)")
        }
    }()

    static func example(version: Int? = nil, id: String? = nil, title: String? = nil, minutes: Int? = nil, policy: Policy? = nil,
                        level: ObservationLevel? = nil, logo: String? = nil, reportKey: String? = nil) -> Invitation {
        let shared = inTheSharedFixture
        return Invitation(version: version ?? shared.version, id: id ?? shared.id, company: shared.company, logo: logo ?? shared.logo,
                          interviewer: shared.interviewer, interviewerEmail: shared.interviewerEmail, title: title ?? shared.title,
                          startsAt: shared.startsAt, minutes: minutes ?? shared.minutes, policy: policy ?? shared.policy,
                          level: level ?? shared.level, reportKey: reportKey ?? shared.reportKey)
    }

    func asLink(start: String = "sapiens://invite/") throws -> String {
        try start + JSONEncoder().encode(self).base64url
    }
}
