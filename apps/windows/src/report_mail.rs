// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt::Write;

use sapiens_domain::Invitation;

const LINE_ENDING_OF_MAIL: &str = "\r\n";
const PARAGRAPH_BREAK: &str = "\n\n";
const THE_PAGE_BELOW: &str = "the page below";
const THE_PAGE_WHEN_ITS_ADDRESS_IS_NOT_KNOWN: &str = "Sapiens' report page";

pub fn subject(invitation: &Invitation) -> String {
    format!("Sapiens report: {}", title_on_one_line(invitation))
}

pub fn body(invitation: &Invitation, file_name: &str, report_page: Option<&str>) -> String {
    let what_is_attached = format!(
        "The Sapiens report of my session for {} is attached, as {file_name}. It is sealed so that only you can open it.",
        title_on_one_line(invitation)
    );
    let paragraphs = match report_page {
        Some(address) => vec![what_is_attached, how_to_read_it_on(THE_PAGE_BELOW), address.to_string()],
        None => vec![what_is_attached, how_to_read_it_on(THE_PAGE_WHEN_ITS_ADDRESS_IS_NOT_KNOWN)],
    };
    paragraphs.join(PARAGRAPH_BREAK)
}

fn how_to_read_it_on(the_page: &str) -> String {
    format!(
        "To read it, open {the_page} in the browser you made the invitation in, and choose the attached file there. \
         In any other browser the page asks for the reading key you saved when you made the invitation."
    )
}

pub fn draft_link(invitation: &Invitation, file_name: &str, report_page: Option<&str>) -> String {
    let body = body(invitation, file_name, report_page).replace('\n', LINE_ENDING_OF_MAIL);
    format!(
        "mailto:{}?subject={}&body={}",
        invitation.interviewer_email().as_str(),
        percent_encoded(&subject(invitation)),
        percent_encoded(&body)
    )
}

fn title_on_one_line(invitation: &Invitation) -> String {
    invitation.title().chars().map(|character| if character.is_control() { ' ' } else { character }).collect()
}

fn percent_encoded(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
