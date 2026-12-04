// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct FinishedReport: Equatable {
    let concluded: CoreSession.ConcludedSession
    private(set) var file: URL?
    var sending = ReportSending.notAskedFor
    private var sealed: SealedReport?

    init(of concluded: CoreSession.ConcludedSession) {
        self.concluded = concluded
    }

    var isOfARehearsal: Bool {
        concluded.report.session.isRehearsal
    }

    var nameOfTheFile: String {
        ReportFiles.fileName(of: concluded.report)
    }

    mutating func save(in reports: ReportFiles) throws {
        let sealedReportOrRehearsal = try whatIsSaved()
        if let file, reports.holds(file) {
            try reports.write(sealedReportOrRehearsal, to: file)
        } else {
            file = try reports.write(sealedReportOrRehearsal, for: concluded.report)
        }
    }

    mutating func save(to file: URL, in reports: ReportFiles) throws {
        try reports.write(whatIsSaved(), to: file)
        self.file = file
    }

    private mutating func whatIsSaved() throws -> Data {
        if isOfARehearsal { return concluded.reportAsTheCoreWroteIt }
        if let sealed { return sealed.bytes }
        guard let invitation = concluded.report.invitation else { throw SealedReport.Failure.noInvitationToSealUnder }
        let sealed = try SealedReport(sealing: concluded.reportAsTheCoreWroteIt, under: invitation)
        self.sealed = sealed
        return sealed.bytes
    }
}
