#!/usr/bin/env bash
# Remove exactly the two system files installed by install-session.sh.
set -euo pipefail

if [[ "${1:-}" == --help || "${1:-}" == -h ]]; then
    printf '%s\n' 'Usage: sudo bash scripts/uninstall-session.sh' \
        'Remove only the managed CN Desktop login entry and system launcher.'
    exit 0
fi
if [[ $# -ne 0 ]]; then
    printf '%s\n' 'Unknown argument. Use --help.' >&2
    exit 2
fi
if (( EUID != 0 )); then
    printf '%s\n' 'Run with sudo to remove the system login entry.' >&2
    exit 1
fi

cn_system_launcher='/usr/local/bin/cn-desktop-session'
cn_session_entry='/usr/share/wayland-sessions/cn-desktop.desktop'
for cn_path in "$cn_system_launcher" "$cn_session_entry"; do
    if [[ -L "$cn_path" || -d "$cn_path" ]]; then
        printf 'Refusing to remove an unexpected symlink or directory: %s\n' "$cn_path" >&2
        exit 1
    fi
done
if [[ -f "$cn_system_launcher" ]] && ! grep -Fq '# CN Desktop session launcher.' "$cn_system_launcher"; then
    printf 'Unrecognized launcher, left in place: %s\n' "$cn_system_launcher" >&2
    exit 1
fi
if [[ -f "$cn_session_entry" ]] && ! grep -Fxq 'X-CNDesktop-Managed=true' "$cn_session_entry"; then
    printf 'Unrecognized desktop entry, left in place: %s\n' "$cn_session_entry" >&2
    exit 1
fi

rm -f -- "$cn_session_entry" "$cn_system_launcher"
printf '%s\n' 'Removed the CN Desktop login entry and system launcher.'
