#!/bin/sh
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
./tradingagents --demo --json --export "$tmp/out.md" > "$tmp/events"
grep -q 'delegation' "$tmp/events"
grep -q 'turn.completed' "$tmp/events"
grep -q 'maximum drawdown -20.00%' "$tmp/out.md"
grep -q 'synthetic fixture' "$tmp/out.md"
./tradingagents --skills | grep -q 'thesis-review'
status=0
./tradingagents --demo --steps 2 > "$tmp/short" 2>&1 || status=$?
test "$status" = 3
grep -q 'limit:' "$tmp/short"
