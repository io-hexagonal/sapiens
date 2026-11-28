// SPDX-License-Identifier: AGPL-3.0-only

//! Small pieces of wording shared by the rules.

/// "" for one, "s" for any other count.
pub(super) fn plural(count: u32) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_is_singular() {
        assert_eq!(plural(1), "");
        assert_eq!(plural(0), "s");
        assert_eq!(plural(2), "s");
    }
}
