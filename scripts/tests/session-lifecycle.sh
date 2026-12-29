#!/usr/bin/env bash
# Run isolated wrapper regression tests; no real session manager is contacted.
set -euo pipefail
cn_test_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
exec python3 "$cn_test_dir/session_lifecycle.py"
