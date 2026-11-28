<!-- zoner:begin -->
## Zoner architecture checks

Zoner checks this repository against its architecture and rules through the `zoner` MCP server.

- Before adding a file or an import that crosses modules or layers, call `zoner_architecture` to see the roles and which dependencies are allowed.
- After every edit, call `zoner_check` with `paths` set to the files you changed, and apply each finding's FIX before you move on.
- When a finding or its fix is unclear, call `zoner_explain` with the finding's `diagnostic_fingerprint` or its `rule_id`.
- When no architecture is captured yet, or the user asks to set up or update it, follow the zoner-architecture skill: it works through `zoner_capture` and `zoner_accept`, and the user accepts the result. Never run `zoner init`, `zoner rules prove` or `zoner rules attest` yourself, and never edit `.zoner/`.
- If the MCP server is not available, run `zoner check --format agent <paths>` in a shell instead.

This block is managed by `zoner setup`; edits between the zoner markers are replaced when it runs again.
<!-- zoner:end -->

## Code review

Reviews of this repository follow `docs/review.md`: five axes (DRY, scope, naming, architecture, comments), with every finding challenged by a second reviewer. Run it as the saved workflow `five-axis-review` (in `.claude/workflows/`), which needs multi-agent orchestration: ask for it with "ultracode: run the five-axis-review workflow". A review changes no file.
