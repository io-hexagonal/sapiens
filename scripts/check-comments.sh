#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu

[ "$#" -gt 0 ] || exit 0

exec awk '
function kind_of(path) {
    if (path ~ /\.rs$/) return "rust"
    if (path ~ /\.swift$/) return "swift"
    if (path ~ /\.(js|mjs)$/) return "javascript"
    if (path ~ /\.h$/) return "c"
    if (path ~ /\.xcconfig$/) return "xcconfig"
    if (path ~ /\.css$/) return "css"
    if (path ~ /\.html$/) return "html"
    if (path ~ /\.sh$/) return "shell"
    if (path ~ /\.(yml|yaml)$/) return "yaml"
    if (path ~ /\.toml$/) return "toml"
    if (path ~ /\.gitignore$/) return "gitignore"
    if (path ~ /\.(plist|entitlements)$/) return "xml"
    if (path ~ /\.(json|md|png|jpg|webp|lock)$/ || path ~ /(^|\/)LICENSE$/) return "not read"
    return ""
}

function licence_line_of(kind) {
    if (kind == "css") return "/* SPDX-License-Identifier: AGPL-3.0-only */"
    if (kind == "html") return "<!-- SPDX-License-Identifier: AGPL-3.0-only -->"
    if (kind == "shell" || kind == "yaml") return "# SPDX-License-Identifier: AGPL-3.0-only"
    if (kind == "toml" || kind == "gitignore" || kind == "xml" || kind == "not read") return ""
    return "// SPDX-License-Identifier: AGPL-3.0-only"
}

function refuse(reason) {
    printf "%s:%d: %s\n", FILENAME, FNR, reason
    refused = 1
}

function finish_file() {
    if (checked != "" && licence != "" && lines_read < licence_line_number) {
        printf "%s: the licence line is missing: %s\n", checked, licence
        refused = 1
    }
}

function ends_a_javascript_expression(character) {
    return character ~ /[A-Za-z0-9_$)\]}]/
}

function comment_outside_text(line,    place, length_of_line, character, next_character, rest, closing) {
    length_of_line = length(line)
    place = 1
    while (place <= length_of_line) {
        character = substr(line, place, 1)
        next_character = substr(line, place + 1, 1)
        if (text != "") {
            if (text == "raw") {
                closing = index(substr(line, place), end_of_raw_text)
                if (closing == 0) return 0
                place += closing + length(end_of_raw_text) - 1
                text = ""
                continue
            }
            if (text == "\"\"\"") {
                if (character == "\\") { place += 2; continue }
                if (substr(line, place, 3) == "\"\"\"") { text = ""; place += 3; continue }
                place += 1
                continue
            }
            if (text == "regex") {
                if (character == "\\") { place += 2; continue }
                if (character == "[") is_in_a_class = 1
                else if (character == "]") is_in_a_class = 0
                else if (character == "/" && !is_in_a_class) { text = ""; last_significant = ")" }
                place += 1
                continue
            }
            if (character == "\\") { place += 2; continue }
            if (character == text) { text = ""; last_significant = ")" }
            place += 1
            continue
        }
        if (character == "/" && (next_character == "/" || next_character == "*")) return place
        if (character == "\"") {
            if (kind == "swift" && substr(line, place, 3) == "\"\"\"") { text = "\"\"\""; place += 3; continue }
            text = "\""
            place += 1
            continue
        }
        if (kind == "rust" && character == "r" && substr(line, place) ~ /^r#*"/ && last_character !~ /[A-Za-z0-9_]/) {
            rest = substr(line, place + 1)
            match(rest, /^#*/)
            end_of_raw_text = "\"" substr(rest, 1, RLENGTH)
            text = "raw"
            place += RLENGTH + 2
            continue
        }
        if (kind == "rust" && character == "\047") {
            rest = substr(line, place)
            if (match(rest, /^\047(\\[^\047]+|\\\047|[^\\\047])\047/)) { place += RLENGTH; continue }
            place += 1
            continue
        }
        if ((kind == "javascript" || kind == "css" || kind == "html") && character == "\047") { text = "\047"; place += 1; continue }
        if (kind == "javascript" && character == "`") { text = "`"; place += 1; continue }
        if (kind == "javascript" && character == "/" && !ends_a_javascript_expression(last_significant)) {
            text = "regex"
            is_in_a_class = 0
            place += 1
            continue
        }
        if (character !~ /[ \t]/) last_significant = character
        last_character = character
        place += 1
    }
    if (text == "\"" && kind != "rust") text = ""
    if (text == "\047" || text == "regex") text = ""
    return 0
}

FNR == 1 {
    finish_file()
    checked = FILENAME
    kind = kind_of(FILENAME)
    licence = licence_line_of(kind)
    licence_line_number = (kind == "shell" || kind == "html") ? 2 : 1
    lines_read = 0
    text = ""
    last_significant = ""
    last_character = ""
    is_in_a_required_section = 0
    is_in_a_reason_for_unsafe = 0
    is_in_a_script = 0
    may_hold_unsafe = (FILENAME ~ /(^|\/)adapter-windows\/src\/win32\/[^\/]+\.rs$/)
}

{ lines_read = FNR }

kind == "" {
    if (FNR == 1) refuse("a file of a kind this check does not know: say in scripts/check-comments.sh which comments it may carry")
    next
}

kind == "not read" { next }

licence != "" && FNR == licence_line_number {
    if ($0 != licence) refuse("this line must be the licence line and nothing else: " licence)
    next
}

kind == "shell" && FNR == 1 {
    if ($0 !~ /^#!/) refuse("the first line of a shell script is its shebang")
    next
}

kind == "html" && FNR == 1 { next }

kind == "shell" || kind == "yaml" || kind == "toml" || kind == "gitignore" {
    if ($0 ~ /^[ \t]*#/ && !(kind == "shell" && $0 ~ /^[ \t]*# shellcheck [a-z-]+=[^#]*$/)) {
        refuse("a comment that is not the licence line or what a tool requires")
        next
    }
    stripped = $0
    gsub(/"([^"\\]|\\.)*"/, "", stripped)
    gsub(/\047[^\047]*\047/, "", stripped)
    if (kind == "gitignore") next
    if (stripped ~ (kind == "toml" ? "#" : "[ \t]#") && stripped !~ /^[^\047]*\047[^\047]*$/) {
        refuse("a comment at the end of a line")
    }
    next
}

kind == "xml" {
    if ($0 ~ /<!--/) refuse("a comment")
    next
}

kind == "html" {
    if ($0 ~ /<!--/) { refuse("a comment that is not the licence line"); next }
}

kind == "css" || kind == "html" {
    stripped = $0
    gsub(/"[^"]*"/, "", stripped)
    if (stripped ~ /\/\*/) refuse("a comment that is not the licence line")
    if (kind == "html") {
        if (stripped ~ /<script/) is_in_a_script = 1
        gsub(/\047[^\047]*\047/, "", stripped)
        if (is_in_a_script && stripped ~ /\/\//) refuse("a comment in a script of the page")
        if (stripped ~ /<\/script>/) is_in_a_script = 0
    }
    next
}

kind == "rust" && text == "" {
    trimmed = $0
    sub(/^[ \t]+/, "", trimmed)
    if (trimmed == "/// # Errors" || trimmed == "/// # Safety") { is_in_a_required_section = 1; next }
    if (is_in_a_required_section && trimmed ~ /^\/\/\/( |$)/ && trimmed !~ /^\/\/\/ [#] /) next
    is_in_a_required_section = 0
    if (may_hold_unsafe) {
        if (trimmed ~ /^\/\/ SAFETY: [^ ]/) { is_in_a_reason_for_unsafe = 1; is_under_a_reason_for_unsafe = 0; next }
        if (is_in_a_reason_for_unsafe && !is_under_a_reason_for_unsafe && trimmed ~ /^\/\/ [^ ]/) next
        if (is_in_a_reason_for_unsafe) {
            is_under_a_reason_for_unsafe = 1
            if ($0 ~ /(^|[^A-Za-z0-9_])unsafe[ \t]*\{/) is_in_a_reason_for_unsafe = 0
            else if ($0 ~ /[;{}][ \t]*$/) {
                refuse("the statement under a SAFETY reason must open the unsafe block it speaks for")
                is_in_a_reason_for_unsafe = 0
            }
        }
    } else is_in_a_reason_for_unsafe = 0
}

{
    if (text == "" && $0 !~ /["\047`\/]/) {
        if ($0 ~ /[^ \t]/) { last_character = substr($0, length($0), 1); last_significant = last_character }
        next
    }
    if (comment_outside_text($0)) refuse("a comment that is not the licence line or what a tool requires")
    last_character = ""
}

END {
    finish_file()
    exit refused
}
' "$@"
