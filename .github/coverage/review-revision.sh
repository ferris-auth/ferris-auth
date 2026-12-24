#!/usr/bin/env bash
set -euo pipefail
[[ "$GITHUB_EVENT_NAME" == workflow_dispatch ]]
for sha in "$REVIEW_SHA" "$BASE_SHA"; do
  [[ "$sha" =~ ^[a-f0-9]{40}$ ]]
  curl --fail --silent --show-error --max-time 20 \
    "https://api.github.com/repos/ferris-auth/ferris-auth/commits/$sha" |
    jq -e --arg sha "$sha" '.sha == $sha and .commit.verification.verified'
done
printf 'sha=%s\n' "$REVIEW_SHA" >> "$GITHUB_OUTPUT"
