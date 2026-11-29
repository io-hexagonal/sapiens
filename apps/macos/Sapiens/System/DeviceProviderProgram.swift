// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

enum DeviceProviderProgram {
    private static let folderOfTheSoundDriversOfTheOperatingSystem = "/System/Library/Audio/Plug-Ins/HAL"
    private static var isPartOfTheOperatingSystemBySoundDriver: [String: Bool] = [:]
    private static var isPartOfTheOperatingSystemByCameraProvider: [String: Bool] = [:]

    static func isPartOfTheOperatingSystem(soundDriver identifier: String) -> Bool {
        if let known = isPartOfTheOperatingSystemBySoundDriver[identifier] { return known }
        let folder = folderOfTheSoundDriversOfTheOperatingSystem
        let drivers = ((try? FileManager.default.contentsOfDirectory(atPath: folder)) ?? []).map { "\(folder)/\($0)" }
        let isPart = isPartOfTheOperatingSystem(programs: drivers.filter { Bundle(path: $0)?.bundleIdentifier == identifier })
        isPartOfTheOperatingSystemBySoundDriver[identifier] = isPart
        return isPart
    }

    static func isPartOfTheOperatingSystem(runningCameraProvider identifier: String) -> Bool {
        if let known = isPartOfTheOperatingSystemByCameraProvider[identifier] { return known }
        let programs = Set(RunningPrograms.processIDs().map(AppIdentity.path(pid:)))
            .filter { isNamedInTheIdentifier(programAt: $0, identifier) }
            .filter { CodeSignature.identifier(root: $0) == identifier }
        let isPart = isPartOfTheOperatingSystem(programs: Array(programs))
        isPartOfTheOperatingSystemByCameraProvider[identifier] = isPart
        return isPart
    }

    private static func isNamedInTheIdentifier(programAt path: String, _ identifier: String) -> Bool {
        let name = (path as NSString).lastPathComponent
        return !name.isEmpty && identifier.localizedCaseInsensitiveContains(name)
    }

    private static func isPartOfTheOperatingSystem(programs: [String]) -> Bool {
        OperatingSystemPart.isAmong(roots: Set(programs), isSignedByApple: CodeSignature.isSignedByApple(root:))
    }
}
