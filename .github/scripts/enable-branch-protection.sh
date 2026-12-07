#!/usr/bin/env bash
# Applies the release-train rulesets (main, next, rc/*) to the GitHub repository. Rules: CONTRIBUTING.md.
set -euo pipefail

REPO="${1:-samuraisatoshi/acvc}"
CHECK_CONTEXT="clippy + test"

if [[ -n "${DRY_RUN:-}" ]]; then
  gh() { echo "dry-run: gh $*" >&2; }
fi

echo "[1/3] Enforcing squash-only merges and automatic head-branch cleanup on $REPO..."
gh api -X PATCH "repos/$REPO" \
  -F allow_squash_merge=true \
  -F allow_merge_commit=false \
  -F allow_rebase_merge=false \
  -F delete_branch_on_merge=true \
  -f squash_merge_commit_title=PR_TITLE \
  -f squash_merge_commit_message=PR_BODY >/dev/null

echo "[2/3] Enabling private vulnerability reporting..."
gh api -X PUT "repos/$REPO/private-vulnerability-reporting" >/dev/null || true

upsert_ruleset() {
  local name="$1"
  local payload="$2"
  local existing_id
  if [[ -n "${DRY_RUN:-}" ]]; then
    printf '%s\n' "$payload"
    return
  fi
  existing_id="$(gh api "repos/$REPO/rulesets" --jq ".[] | select(.name == \"$name\") | .id" | head -n 1 || true)"
  if [[ -n "$existing_id" ]]; then
    echo "  Updating ruleset '$name' (id=$existing_id)..."
    gh api -X PUT "repos/$REPO/rulesets/$existing_id" --input - <<<"$payload" >/dev/null
  else
    echo "  Creating ruleset '$name'..."
    gh api -X POST "repos/$REPO/rulesets" --input - <<<"$payload" >/dev/null
  fi
}

pr_and_ci() {
  local name="$1" include="$2" linear="$3"
  local linear_rule=""
  if [[ "$linear" == "yes" ]]; then
    linear_rule='{ "type": "required_linear_history" },'
  fi
  cat <<JSON
{
  "name": "$name",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [],
  "conditions": { "ref_name": { "include": $include, "exclude": [] } },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    $linear_rule
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 0,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": false,
        "require_last_push_approval": false,
        "required_review_thread_resolution": true
      }
    },
    {
      "type": "required_status_checks",
      "parameters": {
        "strict_required_status_checks_policy": true,
        "do_not_enforce_on_create": true,
        "required_status_checks": [ { "context": "$CHECK_CONTEXT" } ]
      }
    }
  ]
}
JSON
}

codeowner() {
  local name="$1" include="$2"
  cat <<JSON
{
  "name": "$name",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [
    { "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "pull_request" }
  ],
  "conditions": { "ref_name": { "include": $include, "exclude": [] } },
  "rules": [
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 1,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": true,
        "require_last_push_approval": true,
        "required_review_thread_resolution": true,
        "allowed_merge_methods": ["squash"]
      }
    }
  ]
}
JSON
}

echo "[3/3] Applying release-train rulesets (main, next, rc/*)..."
MAIN='["refs/heads/main"]'
TRAIN='["refs/heads/next", "refs/heads/rc/*"]'
upsert_ruleset "main-mandatory-pr-and-ci" "$(pr_and_ci main-mandatory-pr-and-ci "$MAIN" yes)"
upsert_ruleset "main-codeowner-approval" "$(codeowner main-codeowner-approval "$MAIN")"
upsert_ruleset "next-and-rc-mandatory-pr-and-ci" "$(pr_and_ci next-and-rc-mandatory-pr-and-ci "$TRAIN" no)"
upsert_ruleset "next-and-rc-codeowner-approval" "$(codeowner next-and-rc-codeowner-approval "$TRAIN")"

echo "Rulesets on $REPO:"
gh api "repos/$REPO/rulesets" --jq '.[] | {id, name, enforcement}'
