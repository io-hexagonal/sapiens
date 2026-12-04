// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct PendingReply {
    private var reply: ((_ isAgreed: Bool) -> Void)?

    mutating func replace(with reply: @escaping (_ isAgreed: Bool) -> Void) {
        self.reply?(false)
        self.reply = reply
    }

    mutating func take() -> ((_ isAgreed: Bool) -> Void)? {
        defer { reply = nil }
        return reply
    }
}
