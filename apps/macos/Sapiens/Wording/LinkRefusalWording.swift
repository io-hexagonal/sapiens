// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct LinkRefusalWording {
    private static let sendItAgain = "Open the whole link from the message or calendar invite you were sent. If it still does not open, ask the person who invited you to send it again."
    private static let makeANewOne = "Ask the person who invited you to make a new invitation and send it again."

    let whatIsWrong: String
    let whatToDo: String

    init(_ refusal: LinkRefusal) {
        switch refusal.reason {
        case .missing:
            whatIsWrong = "The link that opened Sapiens did not carry an invitation."
            whatToDo = Self.sendItAgain
        case .unreadable:
            whatIsWrong = "The invitation in this link could not be read. Part of the link may be missing or changed."
            whatToDo = Self.sendItAgain
        case .unknownVersion:
            whatIsWrong = "This invitation was made for a different version of Sapiens."
            whatToDo = Self.makeANewOne
        case .invalid:
            whatIsWrong = "The invitation in this link does not follow the format Sapiens expects, so it was refused."
            whatToDo = Self.makeANewOne
        }
    }
}
