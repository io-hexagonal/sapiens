// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ProviderAnswers {
    static let secondsBeforeAProviderThatWasNotAPartIsAskedAboutAgain: TimeInterval = 60

    private var partsOfTheOperatingSystem: Set<String> = []
    private var whenFoundNotToBeAPart: [String: Date] = [:]

    mutating func isPartOfTheOperatingSystem(_ identifier: String, now: Date, asking: () -> Bool) -> Bool {
        if partsOfTheOperatingSystem.contains(identifier) { return true }
        if let found = whenFoundNotToBeAPart[identifier],
           now.timeIntervalSince(found) < Self.secondsBeforeAProviderThatWasNotAPartIsAskedAboutAgain { return false }
        guard asking() else {
            whenFoundNotToBeAPart[identifier] = now
            return false
        }
        partsOfTheOperatingSystem.insert(identifier)
        whenFoundNotToBeAPart[identifier] = nil
        return true
    }
}
