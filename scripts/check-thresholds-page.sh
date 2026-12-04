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

says() { grep -qE "(^|[^0-9.])$1(\\.?[^0-9.]|\\.?\$)"; }

refuses_a_value_that_only_ends_or_starts_the_one_written() {
    ! printf '| A rule | 120 seconds |\n' | says '20 seconds' \
        && ! printf '| A rule | 12%% of one core |\n' | says '2% of one core' \
        && ! printf '| A rule | 40 |\n' | says '4' \
        && ! printf '| A rule | 4.5 |\n' | says '4' \
        && printf '| A rule | 5 minutes. Connections |\n' | says '5 minutes' \
        && printf '| A rule | 120 seconds |\n' | says '120 seconds' \
        && printf '| A rule | 15 seconds of each kind, 4 answered bursts |\n' | says '4 answered bursts'
}

if ! refuses_a_value_that_only_ends_or_starts_the_one_written; then
    echo "error: this check takes a number for another that ends or starts with it." >&2
    exit 1
fi

row_says() {
    if ! grep -F "| $1 |" "$page" | says "$2"; then
        echo "error: the row \"$1\" of the thresholds in $page does not say \"$2\", which is what the rules hold." >&2
        failed=1
    fi
}

text_says() {
    if ! grep -qF "$1" "$page"; then
        echo "error: $page does not say \"$1\", which is what the rules hold." >&2
        failed=1
    fi
}

row_says 'Use is judged over' "$(threshold history SECONDS_IN_A_MINUTE) seconds"
row_says 'History kept second by second' "$(threshold history MOST_SECONDS_OF_HISTORY) seconds"
row_says 'No app has focus from' "$(threshold focus FEWEST_SECONDS_WITHOUT_INPUT_BEFORE_NO_APP_HAS_FOCUS) seconds without input"
row_says 'Busy' "$(threshold sample LEAST_PERCENT_OF_ONE_CORE_TO_BE_BUSY)% of one core"
row_says 'Working' "$(threshold usage FEWEST_BUSY_SECONDS_TO_BE_WORKING) busy seconds"
row_says 'A window is "usable" from' "$(threshold sample SHORTEST_USABLE_SIDE_POINTS) points"
row_says 'A floating window is "prominent" from' "$(threshold sample SHORTEST_PROMINENT_SIDE_POINTS) points"
row_says 'Hiding counts after' "$(threshold ai FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS) seconds"
row_says 'Listening counts after' "$(threshold ai FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS) seconds"
row_says 'An AI tool known by its name counts once it has been in use (not idle) for' "$(threshold ai FEWEST_SECONDS_AN_AI_TOOL_IS_IN_USE_BEFORE_IT_COUNTS) seconds"
row_says 'Reacting counts after the flag has shown for' "$(threshold ai FEWEST_SECONDS_REACTING_BEFORE_IT_COUNTS) seconds"
row_says 'Hiding while following counts after' "$(threshold ai FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS) seconds"
row_says 'Hiding and AI use are "together" within' "$(($(threshold history LONGEST_SECONDS_APART_TO_BE_TOGETHER) / SECONDS_IN_A_MINUTE)) minutes"
row_says 'A reaction needs' "$(threshold reaction FEWEST_SECONDS_OF_EACH_KIND) seconds of each kind"
row_says 'A reaction needs' "$(threshold reaction FEWEST_ANSWERED_BURSTS) answered bursts"
row_says 'A reaction needs' "$(as_a_percentage "$(threshold reaction LEAST_ACTIVE_SHARE_AFTER_INPUT)") of following seconds"
row_says 'A reaction needs' "$(threshold reaction LEAST_RATIO_TO_THE_SHARE_OTHERWISE) times the baseline"
row_says '"Just after" input means within' "$(threshold reaction SECONDS_JUST_AFTER_INPUT) seconds"
row_says 'Evidence says how long ago hidden windows were last on screen after' "$(threshold ai LONGEST_SECONDS_SINCE_IT_HID_LEFT_UNSAID) seconds"
row_says 'Recent destinations shown per app' "$(threshold history MOST_DESTINATIONS_SHOWN)"
row_says 'A camera or a sound input is stated once it was in use for' "$(threshold devices SHORTEST_STATED_DEVICE_SECONDS) seconds"
text_says "was in use (not idle) for $(threshold ai FEWEST_SECONDS_AN_AI_TOOL_IS_IN_USE_BEFORE_IT_COUNTS) seconds or more"
text_says "\"Together\" is within $(threshold history LONGEST_SECONDS_APART_TO_BE_TOGETHER) seconds"

programs_listed=$(sed -n 's/^const PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE: &\[&str\] = &\["\([^"]*\)"\];$/\1/p' core/crates/sapiens-domain/src/listed/face_and_voice_programs.rs)
if [ -z "$programs_listed" ]; then
    echo "error: listed/face_and_voice_programs.rs no longer lists one program made to change a face or a voice, which $page names as the only one." >&2
    exit 1
fi
text_says "It holds $programs_listed, and no other"

exit "$failed"
