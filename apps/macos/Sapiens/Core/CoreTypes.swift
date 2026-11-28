// SPDX-License-Identifier: AGPL-3.0-only
import Foundation

// The values that cross into the core and back, as Swift types. The core is written in Rust
// (see core/); these mirror its JSON, field for field. The core refuses fields it does not
// know, so a name that drifts from the Rust side fails loudly instead of reading as "nothing
// seen", and SapiensCoreTests sends every field through the real library.

// MARK: What the app tells the core

/// One window, already attributed to an app.
struct WindowFact: Encodable {
    var app: String
    var width: Double
    var height: Double
    /// 0 is fully transparent, 1 is solid.
    var alpha: Double = 1
    /// An ordinary window, as opposed to a panel or overlay that floats above other apps.
    var isNormalLevel = true
    /// Excludes itself from screenshots and screen sharing.
    var isHiddenFromCapture = false
}

/// How many input events happened in one second, across the whole system. Counts only.
struct InputCounts: Encodable {
    var keys: UInt32 = 0
    var clicks: UInt32 = 0
    var scrolls: UInt32 = 0
}

/// New connections one app opened in one second.
struct ConnectionBurst: Encodable {
    var count: UInt32 = 0
    /// The destinations that had a name or an address.
    var hosts: [String] = []
}

/// Everything observed about the Mac in one second.
struct SecondSnapshot: Encodable {
    /// Processor use per app, as a percentage of one core.
    var cpuByApp: [String: Double] = [:]
    /// Windows on screen, front to back, without the menu bar and Dock.
    var windows: [WindowFact] = []
    /// One entry per window that hides from capture and is not on screen right now.
    var offScreenHiddenApps: [String] = []
    /// The app keys and clicks are going to, if one can be identified.
    var focusedApp: String?
    var input = InputCounts()
    var playingApps: [String] = []
    var recordingApps: [String] = []
    var connections: [String: ConnectionBurst] = [:]
    /// Apps that live in an app bundle, as opposed to bare programs.
    var bundledApps: [String] = []
    /// False when connections cannot be observed at all, which is different from "none seen".
    var isNetworkVisible = true
}

/// What this Mac keeps out of view, apart from the network (see `SecondSnapshot.isNetworkVisible`).
struct SessionContext: Encodable {
    var canReadKeyboardFocus = true
    var displayCount: UInt32 = 1
    var isMirrored = false
    var isVirtualMachine = false
}

/// Who vouches for a program.
enum Signature: String, Encodable {
    /// Could not be read, for instance because the program has quit. Says nothing either way.
    case unknown
    /// Not signed at all.
    case unsigned
    /// Signed without a developer identity: anyone can do this on their own Mac.
    case selfSigned
    /// Signed by an identified developer, or by Apple.
    case developer
}

/// Where an app comes from: who signed it, where it runs from and what started it.
/// Everything defaults to "not known", which the core never holds against an app.
struct Provenance: Encodable {
    /// The app's location, shortened for display.
    var location = ""
    var signature = Signature.unknown
    /// Outside the folders where apps are normally installed.
    var isInUnusualPlace = false
    /// The app that started it, when that is known and is a different app.
    var launcher: String?
    /// Another app with the same name runs from a different place.
    var hasNameTwin = false
}

// MARK: What the core answers

/// How an app is being used, judged from its surfaces over the last minute.
enum Assessment: String, Decodable {
    case activeUse, passiveUse, background, idle
}

/// One surface of one app.
struct EvidenceLeaf: Decodable, Identifiable {
    let name: String
    let active: Bool
    let detail: String
    var id: String { name }
}

/// What the evidence says about AI tooling in one app.
struct AIFinding: Decodable {
    /// Declared from most to least serious.
    enum Level: String, Decodable, CaseIterable {
        /// Uses AI, and for a sustained time had windows on screen that capture cannot see.
        case hiddenAssistant
        /// Short of that, but worth a closer look.
        case suspected
        /// Talks to AI services in the open.
        case aiUse

        /// 0 for the most serious.
        var rank: Int { Self.allCases.firstIndex(of: self) ?? Self.allCases.count }
    }

    let level: Level
    let label: String
    /// The dots that were connected, one per line.
    let evidence: [String]
}

/// Seconds an app spent in one assessment since clock-in.
struct TotalSeconds: Decodable {
    let assessment: Assessment
    let label: String
    let seconds: Int
}

/// One app with its six surfaces and the combined verdict.
struct AppEvidence: Decodable, Identifiable {
    let name: String
    let isBundledApp: Bool
    let assessment: Assessment
    let assessmentLabel: String
    let reason: String
    /// Things worth a second look from a privacy point of view.
    let flags: [String]
    /// The AI verdict, when there is any evidence of AI tooling.
    let ai: AIFinding?
    let leaves: [EvidenceLeaf]
    let totals: [TotalSeconds]
    /// Has a window, focus or audio: shown even when background processes are hidden.
    let isUserFacing: Bool
    var id: String { name }
}

/// Everything the core has to say after one second.
struct Report: Decodable {
    /// Every app, most actively used first.
    let apps: [AppEvidence]
    /// What this Mac or this session keeps out of view.
    let notes: [String]
    /// Apps the core needs to know the origin of. While this is not empty it gives no AI
    /// verdict for any app; one answer for every app listed settles it.
    let wantsOrigin: [String]
}
