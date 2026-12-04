// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct PendingQuitReply {
    private var reply: ((_ quits: Bool) -> Void)?

    mutating func replace(with reply: @escaping (_ quits: Bool) -> Void) {
        self.reply?(false)
        self.reply = reply
    }

    mutating func take() -> ((_ quits: Bool) -> Void)? {
        defer { reply = nil }
        return reply
    }
}
