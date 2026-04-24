#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 3 ]; then
  echo "usage: $0 <prefix> <remote-name> <branch> [remote-url]"
  exit 1
fi

PREFIX="$1"
REMOTE_NAME="$2"
BRANCH="$3"
REMOTE_URL="${4:-}"

if [ -n "$REMOTE_URL" ]; then
  git remote add "$REMOTE_NAME" "$REMOTE_URL" 2>/dev/null || true
fi

git subtree add --prefix="$PREFIX" "$REMOTE_NAME" "$BRANCH" --squash
