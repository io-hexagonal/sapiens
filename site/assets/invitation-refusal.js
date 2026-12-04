// SPDX-License-Identifier: AGPL-3.0-only
const SEND_IT_AGAIN = "Open the whole link from the message or calendar invite you were sent. If it still does not open, ask the person who invited you to send it again.";
const MAKE_A_NEW_ONE = "Ask the person who invited you to make a new invitation and send it again.";

const REFUSAL_IN_WORDS = {
  missing: {
    whatIsWrong: "This page shows an invitation, and the link that brought you here did not carry one.",
    whatToDo: SEND_IT_AGAIN,
  },
  unreadable: {
    whatIsWrong: "The invitation in this link could not be read. Part of the link may be missing or changed.",
    whatToDo: SEND_IT_AGAIN,
  },
  browserCannotRead: {
    whatIsWrong: "This browser cannot read invitations.",
    whatToDo: "Open the same link in a current browser.",
  },
  unknownVersion: {
    whatIsWrong: "This invitation was made for a different version of Sapiens.",
    whatToDo: MAKE_A_NEW_ONE,
  },
  invalid: {
    whatIsWrong: "The invitation in this link does not follow the format Sapiens expects, so it was refused.",
    whatToDo: MAKE_A_NEW_ONE,
  },
};

export function invitationRefusalInWords(refusal) {
  return REFUSAL_IN_WORDS[refusal.reason];
}
