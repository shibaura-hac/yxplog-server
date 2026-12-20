#!/usr/bin/env sh
set -eu

BASE_URL="${BASE_URL:-http://localhost:8080}"
ID="${1:-1737597693764}"

curl -sS -X POST "${BASE_URL}/api/edit" \
  -H "Content-Type: application/json" \
  -d "{
    \"id\": ${ID},
    \"qso\": {
      \"mode\": \"FM\",
      \"band\": \"50\",
      \"call\": \"JA1ZGP\",
      \"rrst\": \"59\",
      \"srst\": \"59\",
      \"pw\": \"M\",
      \"memo\": \"memo\"
    }
  }"
echo
