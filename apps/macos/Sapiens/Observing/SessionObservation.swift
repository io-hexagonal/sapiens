// SPDX-License-Identifier: AGPL-3.0-only
protocol SessionObservation: AnyObject {
    func start()
    func stop()
    func origin(of app: String) -> Provenance
}
