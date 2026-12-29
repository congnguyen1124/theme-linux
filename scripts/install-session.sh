#!/usr/bin/env bash
# Explicit root-only registration. Never execute this automatically from Cargo.
set -euo pipefail

if [[ "${1:-}" == --help || "${1:-}" == -h ]]; then
    printf '%s\n' 'Usage: sudo bash scripts/install-session.sh' \
        'Installs only /usr/local/bin/cn-desktop-session and' \
        '/usr/share/wayland-sessions/cn-desktop.desktop.' \
        'Run install-user.sh without sudo first.'
    exit 0
fi
if [[ $# -ne 0 ]]; then
    printf '%s\n' 'Unknown argument. Use --help.' >&2
    exit 2
fi
if (( EUID != 0 )); then
    printf '%s\n' 'This script registers a system login entry; run it with sudo.' >&2
    exit 1
fi

cn_project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
cn_system_launcher='/usr/local/bin/cn-desktop-session'
cn_session_entry='/usr/share/wayland-sessions/cn-desktop.desktop'

for cn_path in "$cn_system_launcher" "$cn_session_entry"; do
    if [[ -L "$cn_path" || -d "$cn_path" ]]; then
        printf 'Refusing to replace a symlink or directory: %s\n' "$cn_path" >&2
        exit 1
    fi
done
if [[ -f "$cn_system_launcher" ]] && ! grep -Fq '# CN Desktop session launcher.' "$cn_system_launcher"; then
    printf 'Existing launcher is not managed by this project: %s\n' "$cn_system_launcher" >&2
    exit 1
fi
if [[ -f "$cn_session_entry" ]] && ! grep -Fxq 'X-CNDesktop-Managed=true' "$cn_session_entry"; then
    printf 'Existing session entry is not managed by this project: %s\n' "$cn_session_entry" >&2
    exit 1
fi

install -d -m 0755 -- /usr/local/bin /usr/share/wayland-sessions
install -m 0755 -- "$cn_project_root/packaging/session/cn-desktop-session" "$cn_system_launcher"
install -m 0644 -- "$cn_project_root/packaging/session/cn-desktop.desktop" "$cn_session_entry"
printf '%s\n' 'Registered CN Desktop. Select it at your next graphical login.' \
    'This did not change your default session or uninstall another desktop.'
