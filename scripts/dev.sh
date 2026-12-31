#!/usr/bin/env bash
set -euo pipefail

BACKEND_PID=""
FRONTEND_PID=""

cleanup() {
  local status=$?
  trap - EXIT INT TERM
  if [[ -n "$BACKEND_PID" ]]; then
    kill -- "-$BACKEND_PID" 2>/dev/null || true
  fi
  if [[ -n "$FRONTEND_PID" ]]; then
    kill -- "-$FRONTEND_PID" 2>/dev/null || true
  fi
  wait 2>/dev/null || true
  exit "$status"
}

trap cleanup EXIT INT TERM

set -m
cargo run &
BACKEND_PID=$!

pnpm --dir web dev &
FRONTEND_PID=$!

wait -n "$BACKEND_PID" "$FRONTEND_PID"
