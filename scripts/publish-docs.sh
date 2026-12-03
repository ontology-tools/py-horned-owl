#!/usr/bin/env bash
# Publish a built Sphinx HTML tree into a checkout of the gh-pages branch.
#
# Usage: publish-docs.sh <html-dir> <version> <site-dir>
#
#   <html-dir>  output of sphinx-build -b html
#   <version>   folder name: "main" or a tag such as "v2.0.0"
#   <site-dir>  checkout of the gh-pages branch (committed, then pushed unless PUSH=0)
#
# Final releases (vX.Y.Z) are also copied to stable/. versions.json and the
# root index.html are regenerated from the folders present on the branch.
set -euo pipefail

html=$(realpath "$1")
version=$2
site=$3

cd "$site"

rm -rf "$version" && cp -r "$html" "$version"
rm -rf "$version/.doctrees"   # Sphinx build cache, not needed on the site

# Final releases (vX.Y.Z), newest first. rc/dev tags and pr-* previews are not listed.
releases=$(ls -1d v*/ 2>/dev/null | tr -d / | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | sort -rV || true)
newest=$(head -n1 <<<"$releases")

# A backfilled older release must not replace a newer stable.
if [[ -n "$newest" && "$version" == "$newest" ]]; then
  rm -rf stable && cp -r "$version" stable
fi
touch .nojekyll

# versions.json for the version picker.
function entry() { jq -nc --arg name "$1" --arg url "$2" '{name: $name, url: $url}'; }
{
  if [[ -n "$newest" && -d stable ]]; then entry "stable ($newest)" stable/; fi
  if [[ -d main ]]; then entry "main (dev)" main/; fi
  for v in $releases; do entry "$v" "$v/"; done
} | jq -s . > versions.json

# Redirect the site root to stable/, or main/ until a release exists.
target=main/
if [[ -d stable ]]; then target=stable/; fi
cat > index.html <<EOF
<!DOCTYPE html><meta charset="utf-8">
<meta http-equiv="refresh" content="0; url=$target">
<link rel="canonical" href="$target">
EOF

if [[ -n "${GITHUB_ACTIONS:-}" ]]; then
  export GIT_AUTHOR_NAME="github-actions[bot]" GIT_COMMITTER_NAME="github-actions[bot]"
  export GIT_AUTHOR_EMAIL="41898333+github-actions[bot]@users.noreply.github.com"
  export GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"
fi
git add -A
git commit -q -m "docs: publish $version" || echo "nothing to commit"
if [[ "${PUSH:-1}" != 0 ]]; then
  git push
fi
