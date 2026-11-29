// SPDX-License-Identifier: AGPL-3.0-only
export const MOST_CHARACTERS_OF_AN_EMAIL_ADDRESS = 254;

const NAME = "[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+";
const LABEL = "[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?";
const NAME_AT_A_DOMAIN_WITH_A_DOT = new RegExp(`^${NAME}@${LABEL}(?:\\.${LABEL})+$`);

export function isEmailAddress(value) {
  return typeof value === "string" && value.length <= MOST_CHARACTERS_OF_AN_EMAIL_ADDRESS && NAME_AT_A_DOMAIN_WITH_A_DOT.test(value);
}

export function emailAddress() {
  return (value, path) =>
    isEmailAddress(value)
      ? []
      : [`${path} must be an email address: a name, an @ and a domain with a dot, in at most ${MOST_CHARACTERS_OF_AN_EMAIL_ADDRESS} characters.`];
}
