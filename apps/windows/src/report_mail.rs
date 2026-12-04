// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt::Write;

use sapiens_domain::Invitation;

const LINE_ENDING_OF_MAIL: &str = "\r\n";
const PARAGRAPH_BREAK: &str = "\n\n";
const PATH_OF_THE_REPORT_PAGE_ON_THE_SITE: &str = "report/";
const THE_PAGE_BELOW: &str = "the page below";
const THE_PAGE_WHEN_ITS_ADDRESS_IS_NOT_KNOWN: &str = "Sapiens' report page";

pub fn report_page_on(site_address: Option<&str>) -> Option<String> {
    site_address.map(|site| format!("{}/{PATH_OF_THE_REPORT_PAGE_ON_THE_SITE}", site.trim_end_matches('/')))
}

pub fn subject(invitation: &Invitation) -> String {
    format!("Sapiens report: {}", title_on_one_line(invitation))
}

pub fn body(invitation: &Invitation, file_name: &str, report_page: Option<&str>) -> String {
    let which_file_it_is = format!(
        "The Sapiens report of my session for {} is the file {file_name}. It is sealed so that only you can open it.",
        title_on_one_line(invitation)
    );
    let paragraphs = match report_page {
        Some(address) => vec![which_file_it_is, how_to_read_it_on(THE_PAGE_BELOW), address.to_string()],
        None => vec![which_file_it_is, how_to_read_it_on(THE_PAGE_WHEN_ITS_ADDRESS_IS_NOT_KNOWN)],
    };
    paragraphs.join(PARAGRAPH_BREAK)
}

fn how_to_read_it_on(the_page: &str) -> String {
    format!(
        "To read it, open {the_page} in the browser you made the invitation in, and choose that file there. \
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
