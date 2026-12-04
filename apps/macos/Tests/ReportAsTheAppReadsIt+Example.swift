// SPDX-License-Identifier: AGPL-3.0-only
extension ReportAsTheAppReadsIt {
    static func example(title: String = "Interview", startedAt: String = "2026-12-04T10:02:11Z", isRehearsal: Bool = false) -> ReportAsTheAppReadsIt {
        ReportAsTheAppReadsIt(invitation: .example(title: title),
                              session: SessionSummary(startedAt: startedAt, endedAt: startedAt, endedBy: .candidate, isRehearsal: isRehearsal,
                                                      secondsCovered: 0),
                              notCovered: [])
    }
}
