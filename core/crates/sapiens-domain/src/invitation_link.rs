// SPDX-License-Identifier: AGPL-3.0-only
const APP_LINK_START: &str = "sapiens://invite/";
const WEB_LINK_START: &str = "https://";
const JOIN_PAGE: &str = "/join/#";

pub fn link_the_interviewer_sends(site: &str, payload: &str) -> String {
    format!("{WEB_LINK_START}{site}{JOIN_PAGE}{payload}")
}

pub fn link_that_opens_the_app(payload: &str) -> String {
    format!("{APP_LINK_START}{payload}")
}

pub fn payload_of(link: &str) -> Option<&str> {
    let payload = link.strip_prefix(APP_LINK_START).or_else(|| payload_after_the_join_page(link))?;
    (!payload.is_empty()).then_some(payload)
}

fn payload_after_the_join_page(link: &str) -> Option<&str> {
    let (site, payload) = link.strip_prefix(WEB_LINK_START)?.split_once(JOIN_PAGE)?;
    (!site.is_empty()).then_some(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_forms_are_built_as_the_format_states() {
        assert_eq!(link_the_interviewer_sends("sapiens.example", "abc"), "https://sapiens.example/join/#abc");
        assert_eq!(link_that_opens_the_app("abc"), "sapiens://invite/abc");
    }

    #[test]
    fn the_payload_is_read_back_from_either_form() {
        assert_eq!(payload_of("https://sapiens.example/join/#abc"), Some("abc"));
        assert_eq!(payload_of("sapiens://invite/abc"), Some("abc"));
    }

    #[test]
    fn anything_that_is_not_one_of_the_two_forms_has_no_payload() {
        let not_links = [
            "",
            "abc",
            "sapiens://invite/",
            "sapiens://report/abc",
            "https://sapiens.example/join/#",
            "https://sapiens.example/join/abc",
            "https:///join/#abc",
            "http://sapiens.example/join/#abc",
        ];
        for link in not_links {
            assert_eq!(payload_of(link), None, "{link}");
        }
    }
}
