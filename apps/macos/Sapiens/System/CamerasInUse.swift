// SPDX-License-Identifier: AGPL-3.0-only
enum CamerasInUse {
    struct CameraAsListed {
        var transportType: UInt32?
        var name: String?
        var provider: DeviceProvider?
        var isRunningSomewhere: Bool?
    }

    static func stated(from cameras: [CameraAsListed]?) -> [Camera]? {
        guard let cameras else { return nil }
        let stated = cameras.compactMap(cameraSeenToSayTruthfullyWhetherItIsInUse)
        return stated.count == cameras.count ? stated : nil
    }

    private static func cameraSeenToSayTruthfullyWhetherItIsInUse(_ camera: CameraAsListed) -> Camera? {
        guard let isRunningSomewhere = camera.isRunningSomewhere, let provider = camera.provider,
              provider.isPartOfTheOperatingSystem else { return nil }
        return Camera(declaredKind: DeviceTransport.declaredKind(ofTransportType: camera.transportType), provider: provider,
                      name: camera.name, isInUse: isRunningSomewhere)
    }
}
