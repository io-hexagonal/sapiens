// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportNotSavedWording: Equatable {
    static let onThisMac = "The report could not be saved on this Mac."
    static let saveItElsewhere = "Save it elsewhere…"

    let question = "Quitting loses the report"
    let whatIsLost: String
    let quit = "Quit without the report"
    let keep = "Back"

    init(invitation: Invitation?) {
        let whoWillNotGetIt = invitation.map { " \($0.interviewer) cannot be sent it afterwards." } ?? ""
        whatIsLost = "The report of this session is not saved anywhere yet, and Sapiens holds the only copy.\(whoWillNotGetIt)"
    }
}
