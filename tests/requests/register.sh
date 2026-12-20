#!/usr/bin/env sh
set -eu

BASE_URL="${BASE_URL:-http://localhost:8080}"

curl -sS -X POST "${BASE_URL}/api/register" \
  -H "Content-Type: application/json" \
  -d '{
    "id": 1737597693764,
    "band": "3.5",
    "mode": "FM",
    "call": "JA1YXP",
    "rrst": "59",
    "srst": "59",
    "pw": "M",
    "memo": "memo"
  }'
echo
