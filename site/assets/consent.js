// SPDX-License-Identifier: AGPL-3.0-only
export function howTheReportTravels(invitation) {
  return `When the session ends, Sapiens saves a report as a file on your computer. You read it first, and then you send it to ${invitation.interviewer}. Nothing is sent while the session runs.`;
}

export function declineAdvice(invitation) {
  return `Reply to ${invitation.interviewer} before the interview and say so. What happens instead is for ${invitation.company} to decide with you.`;
}
