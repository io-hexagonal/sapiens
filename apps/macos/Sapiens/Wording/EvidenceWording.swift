// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum EvidenceWording {
    static let notProofLine = "It is evidence, not proof: it shows what this program did, not what the candidate did with it."
    static let nothingFound = "Nothing found"
    static let notCovered = "Not covered"

    static func otherApps(_ count: Int) -> String {
        count == 1 ? "1 other app" : "\(count) other apps"
    }
}
