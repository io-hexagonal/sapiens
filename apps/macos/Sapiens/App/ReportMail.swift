// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportMail: Equatable {
    let recipient: String
    let subject: String
    let body: String
    let attachment: URL?

    init(sealedReport: Data, savedAs file: URL, under invitation: Invitation, siteAddress: URL) {
        let wording = ReportMailWording(invitation: invitation)
        recipient = invitation.interviewerEmail
        subject = wording.subject
        if let link = SealedReportLink(siteAddress: siteAddress, sealedReport: sealedReport) {
            body = wording.body(carrying: link.address)
            attachment = nil
        } else {
            body = wording.body(attaching: file.lastPathComponent, openedOn: SiteLink.reportPage.address(on: siteAddress))
            attachment = file
        }
    }
}
