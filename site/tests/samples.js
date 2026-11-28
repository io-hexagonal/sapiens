// SPDX-License-Identifier: AGPL-3.0-only
export function sampleInvitation(changes = {}) {
  return {
    version: 1,
    id: "q3J8m0Yw2bq1sVfXkT9cUA",
    company: "Northwind",
    interviewer: "Dana Okafor",
    title: "Senior engineer interview",
    startsAt: "2026-12-04T10:00:00Z",
    minutes: 45,
    policy: "notAllowed",
    level: "standard",
    ...changes,
  };
}

export function sampleFinding(changes = {}) {
  return {
    level: "hiddenAssistant",
    label: "Likely hidden AI assistant",
    isWithinPolicy: false,
    evidence: [
      { seen: "Contacted listed AI services", measure: "OpenAI, Deepgram" },
      { seen: "Had windows that screen capture cannot see", measure: "28m 10s" },
      { seen: "Not signed by any developer", measure: null },
    ],
    ...changes,
  };
}

export function sampleApp(changes = {}) {
  return {
    name: "Helper",
    usage: "background",
    usageLabel: "Background activity",
    secondsByUsage: [{ usage: "background", label: "Background activity", seconds: 1860 }],
    microphoneSeconds: 1802,
    finding: sampleFinding(),
    ...changes,
  };
}

export function sampleSession(changes = {}) {
  return {
    startedAt: "2026-12-04T10:02:11Z",
    endedAt: "2026-12-04T10:45:00Z",
    endedBy: "schedule",
    isRehearsal: false,
    secondsCovered: 2569,
    ...changes,
  };
}

export function sampleReport(changes = {}) {
  return {
    version: 1,
    invitation: sampleInvitation(),
    session: sampleSession(),
    notCovered: [{ what: "A second display", detail: "Connected. What it shows cannot be known." }],
    apps: [sampleApp()],
    timeline: [
      { app: "Meeting", fromSecond: 0, toSecond: 131 },
      { app: "Editor", fromSecond: 131, toSecond: 2569 },
    ],
    ...changes,
  };
}

export function without(object, field) {
  const copy = { ...object };
  delete copy[field];
  return copy;
}
