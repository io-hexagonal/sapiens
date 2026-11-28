export const meta = {
  name: 'five-axis-review',
  description: 'Adversarial code review on five axes (DRY, scope, naming, architecture, comments), as specified in docs/review.md; every finding is challenged by a second agent',
  whenToUse: 'After a wave of changes, before a release, or when asked to review the repository. Pass paths as args to review only part of the tree.',
  phases: [
    { title: 'Review', detail: 'one reviewer per axis' },
    { title: 'Challenge', detail: 'one challenger per axis tries to refute each finding' },
  ],
}

const AXES = [
  { key: 'dry', heading: '1. DRY' },
  { key: 'scope', heading: '2. Scope' },
  { key: 'naming', heading: '3. Naming' },
  { key: 'architecture', heading: '4. Architecture' },
  { key: 'comments', heading: '5. Comments' },
]

const paths = Array.isArray(args) ? args : typeof args === 'string' && args.trim() ? [args.trim()] : []
const SCOPE = paths.length
  ? `Review only these paths (and what they depend on, as far as needed to judge them): ${paths.join(', ')}.`
  : 'Review the whole repository: every language in it.'

const SETUP = `
You are taking part in a code review of the repository in the current working directory. The review is specified in docs/review.md. Read that page first, in full: its "Rules for every reviewer" bind you, and its sections on the axes say exactly what to look for and what a finding must contain. Then read docs/architecture.md and docs/conventions.md, which say what the code is supposed to be.

${SCOPE}

This is read-only. Change no file in the repository; scratch work goes under /tmp. If the shell's grep behaves oddly, use /usr/bin/grep.
`

const FINDINGS = {
  type: 'object',
  properties: {
    summary: { type: 'string', description: 'Two or three sentences: the state of the code on this axis.' },
    findings: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          id: { type: 'string', description: 'Short stable id, such as scope-1.' },
          severity: { type: 'string', enum: ['high', 'medium', 'low'] },
          location: { type: 'string', description: 'Repo-relative files with line numbers.' },
          title: { type: 'string', description: 'The problem in one sentence.' },
          detail: { type: 'string', description: 'What exactly is wrong, with the evidence read.' },
          fix: { type: 'string', description: 'The concrete change recommended.' },
        },
        required: ['id', 'severity', 'location', 'title', 'detail', 'fix'],
      },
    },
  },
  required: ['summary', 'findings'],
}

const VERDICTS = {
  type: 'object',
  properties: {
    verdicts: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          id: { type: 'string' },
          stands: { type: 'boolean', description: 'True only if the code confirms the finding and acting on it would improve the code.' },
          reason: { type: 'string', description: 'What was read that confirms or refutes it, and any correction to the proposed fix.' },
        },
        required: ['id', 'stands', 'reason'],
      },
    },
    missed: { type: 'string', description: 'Anything important on this axis that the reviewer overlooked, with file and line. Empty if nothing.' },
  },
  required: ['verdicts', 'missed'],
}

const results = await pipeline(
  AXES,
  axis =>
    agent(
      `${SETUP}\nYou are the reviewer for the axis "${axis.heading}" of docs/review.md. Do what that section says, for that axis only. Report at most 20 findings, the most important first; if you found more, say in the summary how many you left out and of what kind.`,
      { label: `review:${axis.key}`, phase: 'Review', schema: FINDINGS, agentType: 'general-purpose' },
    ),
  (review, axis) => {
    if (!review) return { axis: axis.heading, summary: 'The reviewer returned nothing.', confirmed: [], rejected: [], missed: '' }
    if (!review.findings.length) return { axis: axis.heading, summary: review.summary, confirmed: [], rejected: [], missed: '' }
    return agent(
      `${SETUP}\nYou are the challenger for the axis "${axis.heading}" of docs/review.md. Another reviewer reported the findings below. Do what the section "The challenge" says: open the cited files and try to refute each finding. If you are not sure, it does not stand. Then name anything important on this axis that was overlooked.\n\nThe findings:\n${JSON.stringify(review.findings, null, 2)}`,
      { label: `challenge:${axis.key}`, phase: 'Challenge', schema: VERDICTS, agentType: 'general-purpose' },
    ).then(check => {
      const verdictById = new Map(((check && check.verdicts) || []).map(verdict => [verdict.id, verdict]))
      const confirmed = []
      const rejected = []
      for (const finding of review.findings) {
        const verdict = verdictById.get(finding.id)
        if (verdict && verdict.stands) confirmed.push({ ...finding, challenge: verdict.reason })
        else rejected.push({ id: finding.id, title: finding.title, location: finding.location, why: verdict ? verdict.reason : 'The challenger gave no verdict, so the finding is not treated as confirmed.' })
      }
      return { axis: axis.heading, summary: review.summary, confirmed, rejected, missed: check ? check.missed : 'The challenger returned nothing, so no finding on this axis was independently confirmed.' }
    })
  },
)

const done = results.filter(Boolean)
if (done.length < AXES.length) log(`${AXES.length - done.length} of ${AXES.length} axes did not complete and are missing from the result.`)
for (const axis of done) log(`${axis.axis}: ${axis.confirmed.length} confirmed, ${axis.rejected.length} rejected`)
return done
