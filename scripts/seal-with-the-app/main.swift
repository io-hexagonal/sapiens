// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

let formats = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../core/fixtures/formats")
let invitation = try JSONDecoder().decode(Invitation.self, from: Data(contentsOf: formats.appendingPathComponent("invitation.json")))
let report = try Data(contentsOf: formats.appendingPathComponent("report.json"))
print(try SealedReport(sealing: report, under: invitation).bytes.base64url)
