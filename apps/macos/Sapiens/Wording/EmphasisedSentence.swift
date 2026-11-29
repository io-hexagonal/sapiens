// SPDX-License-Identifier: AGPL-3.0-only
struct EmphasisedSentence: Equatable {
    let before: String
    let emphasised: String
    let after: String

    init(before: String, emphasised: String, after: String) {
        self.before = before
        self.emphasised = emphasised
        self.after = after
    }

    init(_ plain: String) {
        self.init(before: plain, emphasised: "", after: "")
    }

    var plain: String {
        before + emphasised + after
    }

    func followed(by sentence: String) -> EmphasisedSentence {
        EmphasisedSentence(before: before, emphasised: emphasised, after: "\(after) \(sentence)")
    }
}
