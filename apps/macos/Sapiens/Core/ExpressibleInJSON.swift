// SPDX-License-Identifier: AGPL-3.0-only
extension BinaryFloatingPoint {
    var isExpressibleInJSON: Bool { isFinite }
}

extension WindowFact {
    var isExpressibleInJSON: Bool {
        width.isExpressibleInJSON && height.isExpressibleInJSON && alpha.isExpressibleInJSON
    }
}
