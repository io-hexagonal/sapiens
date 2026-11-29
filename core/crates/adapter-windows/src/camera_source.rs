// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::Camera;
use sapiens_ports::driven::CameraSource;

#[derive(Debug, Default)]
pub struct WindowsCameraSource;

impl WindowsCameraSource {
    pub fn new() -> Self {
        Self
    }
}

impl CameraSource for WindowsCameraSource {
    fn cameras(&mut self) -> Vec<Camera> {
        Vec::new()
    }
}
