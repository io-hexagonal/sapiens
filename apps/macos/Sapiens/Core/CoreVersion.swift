// SPDX-License-Identifier: AGPL-3.0-only
enum CoreVersion {
    static var current: String { String(cString: sapiens_core_version()) }
}
