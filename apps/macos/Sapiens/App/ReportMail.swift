// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportMail: Equatable {
    let recipient: String
    let subject: String
    let body: String
    let attachment: URL

    init(attaching file: URL, under invitation: Invitation, siteAddress: URL) {
        let wording = ReportMailWording(invitation: invitation)
        recipient = invitation.interviewerEmail
        subject = wording.subject
        body = wording.body(attaching: file.lastPathComponent, openedOn: SiteLink.reportPage.address(on: siteAddress))
        attachment = file
    }
}
