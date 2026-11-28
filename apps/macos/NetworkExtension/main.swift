// SPDX-License-Identifier: AGPL-3.0-only
import Foundation
import NetworkExtension

// Entry point of the system extension process.
autoreleasepool {
    NEProvider.startSystemExtensionMode()
}
AppLink.shared.start()
dispatchMain()
