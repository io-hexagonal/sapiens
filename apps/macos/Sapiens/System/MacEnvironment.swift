// SPDX-License-Identifier: AGPL-3.0-only
import Darwin

/// Facts about this Mac that cannot change while the app runs.
enum MacEnvironment {
    /// Whether macOS itself is running as a guest. Read once: it cannot change while running.
    static let isVirtualMachine: Bool = {
        var value: Int32 = 0
        var size = MemoryLayout<Int32>.size
        return sysctlbyname("kern.hv_vmm_present", &value, &size, nil, 0) == 0 && value == 1
    }()
}
