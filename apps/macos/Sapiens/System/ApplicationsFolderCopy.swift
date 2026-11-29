// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ApplicationsFolderCopy {
    struct Version: Equatable {
        let short: String?
        let build: String?
    }

    struct Plan: Equatable {
        let source: URL
        let destination: URL
        let sourceVersion: Version
        let replacedVersion: Version?

        var replacesAnotherCopy: Bool {
            replacedVersion != nil
        }
    }

    enum Failure: Error, Equatable {
        case notPermitted(reason: String)
        case notCopied(reason: String)
    }

    static let applicationsFolderOfThisMac = URL(fileURLWithPath: "/Applications", isDirectory: true)
    private static let codesOfAPermissionRefused: Set<Int> = [NSFileWriteNoPermissionError, NSFileWriteVolumeReadOnlyError, NSFileReadNoPermissionError]
    private static let posixCodesOfAPermissionRefused: Set<Int> = [Int(EACCES), Int(EPERM), Int(EROFS)]

    let applicationsFolder: URL

    func plan(for app: URL, named name: String) -> Plan? {
        let destination = applicationsFolder.appendingPathComponent("\(name).app", isDirectory: true)
        guard Self.path(of: app) != Self.path(of: destination) else { return nil }
        let isSomethingThere = FileManager.default.fileExists(atPath: destination.path)
        return Plan(source: app, destination: destination, sourceVersion: Self.version(of: app),
                    replacedVersion: isSomethingThere ? Self.version(of: destination) : nil)
    }

    func copy(_ plan: Plan) throws {
        let files = FileManager.default
        let staging = applicationsFolder.appendingPathComponent(".\(UUID().uuidString)-\(plan.destination.lastPathComponent)", isDirectory: true)
        do {
            try files.copyItem(at: plan.source, to: staging)
            if files.fileExists(atPath: plan.destination.path) {
                _ = try files.replaceItemAt(plan.destination, withItemAt: staging)
            } else {
                try files.moveItem(at: staging, to: plan.destination)
            }
        } catch {
            try? files.removeItem(at: staging)
            throw Self.failure(of: error)
        }
    }

    static func version(of app: URL) -> Version {
        let info = NSDictionary(contentsOf: app.appendingPathComponent("Contents/Info.plist", isDirectory: false))
        return Version(short: info?["CFBundleShortVersionString"] as? String, build: info?["CFBundleVersion"] as? String)
    }

    private static func path(of url: URL) -> String {
        url.standardizedFileURL.resolvingSymlinksInPath().path
    }

    private static func failure(of error: Error) -> Failure {
        let error = error as NSError
        let errors = [error, error.userInfo[NSUnderlyingErrorKey] as? NSError].compactMap { $0 }
        let isARefusal = errors.contains {
            ($0.domain == NSCocoaErrorDomain && codesOfAPermissionRefused.contains($0.code))
                || ($0.domain == NSPOSIXErrorDomain && posixCodesOfAPermissionRefused.contains($0.code))
        }
        let reason = "\(error.domain) \(error.code)"
        return isARefusal ? .notPermitted(reason: reason) : .notCopied(reason: reason)
    }
}
