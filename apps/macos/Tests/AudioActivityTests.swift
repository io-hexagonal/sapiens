// SPDX-License-Identifier: AGPL-3.0-only
import XCTest

final class AudioActivityTests: XCTestCase {
    private typealias Process = AudioActivity.ProcessThatUsesSound

    private let builtInMicrophone = SoundInputsOfAnApp.DeviceAsRead(transportType: nil, hasInputStreams: true)

    func testEveryProcessIsNamedByTheNamingItIsGivenAndOneThatCannotBeNamedIsLeftOut() {
        var askedToName: [pid_t] = []
        let activity = AudioActivity.of([Process(object: 1, pid: 410, isUsingMicrophone: true, isPlaying: true),
                                         Process(object: 2, pid: 412, isUsingMicrophone: true, isPlaying: true),
                                         Process(object: 3, pid: nil, isUsingMicrophone: true, isPlaying: false)],
                                        naming: { pid in
                                            askedToName.append(pid)
                                            return pid == 410 ? "Meetings" : nil
                                        },
                                        devicesInTheInputListOf: { _ in [self.builtInMicrophone] })
        XCTAssertEqual(askedToName, [410, 412])
        XCTAssertEqual(activity.usingMicrophone, ["Meetings"], "no name is made up for the process that could not be named")
        XCTAssertEqual(activity.playing, ["Meetings"])
        XCTAssertEqual(activity.soundInputs?.map(\.app), ["Meetings"])
    }

    func testAProcessThatNeitherListensNorPlaysIsNotNamed() {
        let activity = AudioActivity.of([Process(object: 1, pid: 410, isUsingMicrophone: false, isPlaying: false)],
                                        naming: { _ in
                                            XCTFail("nothing to name")
                                            return "Meetings"
                                        },
                                        devicesInTheInputListOf: { _ in [] })
        XCTAssertEqual(activity.usingMicrophone, [])
        XCTAssertEqual(activity.playing, [])
    }
}
