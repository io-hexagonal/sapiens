#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu

repository_of_the_published_site="https://github.com/io-hexagonal/sapiens-site.git"
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

(cd "$root/site" && node --test >/dev/null) || {
    echo "error: the site's tests fail, so nothing was published." >&2
    exit 1
}

git clone --quiet "$repository_of_the_published_site" "$work/published"
find "$work/published" -mindepth 1 -maxdepth 1 ! -name .git ! -name CNAME ! -name .nojekyll -exec rm -rf {} +
cp -R "$root/site/." "$work/published/"
rm -rf "$work/published/tests" "$work/published/package.json"
cp "$root/LICENSE" "$work/published/"

cd "$work/published"
git add -A
if git diff --cached --quiet; then
    echo "The published site already matches site/."
    exit 0
fi
git -c "user.name=$(git -C "$root" config user.name)" -c "user.email=$(git -C "$root" config user.email)" \
    commit --quiet -m "Publish the site as of $(git -C "$root" rev-parse --short HEAD)"
git push --quiet origin main
echo "Published. GitHub Pages takes a minute to serve it."
