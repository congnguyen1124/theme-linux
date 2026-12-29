#!/usr/bin/env bash
# Remove known user executables and the managed launcher; preserve configuration.
set -euo pipefail

cn_purge_config=false
case "${1:-}" in
    --purge-config) cn_purge_config=true; shift ;;
    --help|-h)
        printf '%s\n' 'Usage: scripts/uninstall-user.sh [--purge-config]' \
            'Remove only CN Desktop binaries from ~/.local/bin.' \
            '--purge-config also removes only niri.kdl and shell.toml in ~/.config/cn-desktop.'
        exit 0
        ;;
esac
if [[ $# -ne 0 ]]; then
    printf '%s\n' 'Unknown argument. Use --help.' >&2
    exit 2
fi
if (( EUID == 0 )); then
    printf '%s\n' 'Run this script as your regular user without sudo.' >&2
    exit 1
fi

cn_bin_dir="$HOME/.local/bin"
cn_config_dir="${XDG_CONFIG_HOME:-$HOME/.config}/cn-desktop"
cn_app_entry="${XDG_DATA_HOME:-$HOME/.local/share}/applications/dev.cn.Files.desktop"
if [[ -f "$cn_app_entry" && ! -L "$cn_app_entry" ]] &&
    grep -Fxq 'X-CNDesktop-Managed=true' "$cn_app_entry"; then
    rm -f -- "$cn_app_entry"
fi
rm -f -- "$cn_bin_dir/cn-shell" "$cn_bin_dir/cn-files" "$cn_bin_dir/cn-desktop-session"
if [[ "$cn_purge_config" == true ]]; then
    if [[ -L "$cn_config_dir" ]]; then
        printf 'Preserved config directory symlink: %s\n' "$cn_config_dir" >&2
    else
        rm -f -- "$cn_config_dir/niri.kdl" "$cn_config_dir/shell.toml"
        rmdir -- "$cn_config_dir" 2>/dev/null || true
    fi
fi
printf '%s\n' 'Removed the known CN Desktop user binaries.' \
    'For the login entry, run: sudo bash scripts/uninstall-session.sh'
