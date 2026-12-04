// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{Connections, NetworkFeed};

#[derive(Debug, Default)]
pub struct WindowsNetworkFeed;

impl WindowsNetworkFeed {
    pub fn new() -> Self {
        Self
    }
}

impl NetworkFeed for WindowsNetworkFeed {
    fn is_network_visible(&mut self) -> bool {
        false
    }

    fn drain(&mut self) -> Connections {
        Connections::default()
    }
}
