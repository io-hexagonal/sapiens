// SPDX-License-Identifier: AGPL-3.0-only
import { endOfSession } from "./local-time.js";

const LINE_ENDING = "\r\n";
const MOST_BYTES_ON_A_LINE = 75;
const PUNCTUATION_OF_A_TIMESTAMP = /[-:]|\.\d+/g;
const CHARACTERS_A_FILE_NAME_CANNOT_HOLD = /[\\/:*?"<>|\u0000-\u001f]/g;

export function calendarFile({ invitation, link, description, createdAt }) {
  const startsAt = new Date(invitation.startsAt);
  const endsAt = endOfSession(startsAt, invitation.minutes);
  const lines = [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    "PRODID:-//Sapiens//Invitation//EN",
    "CALSCALE:GREGORIAN",
    "METHOD:PUBLISH",
    "BEGIN:VEVENT",
    `UID:${invitation.id}@sapiens`,
    `DTSTAMP:${calendarTimestamp(createdAt)}`,
    `DTSTART:${calendarTimestamp(startsAt)}`,
    `DTEND:${calendarTimestamp(endsAt)}`,
    `SUMMARY:${escapedText(`${invitation.title}, ${invitation.company}`)}`,
    `DESCRIPTION:${escapedText(description)}`,
    `URL:${link}`,
    "END:VEVENT",
    "END:VCALENDAR",
  ];
  return lines.map(foldedLine).join(LINE_ENDING) + LINE_ENDING;
}

export function addressHoldingCalendarFile(file) {
  return `data:text/calendar;charset=utf-8,${encodeURIComponent(file)}`;
}

export function calendarFileName(invitation) {
  const safeTitle = invitation.title.replace(CHARACTERS_A_FILE_NAME_CANNOT_HOLD, " ").trim();
  return `${safeTitle || "Interview"}.ics`;
}

function calendarTimestamp(moment) {
  return moment.toISOString().replace(PUNCTUATION_OF_A_TIMESTAMP, "");
}

function escapedText(text) {
  return text
    .replaceAll("\\", "\\\\")
    .replaceAll(";", "\\;")
    .replaceAll(",", "\\,")
    .replaceAll(/\r\n|\r|\n/g, "\\n");
}

function foldedLine(line) {
  const encoder = new TextEncoder();
  const pieces = [];
  let piece = "";
  let bytesInPiece = 0;
  for (const character of line) {
    const bytesInCharacter = encoder.encode(character).length;
    if (bytesInPiece + bytesInCharacter > MOST_BYTES_ON_A_LINE) {
      pieces.push(piece);
      piece = " ";
      bytesInPiece = 1;
    }
    piece += character;
    bytesInPiece += bytesInCharacter;
  }
  pieces.push(piece);
  return pieces.join(LINE_ENDING);
}
