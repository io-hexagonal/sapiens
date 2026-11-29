// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportMailWording {
    let invitation: Invitation

    var subject: String {
        "Sapiens report: \(titleOnOneLine)"
    }

    func body(carrying link: URL) -> String {
        """
        This link holds the Sapiens report of my session for \(titleOnOneLine). It is sealed, so that only you can open it:

        \(link.absoluteString)

        Open it in the browser you made the invitation in.
        """
    }

    func body(attaching fileName: String, openedOn reportPage: URL) -> String {
        """
        The Sapiens report of my session for \(titleOnOneLine) is attached, as \(fileName). It is sealed, so that only you can open it.

        To read it, open this page in the browser you made the invitation in, and choose the attached file there:

        \(reportPage.absoluteString)
        """
    }

    private var titleOnOneLine: String {
        String(String.UnicodeScalarView(invitation.title.unicodeScalars.map { $0.properties.generalCategory == .control ? " " : $0 }))
    }
}
