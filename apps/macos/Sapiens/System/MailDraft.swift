// SPDX-License-Identifier: AGPL-3.0-only
import AppKit

enum MailDraft {
    static func open(_ mail: ReportMail) -> Bool {
        guard let composing = NSSharingService(named: .composeEmail) else { return false }
        let bodyAndAttachment: [Any] = [mail.body] + (mail.attachment.map { [$0] } ?? [])
        guard composing.canPerform(withItems: bodyAndAttachment) else { return false }
        composing.recipients = [mail.recipient]
        composing.subject = mail.subject
        composing.perform(withItems: bodyAndAttachment)
        return true
    }
}
