#!/usr/bin/env bash
# Develop in a nested compositor without starting a global graphical session.
set -euo pipefail

cn_profile='debug'
cn_build_args=()
case "${1:-}" in
    --release) cn_profile='release'; cn_build_args=(--release); shift ;;
    --help|-h)
        printf '%s\n' 'Usage: scripts/run-nested.sh [--release]' \
            'Build and run CN Desktop inside a niri window in your current desktop.' \
            'Mod is Alt in nested mode. Press Alt+Shift+E to request exit.'
        exit 0
        ;;
esac
if [[ $# -ne 0 ]]; then
    printf '%s\n' 'Unknown argument. Use --help.' >&2
    exit 2
fi
if [[ -z "${WAYLAND_DISPLAY:-}" && -z "${DISPLAY:-}" ]]; then
    printf '%s\n' 'No graphical parent session detected. Run this script from a desktop terminal.' >&2
    printf '%s\n' 'Use cn-desktop-session from a graphical login or a TTY for a standalone session.' >&2
    exit 1
fi
for cn_required in cargo niri; do
    command -v "$cn_required" >/dev/null 2>&1 || {
        printf 'Missing executable: %s\n' "$cn_required" >&2
        exit 1
    }
done

cn_project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
cn_config_file="$cn_project_root/packaging/config/niri.kdl"
niri validate --config "$cn_config_file"
cargo build --manifest-path "$cn_project_root/Cargo.toml" \
    --target-dir "$cn_project_root/target" --locked \
    --package cn-shell --package cn-files "${cn_build_args[@]}"

# niri assigns its own WAYLAND_DISPLAY/NIRI_SOCKET to children it spawns.
# Do not call niri-session, systemctl, or dbus-update-activation-environment here.
export PATH="$cn_project_root/target/$cn_profile:$PATH"
exec niri --config "$cn_config_file"
