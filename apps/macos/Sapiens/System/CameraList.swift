// SPDX-License-Identifier: AGPL-3.0-only
import CoreMediaIO

enum CameraList {
    static func read() -> [CamerasInUse.CameraAsListed]? {
        objectIDs(of: CMIOObjectID(kCMIOObjectSystemObject), kCMIOHardwarePropertyDevices)?.map(camera)
    }

    static func canBeListed() -> Bool {
        objectIDs(of: CMIOObjectID(kCMIOObjectSystemObject), kCMIOHardwarePropertyDevices) != nil
    }

    private static func camera(_ device: CMIOObjectID) -> CamerasInUse.CameraAsListed {
        CamerasInUse.CameraAsListed(transportType: number(of: device, kCMIODevicePropertyTransportType),
                                    provider: number(of: device, kCMIODevicePropertyPlugIn).flatMap(provider),
                                    isRunningSomewhere: number(of: device, kCMIODevicePropertyDeviceIsRunningSomewhere).map { $0 != 0 })
    }

    private static func provider(_ plugIn: CMIOObjectID) -> DeviceProvider? {
        guard let identifier = text(of: plugIn, kCMIOPlugInPropertyBundleID), !identifier.isEmpty else { return nil }
        let isAnExtension = number(of: plugIn, kCMIOPlugInPropertyIsExtension).map { $0 != 0 } ?? false
        return DeviceProvider(identifier: identifier, maker: text(of: plugIn, kCMIOObjectPropertyManufacturer),
                              isPartOfTheOperatingSystem: isAnExtension
                                  && DeviceProviderProgram.isPartOfTheOperatingSystem(runningCameraProvider: identifier))
    }

    private static func objectIDs(of object: CMIOObjectID, _ selector: Int) -> [CMIOObjectID]? {
        var address = address(selector)
        var size: UInt32 = 0
        guard CMIOObjectGetPropertyDataSize(object, &address, 0, nil, &size) == noErr else { return nil }
        guard size > 0 else { return [] }
        var ids = [CMIOObjectID](repeating: 0, count: Int(size) / MemoryLayout<CMIOObjectID>.size)
        var sizeUsed: UInt32 = 0
        guard CMIOObjectGetPropertyData(object, &address, 0, nil, size, &sizeUsed, &ids) == noErr else { return nil }
        return Array(ids.prefix(Int(sizeUsed) / MemoryLayout<CMIOObjectID>.size))
    }

    private static func number(of object: CMIOObjectID, _ selector: Int) -> UInt32? {
        var address = address(selector)
        var value: UInt32 = 0
        var sizeUsed: UInt32 = 0
        let size = UInt32(MemoryLayout<UInt32>.size)
        return CMIOObjectGetPropertyData(object, &address, 0, nil, size, &sizeUsed, &value) == noErr ? value : nil
    }

    private static func text(of object: CMIOObjectID, _ selector: Int) -> String? {
        var address = address(selector)
        var value: Unmanaged<CFString>?
        var sizeUsed: UInt32 = 0
        let size = UInt32(MemoryLayout<Unmanaged<CFString>?>.size)
        guard CMIOObjectGetPropertyData(object, &address, 0, nil, size, &sizeUsed, &value) == noErr else { return nil }
        return value.map { $0.takeRetainedValue() as String }
    }

    private static func address(_ selector: Int) -> CMIOObjectPropertyAddress {
        CMIOObjectPropertyAddress(mSelector: CMIOObjectPropertySelector(selector),
                                  mScope: CMIOObjectPropertyScope(kCMIOObjectPropertyScopeGlobal),
                                  mElement: CMIOObjectPropertyElement(kCMIOObjectPropertyElementMain))
    }
}
