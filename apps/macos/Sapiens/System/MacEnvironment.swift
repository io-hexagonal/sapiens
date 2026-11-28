// SPDX-License-Identifier: AGPL-3.0-only
import Darwin

enum MacEnvironment {
    static let isVirtualMachine: Bool = {
        var value: Int32 = 0
        var size = MemoryLayout<Int32>.size
        return sysctlbyname("kern.hv_vmm_present", &value, &size, nil, 0) == 0 && value == 1
    }()
}
