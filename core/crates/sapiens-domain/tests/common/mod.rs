// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{Origin, Signature, WindowFact};

pub fn installed() -> Origin {
    Origin { signature: Signature::Developer, ..Origin::default() }
}

pub fn window(app: &str) -> WindowFact {
    WindowFact { app: app.into(), width: 800.0, height: 800.0, ..WindowFact::default() }
}
