// SPDX-License-Identifier: AGPL-3.0-only
import { FEWEST_MINUTES, MOST_CHARACTERS_SHOWN, MOST_MINUTES, createInvitation, fieldsThatBreakTheFormat } from "./invitation.js";

const FROM_ONE_CHARACTER_TO_THE_MOST = `needs 1 to ${MOST_CHARACTERS_SHOWN} characters.`;

const PROBLEM_WITH_EACH_FIELD = {
  interviewer: { answers: ["interviewer"], message: `Your name ${FROM_ONE_CHARACTER_TO_THE_MOST}` },
  interviewerEmail: { answers: ["email"], message: "Your email needs an address the report can be sent to, written like name@company.com." },
  company: { answers: ["company"], message: `Company ${FROM_ONE_CHARACTER_TO_THE_MOST}` },
  logo: { answers: ["logo"], message: "Company logo could not be used. Choose another image, or remove it." },
  title: { answers: ["title"], message: `Interview ${FROM_ONE_CHARACTER_TO_THE_MOST}` },
  startsAt: { answers: ["date", "time"], message: "Date and start time need a day and a time that exist." },
  minutes: { answers: ["minutes"], message: `Length in minutes needs a whole number from ${FEWEST_MINUTES} to ${MOST_MINUTES}.` },
  policy: { answers: ["policy"], message: "Choose whether the candidate may use AI tools." },
  level: { answers: ["level"], message: "Choose how much Sapiens should see." },
  reportKey: { answers: [], message: "This browser could not make the key that seals the report. Try again, or use another browser." },
};

export function invitationFromAnswers(answers, reportKey, fillWithRandomBytes) {
  const startsAt = new Date(`${answers.date}T${answers.time}`);
  if (Number.isNaN(startsAt.getTime()) || localDateAndTimeOf(startsAt) !== `${answers.date}T${answers.time}`) {
    return notMade(["startsAt"]);
  }
  const invitation = createInvitation(
    {
      company: answers.company.trim(),
      logo: answers.logo === undefined || answers.logo === "" ? null : answers.logo,
      interviewer: answers.interviewer.trim(),
      interviewerEmail: answers.email.trim(),
      title: answers.title.trim(),
      startsAt,
      minutes: Number(answers.minutes),
      policy: answers.policy,
      level: answers.level,
      reportKey,
    },
    fillWithRandomBytes,
  );
  const fieldsWithAProblem = fieldsThatBreakTheFormat(invitation);
  return fieldsWithAProblem.length === 0 ? { invitation, problems: [] } : notMade(fieldsWithAProblem);
}

function localDateAndTimeOf(moment) {
  const date = [String(moment.getFullYear()).padStart(4, "0"), twoDigits(moment.getMonth() + 1), twoDigits(moment.getDate())].join("-");
  return `${date}T${twoDigits(moment.getHours())}:${twoDigits(moment.getMinutes())}`;
}

function twoDigits(number) {
  return String(number).padStart(2, "0");
}

function notMade(fieldsWithAProblem) {
  return { invitation: null, problems: fieldsWithAProblem.map((field) => PROBLEM_WITH_EACH_FIELD[field]) };
}
