#!/usr/bin/env sh
set -eu

BASE_URL="${BASE_URL:-http://localhost:8080}"

curl -sS -X POST "${BASE_URL}/api/get" \
  -H "Content-Type: application/json" \
  -d '{}'
echo
