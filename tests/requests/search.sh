#!/usr/bin/env sh
set -eu

BASE_URL="${BASE_URL:-http://localhost:8080}"
CALL="${1:-JA1YXP}"

curl -sS -X POST "${BASE_URL}/api/search" \
  -H "Content-Type: application/json" \
  -d "{\"call\": \"${CALL}\"}"
echo
