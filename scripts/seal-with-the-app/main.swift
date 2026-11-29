// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct NoLinkCarriesTheSealedReport: Error {}

let formats = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../core/fixtures/formats")
let invitation = try JSONDecoder().decode(Invitation.self, from: Data(contentsOf: formats.appendingPathComponent("invitation.json")))
let report = try Data(contentsOf: formats.appendingPathComponent("report.json"))
let sealed = try SealedReport(sealing: report, under: invitation)
guard let siteAddress = URL(string: "https://sapiens.example"),
      let link = SealedReportLink(siteAddress: siteAddress, sealedReport: sealed.bytes) else { throw NoLinkCarriesTheSealedReport() }
print(link.address.absoluteString)
