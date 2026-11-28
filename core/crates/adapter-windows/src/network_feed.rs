// SPDX-License-Identifier: AGPL-3.0-only

//! New network connections, each with the app that opened it.
//!
//! This is the port with the most to decide. The rules need, for every new connection, the
//! app that opened it and the name it asked for (the address alone is far less useful: the
//! list of AI services is a list of names). On Windows that calls for an observer with more
//! privilege than an ordinary program has, and choosing it is an open design question for
//! whoever picks this up. Whatever is chosen must only observe: it never blocks a
//! connection and never reads what is sent.
//!
//! Until it exists, this adapter says it is not receiving. The rules turn that into the
//! note "connections cannot be observed", so nobody mistakes "nothing seen" for "nothing there".

use std::collections::BTreeMap;

use sapiens_domain::ConnectionBurst;
use sapiens_ports::driven::NetworkFeed;

/// Observes new connections on Windows. Not written yet: says so, by not receiving.
#[derive(Debug, Default)]
pub struct WindowsNetworkFeed;

impl WindowsNetworkFeed {
    pub fn new() -> Self {
        Self
    }
}

impl NetworkFeed for WindowsNetworkFeed {
    fn is_receiving(&mut self) -> bool {
        false
    }

    fn drain(&mut self) -> BTreeMap<String, ConnectionBurst> {
        BTreeMap::new()
    }
}
