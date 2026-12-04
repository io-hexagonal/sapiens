// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

extension SecondSnapshot {
    static func quietWithTheNetworkInView() -> SecondSnapshot {
        SecondSnapshot(isNetworkVisible: true)
    }
}
