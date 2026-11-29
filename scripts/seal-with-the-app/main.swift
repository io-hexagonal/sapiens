// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

struct SharedCases: Decodable {
    let keptKey: String
}

struct SealedByTheApp: Encodable {
    let madeBy: String
    let report: String
    let keptKey: String
    let sealed: String
}

let argumentThatWritesTheFixture = "write-the-fixture"
let nameOfThisScript = "scripts/seal-with-the-app.sh \(argumentThatWritesTheFixture)"
let reportFile = "report.json"
let formats = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../core/fixtures/formats")
let invitation = try JSONDecoder().decode(Invitation.self, from: Data(contentsOf: formats.appendingPathComponent("invitation.json")))
let report = try Data(contentsOf: formats.appendingPathComponent(reportFile))
let sealed = try SealedReport(sealing: report, under: invitation).bytes.base64url

if CommandLine.arguments.dropFirst().first == argumentThatWritesTheFixture {
    let cases = try JSONDecoder().decode(SharedCases.self, from: Data(contentsOf: formats.appendingPathComponent("sealed-report-cases.json")))
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
    let document = SealedByTheApp(madeBy: nameOfThisScript, report: reportFile, keptKey: cases.keptKey, sealed: sealed)
    try (encoder.encode(document) + Data("\n".utf8)).write(to: formats.appendingPathComponent("sealed-report-by-cryptokit.json"))
} else {
    print(sealed)
}
