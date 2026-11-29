#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
page=docs/how-it-works.md
rules=core/crates/sapiens-domain/src/judge
SECONDS_IN_A_MINUTE=60
failed=0

threshold() {
    value=$(sed -n "s/^\(pub(super) \)\{0,1\}const $2: [a-z0-9]* = \([0-9._]*\);\$/\2/p" "$rules/$1.rs")
    if [ -z "$value" ]; then
        echo "error: $rules/$1.rs no longer holds the threshold $2, which $page states." >&2
        exit 1
    fi
    printf '%s' "${value%.0}"
}

as_a_percentage() { awk -v share="$1" 'BEGIN { printf "%d%%", share * 100 }'; }

row_says() {
    if ! grep -F "| $1 |" "$page" | grep -qF "$2"; then
        echo "error: the row \"$1\" of the thresholds in $page does not say \"$2\", which is what the rules hold." >&2
        failed=1
    fi
}

row_says 'Use is judged over' "$(threshold history SECONDS_IN_A_MINUTE) seconds"
row_says 'History kept second by second' "$(threshold history HISTORY_SECONDS) seconds"
row_says 'No app has focus from' "$(threshold focus SECONDS_WITHOUT_INPUT_BEFORE_NO_APP_HAS_FOCUS) seconds without input"
row_says 'Busy' "$(threshold sample BUSY_FROM_PERCENT_OF_ONE_CORE)% of one core"
row_says 'Working' "$(threshold usage BUSY_SECONDS_TO_BE_WORKING) busy seconds"
row_says 'A window is "usable" from' "$(threshold sample SHORTEST_USABLE_SIDE_POINTS) points"
row_says 'A floating window is "prominent" from' "$(threshold sample SHORTEST_PROMINENT_SIDE_POINTS) points"
row_says 'Hiding counts after' "$(threshold ai HIDING_HOLD_SECONDS) seconds"
row_says 'Listening counts after' "$(threshold ai LISTENING_HOLD_SECONDS) seconds"
row_says 'An AI tool known by its name counts once it has been in use (not idle) for' "$(threshold ai AI_TOOL_NOT_IDLE_HOLD_SECONDS) seconds"
row_says 'Reacting counts after the flag has shown for' "$(threshold ai REACTION_HOLD_SECONDS) seconds"
row_says 'Hiding while following counts after' "$(threshold ai HIDING_WHILE_FOLLOWING_HOLD_SECONDS) seconds"
row_says 'Hiding and AI use are "together" within' "$(($(threshold history TOGETHER_WITHIN_SECONDS) / SECONDS_IN_A_MINUTE)) minutes"
row_says 'A reaction needs' "$(threshold reaction ENOUGH_SECONDS_OF_EACH_KIND) seconds of each kind"
row_says 'A reaction needs' "$(threshold reaction ENOUGH_ANSWERED_BURSTS) answered bursts"
row_says 'A reaction needs' "$(as_a_percentage "$(threshold reaction LEAST_ACTIVE_SHARE_AFTER_INPUT)") of following seconds"
row_says 'A reaction needs' "$(threshold reaction LEAST_RATIO_TO_THE_SHARE_OTHERWISE) times the baseline"
row_says '"Just after" input means within' "$(threshold reaction SECONDS_JUST_AFTER_INPUT) seconds"

exit "$failed"
