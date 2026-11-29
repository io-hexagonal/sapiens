#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu
check="$(dirname "$0")/check-comments.sh"
samples=${1:?"usage: sh scripts/try-the-comment-check.sh <an empty folder to write samples into>"}
where_unsafe_is_allowed=adapter-windows/src/win32
mkdir -p "$samples/accepted/$where_unsafe_is_allowed" "$samples/refused/$where_unsafe_is_allowed"

licence='SPDX-License-Identifier: AGPL-3.0-only'
quote="'"

sample() {
    path="$samples/$1"
    shift
    printf '%s\n' "$@" >"$path"
}

sample accepted/licence-only.swift "// $licence"
sample accepted/required-sections.rs "// $licence" '/// # Errors' '/// When the request is not JSON.' 'pub fn read() {}' '    /// # Safety' '    /// The pointer is valid.' 'pub fn free() {}'
sample "accepted/$where_unsafe_is_allowed/reason-for-unsafe.rs" "// $licence" 'fn read() -> u32 {' '    // SAFETY: the call takes a value and answers with one,' '    // and writes nothing.' '    let count =' '        unsafe { GetTickCount() };' '    count' '}'
sample accepted/slashes-in-text.rs "// $licence" 'const ADDRESS: &str = "https://sapiens.example";' "const QUOTE: char = $quote\"$quote; const SLASHES: &${quote}static str = r#\"a \"// b\"#;" 'const LINES: &str = "one' '    // two";'
sample accepted/slashes-in-text.swift "// $licence" 'let lines = """' '    https://sapiens.example // text' '    """' 'let said = "\(name("x")) //"'
sample accepted/slashes-in-text.js "// $licence" "const ADDRESS = /^https?:\\/\\/[\"$quote]+[/]x/g;" 'const lines = `a // ${ADDRESS}' '// text`;' "const slashes = $quote//$quote;" 'const share = lines / 2 / 3;'
sample accepted/preprocessor.h "// $licence" '#ifndef SAPIENS_CORE_H' '#define SAPIENS_CORE_H' '#endif'
sample accepted/include.xcconfig "// $licence" 'DEVELOPMENT_TEAM =' '#include? "Signing.local.xcconfig"'
sample accepted/stylesheet.css "/* $licence */" 'a { color: inherit; }'
sample accepted/page.html '<!doctype html>' "<!-- $licence -->" '<input accept="image/*">'
sample accepted/directive.sh '#!/bin/sh' "# $licence" '# shellcheck disable=SC2086' 'echo "$# # said" ${name#prefix}'
sample accepted/project.yml "# $licence" 'name: Sapiens'
sample accepted/script.html '<!doctype html>' "<!-- $licence -->" '<script type="module" src="https://sapiens.example/page.js"></script>' '<p>See https://sapiens.example // here.</p>'
sample accepted/in-text.yml "# $licence" 'name: "Sapiens # here"' 'address: http://127.0.0.1:8765/#top'
sample accepted/manifest.toml '[package]' 'name = "sapiens # here"'
sample accepted/pattern.gitignore 'target/' 'notes #1.txt'
sample accepted/Info.plist '<?xml version="1.0" encoding="UTF-8"?>' '<plist version="1.0"><dict/></plist>'
sample accepted/report.json '{}'

sample refused/no-licence.rs 'pub fn read() {}'
sample refused/licence-on-the-second-line.js '' "// $licence"
sample refused/licence-with-more.swift "// $licence and more"
sample refused/explanation.rs "// $licence" '// Reads the request.' 'pub fn read() {}'
sample refused/documentation.rs "// $licence" '/// Reads the request.' 'pub fn read() {}'
sample refused/documentation-before-a-required-section.rs "// $licence" '/// Reads the request.' '/// # Errors' '/// When the request is not JSON.' 'pub fn read() {}'
sample refused/documentation-after-a-required-section.rs "// $licence" '/// # Errors' '/// When the request is not JSON.' 'pub fn read() {}' '/// Frees the reply.' 'pub fn free() {}'
sample refused/reason-for-unsafe-outside-win32.rs "// $licence" 'fn read() -> u32 {' '    // SAFETY: the call takes a value and answers with one.' '    unsafe { GetTickCount() }' '}'
sample "refused/$where_unsafe_is_allowed/reason-with-no-unsafe-block.rs" "// $licence" 'fn read() -> u32 {' '    // SAFETY: the call takes a value and answers with one.' '    count()' '}'
sample "refused/$where_unsafe_is_allowed/explanation-inside-the-statement.rs" "// $licence" 'fn read() -> u32 {' '    // SAFETY: the call takes a value and answers with one.' '    let count =' '        // Reads the count.' '        unsafe { GetTickCount() };' '    count' '}'
sample "refused/$where_unsafe_is_allowed/explanation.rs" "// $licence" 'fn read() -> u32 {' '    // Reads the count.' '    unsafe { GetTickCount() }' '}'
sample refused/at-the-end-of-a-line.rs "// $licence" 'pub fn read() {} // for the host'
sample refused/block.rs "// $licence" 'const NAME: &str = "x"; /* for now */'
sample refused/divider.swift "// $licence" '// MARK: - Findings'
sample refused/at-the-end-of-a-line.swift "// $licence" 'let seconds = 10 // for now'
sample refused/at-the-end-of-a-line.js "// $licence" 'const seconds = 10; // for now'
sample refused/after-a-division.js "// $licence" 'const half = seconds / 2; // for now'
sample refused/documentation.mjs "// $licence" '/**' ' * Seals the report.' ' */' 'const seconds = 10;'
sample refused/explanation.h "// $licence" '#ifndef SAPIENS_CORE_H' '/* The functions a host calls. */' '#endif'
sample refused/explanation.xcconfig "// $licence" '// Who signs the build.' 'DEVELOPMENT_TEAM ='
sample refused/explanation.css "/* $licence */" 'a { color: inherit; } /* as the text */'
sample refused/explanation.html '<!doctype html>' "<!-- $licence -->" '<!-- The sample report. -->'
sample refused/licence-before-the-doctype.html "<!-- $licence -->" '<!doctype html>'
sample refused/explanation.sh '#!/bin/sh' "# $licence" '# Builds the core.'
sample refused/no-shebang.sh "# $licence" 'set -eu'
sample refused/directive-with-a-reason.sh '#!/bin/sh' "# $licence" '# shellcheck disable=SC2086  # the list is split into words'
sample refused/at-the-end-of-a-line.sh '#!/bin/sh' "# $licence" 'set -eu # stop at the first failure'
sample refused/at-the-end-of-a-line-with-no-space-after.sh '#!/bin/sh' "# $licence" 'set -eu #stop at the first failure'
sample refused/at-the-end-of-a-line.yml "# $licence" 'name: Sapiens #for now'
sample refused/explanation.yml "# $licence" 'name: Sapiens' '  # The signing team.'
sample refused/no-licence.yml 'name: Sapiens'
sample refused/explanation.toml '[package]' '# The name of the crate.'
sample refused/at-the-end-of-a-line.toml '[package]' 'name = "sapiens" # for now'
sample refused/heading.gitignore '# Build output' 'target/'
sample refused/in-a-script.html '<!doctype html>' "<!-- $licence -->" '<script>' '  // Starts the page.' '</script>'
sample refused/explanation.plist '<?xml version="1.0" encoding="UTF-8"?>' '<!-- What the app may do. -->' '<plist version="1.0"><dict/></plist>'
sample refused/explanation.entitlements '<?xml version="1.0" encoding="UTF-8"?>' '<!-- What the app may do. -->' '<plist version="1.0"><dict/></plist>'
sample refused/of-a-kind-not-known.py 'print("x")'

find "$samples/accepted" -type f | while IFS= read -r sample; do
    if ! sh "$check" "$sample"; then
        echo "error: scripts/check-comments.sh refused ${sample#"$samples"/}, which holds no comment but the licence line and what a tool requires." >&2
        exit 1
    fi
done
find "$samples/refused" -type f | while IFS= read -r sample; do
    if sh "$check" "$sample" >/dev/null; then
        echo "error: scripts/check-comments.sh accepted ${sample#"$samples"/}." >&2
        exit 1
    fi
done
