#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
logs=${1:-$(mktemp -d)}
mkdir -p "$logs"
PYTHONDONTWRITEBYTECODE=1 python3 os/tests/benchmark_analysis.py 2>&1 | tee "$logs/benchmark-unit.log"
bash os/scripts/test-all.sh "$logs/regression"
bash os/scripts/test-trace.sh "$logs/trace"
