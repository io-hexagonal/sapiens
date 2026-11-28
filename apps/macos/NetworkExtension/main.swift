// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import NetworkExtension

autoreleasepool {
    NEProvider.startSystemExtensionMode()
}
AppLink.shared.start()
dispatchMain()
