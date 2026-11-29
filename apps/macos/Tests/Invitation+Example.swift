// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension Invitation {
    static func example(version: Int = 1, id: String = "q3J8m0Yw2bq1sVfXkT9cUA", title: String = "Senior engineer interview",
                        minutes: Int = 45, policy: Policy = .notAllowed, level: ObservationLevel = .standard,
                        logo: String? = nil) -> Invitation {
        Invitation(version: version, id: id, company: "Northwind", logo: logo, interviewer: "Dana Okafor",
                   interviewerEmail: "dana.okafor@northwind.example", title: title, startsAt: "2026-12-04T10:00:00Z",
                   minutes: minutes, policy: policy, level: level,
                   reportKey: "BFFcPW6545a5BNP-yn9U_c0MwemXvzddylFa0KbDtANfRTa-OlDzGPv5pUdZAqIhUCvvDVfgjFOyzApW8X2fk1Q")
    }

    func asLink(start: String = "sapiens://invite/") throws -> String {
        let payload = try JSONEncoder().encode(self).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-").replacingOccurrences(of: "/", with: "_").replacingOccurrences(of: "=", with: "")
        return start + payload
    }
}
