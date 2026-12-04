// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum OriginOfAnApp {
    struct Readings {
        let signature: (String) -> Signature
        let isSignedByApple: (String) -> Bool
        let icon: (String) -> String?
    }

    static func from(roots: Set<String>, launcher: String?, isWorkForTheAppsThatShowWebContent: Bool,
                     readings: Readings) -> Origin {
        var origin = Origin()
        origin.hasNameTwin = isCarriedByMoreThanOneAppBundle(roots)
        origin.launcher = launcher
        origin.isPartOfTheOperatingSystem = !isWorkForTheAppsThatShowWebContent
            && OperatingSystemPart.isAmong(roots: roots, isSignedByApple: readings.isSignedByApple)
        guard let root = rootTheOriginDescribes(among: roots), !root.isEmpty else { return origin }
        origin.location = (root as NSString).abbreviatingWithTildeInPath
        origin.isInUnusualPlace = InstallPlace.isUnusual(root: root)
        origin.signature = readings.signature(root)
        origin.icon = isWorkForTheAppsThatShowWebContent ? nil : readings.icon(root)
        return origin
    }

    private static func isCarriedByMoreThanOneAppBundle(_ roots: Set<String>) -> Bool {
        roots.filter(AppIdentity.isRootOfAnAppBundle).count > 1
    }

    private static func rootTheOriginDescribes(among roots: Set<String>) -> String? {
        roots.sorted().first
    }
}
