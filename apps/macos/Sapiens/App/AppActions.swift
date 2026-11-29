// SPDX-License-Identifier: AGPL-3.0-only
import AppKit
import Observation
import UniformTypeIdentifiers

@Observable
final class AppActions {
    private static let keyOfTheSiteAddress = "SapiensSiteAddress"

    @ObservationIgnored private let siteAddress: URL?
    @ObservationIgnored private let reports: ReportFiles

    init(reports: ReportFiles, bundle: Bundle = .main) {
        self.reports = reports
        siteAddress = (bundle.object(forInfoDictionaryKey: Self.keyOfTheSiteAddress) as? String).flatMap(URL.init(string:))
    }

    func showInFinder(_ file: URL) {
        NSWorkspace.shared.activateFileViewerSelecting([file])
    }

    func showAppInFinder() {
        showInFinder(Bundle.main.bundleURL)
    }

    func showReportsInFinder() {
        let folder = reports.folder(isRehearsal: false)
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        NSWorkspace.shared.open(folder)
    }

    func open(_ link: SiteLink) {
        guard let siteAddress else { return }
        NSWorkspace.shared.open(siteAddress.appendingPathComponent(link.pathOnTheSite, isDirectory: true))
    }

#if DEBUG
    func readAsTheInterviewer(_ reportFile: URL) {
        guard let siteAddress, let link = try? ReportPageLink(siteAddress: siteAddress, reportFile: reportFile) else { return }
        NSWorkspace.shared.open(link.address)
    }
#endif

    func askWhereToSave(suggestedName: String) -> URL? {
        askWhereToSave(suggestedName: suggestedName, as: .json)
    }

    func askWhereToSaveAFolder(suggestedName: String) -> URL? {
        askWhereToSave(suggestedName: suggestedName, as: .folder)
    }

    private func askWhereToSave(suggestedName: String, as contentType: UTType) -> URL? {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = suggestedName
        panel.allowedContentTypes = [contentType]
        panel.canCreateDirectories = true
        return panel.runModal() == .OK ? panel.url : nil
    }

    func activate() {
        NSApp.activate()
    }

    func quit() {
        NSApp.terminate(nil)
    }
}
