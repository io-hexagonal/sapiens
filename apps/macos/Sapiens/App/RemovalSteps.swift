// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

protocol RemovalSteps {
    func removeTheNetworkObserver(then whenDone: @escaping (_ failure: String?) -> Void)
    func moveTheAppToTheBin(then whenDone: @escaping (_ failure: String?) -> Void)
    func quit()
}
