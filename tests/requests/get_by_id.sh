#!/usr/bin/env sh
set -eu

BASE_URL="${BASE_URL:-http://localhost:8080}"
ID="${1:-1737597693764}"

curl -sS -X POST "${BASE_URL}/api/get" \
  -H "Content-Type: application/json" \
  -d "{\"id\": ${ID}}"
echo
