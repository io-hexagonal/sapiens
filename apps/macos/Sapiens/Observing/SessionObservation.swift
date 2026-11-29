// SPDX-License-Identifier: AGPL-3.0-only
protocol SessionObservation: AnyObject {
    func start(at level: ObservationLevel)
    func stop()
    func answerWhatTheRulesAskAboutOrigins() throws -> Bool
}
