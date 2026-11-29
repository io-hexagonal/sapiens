// SPDX-License-Identifier: AGPL-3.0-only
enum CamerasInUse {
    struct CameraAsListed {
        var transportType: UInt32?
        var provider: DeviceProvider?
        var isRunningSomewhere: Bool?
    }

    static func stated(from cameras: [CameraAsListed]?) -> [Camera]? {
        cameras?.map { camera in
            Camera(declaredKind: DeviceTransport.declaredKind(ofTransportType: camera.transportType), provider: camera.provider,
                   isInUse: wasSeenToSayTruthfullyWhetherItIsRunning(aCameraOf: camera.provider) ? camera.isRunningSomewhere : nil)
        }
    }

    private static func wasSeenToSayTruthfullyWhetherItIsRunning(aCameraOf provider: DeviceProvider?) -> Bool {
        provider?.isPartOfTheOperatingSystem == true
    }
}
