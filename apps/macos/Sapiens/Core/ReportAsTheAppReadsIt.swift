// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct ReportAsTheAppReadsIt: Decodable, Equatable {
    let invitation: Invitation?
    let session: SessionSummary
    let notCovered: [BlindSpot]
}
