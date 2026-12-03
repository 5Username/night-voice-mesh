#!/usr/bin/env bash
# Night-Voice Mesh — local functional demo
# Starts the dashboard and optionally injects demo events.
set -e

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

export NVM_API_KEY="${NVM_API_KEY:-devkey}"
export DASHBOARD_PASSWORD="${DASHBOARD_PASSWORD:-}"
export NVM_ALLOW_INSECURE="${NVM_ALLOW_INSECURE:-0}"

echo "=== Night-Voice Mesh local run ==="
echo "API key: $NVM_API_KEY"
echo "Dashboard password: ${DASHBOARD_PASSWORD:-<none — UI open>}"
echo

# Install dashboard deps if needed
if [ ! -d dashboard/node_modules ]; then
  echo "Installing dashboard dependencies..."
  (cd dashboard && npm install)
fi

echo "Starting Next.js dashboard on http://localhost:3000 ..."
echo "In another terminal you can run:"
echo "  python3 scripts/e2e_inject.py -n 8"
echo "  cd mesh-relay && go test ./... && go run ./cmd/sim"
echo

cd dashboard
exec npm run dev
