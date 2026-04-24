#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <prefix> <remote-name> <branch>"
  exit 1
fi

git subtree pull --prefix="$1" "$2" "$3" --squash
