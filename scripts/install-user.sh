#!/usr/bin/env bash
# Build and install the current project for the invoking user only.
set -euo pipefail

cn_skip_build=false
case "${1:-}" in
    --no-build) cn_skip_build=true; shift ;;
    --help|-h)
        printf '%s\n' 'Usage: scripts/install-user.sh [--no-build]' \
            'Build release binaries with Cargo.lock and install to ~/.local/bin.' \
            'Existing ~/.config/cn-desktop files are preserved.'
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

cn_project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
cn_bin_dir="$HOME/.local/bin"
cn_config_dir="${XDG_CONFIG_HOME:-$HOME/.config}/cn-desktop"
cn_app_dir="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
cn_app_entry="$cn_app_dir/dev.cn.Files.desktop"
source "$cn_project_root/scripts/lib/desktop-entry.sh"
cn_files_exec="$(cn_desktop_exec_quote "$cn_bin_dir/cn-files")"

if [[ "$cn_skip_build" == false ]]; then
    command -v cargo >/dev/null 2>&1 || {
        printf '%s\n' 'cargo is missing; install the Rust toolchain first.' >&2
        exit 1
    }
    # An explicit target directory also supports CARGO_TARGET_DIR overrides.
    cargo build --manifest-path "$cn_project_root/Cargo.toml" \
        --target-dir "$cn_project_root/target" \
        --release --locked --package cn-shell --package cn-files
fi

for cn_binary in cn-shell cn-files; do
    if [[ ! -x "$cn_project_root/target/release/$cn_binary" ]]; then
        printf 'Missing release binary: %s\n' "$cn_binary" >&2
        exit 1
    fi
done

install -d -m 0755 -- "$cn_bin_dir" "$cn_config_dir" "$cn_app_dir"
for cn_name in cn-shell cn-files cn-desktop-session; do
    if [[ -L "$cn_bin_dir/$cn_name" || -d "$cn_bin_dir/$cn_name" ]]; then
        printf 'Refusing to replace a symlink or directory: %s\n' "$cn_bin_dir/$cn_name" >&2
        exit 1
    fi
done
if [[ -L "$cn_app_entry" || -d "$cn_app_entry" ]]; then
    printf 'Refusing to replace a symlink or directory: %s\n' "$cn_app_entry" >&2
    exit 1
fi
if [[ -f "$cn_app_entry" ]] && ! grep -Fxq 'X-CNDesktop-Managed=true' "$cn_app_entry"; then
    printf 'Existing application entry is not managed by this project: %s\n' "$cn_app_entry" >&2
    exit 1
fi

install -m 0755 -- "$cn_project_root/target/release/cn-shell" "$cn_bin_dir/cn-shell"
install -m 0755 -- "$cn_project_root/target/release/cn-files" "$cn_bin_dir/cn-files"
install -m 0755 -- "$cn_project_root/packaging/session/cn-desktop-session" "$cn_bin_dir/cn-desktop-session"

cn_entry_temp="$(mktemp "$cn_app_dir/.cn-files-desktop.XXXXXX")"
trap 'rm -f -- "$cn_entry_temp"' EXIT
while IFS= read -r cn_line || [[ -n "$cn_line" ]]; do
    if [[ "$cn_line" == Exec=* ]]; then
        printf 'Exec=%s %%f\n' "$cn_files_exec"
    else
        printf '%s\n' "$cn_line"
    fi
done < "$cn_project_root/packaging/applications/dev.cn.Files.desktop" > "$cn_entry_temp"
chmod 0644 -- "$cn_entry_temp"
mv -f -- "$cn_entry_temp" "$cn_app_entry"
trap - EXIT

for cn_name in niri.kdl shell.toml; do
    cn_destination="$cn_config_dir/$cn_name"
    if [[ -e "$cn_destination" || -L "$cn_destination" ]]; then
        printf 'Preserved existing config: %s\n' "$cn_destination"
    else
        # Do not follow another process's last-moment symlink or overwrite a file.
        (set -o noclobber; cat -- "$cn_project_root/packaging/config/$cn_name" > "$cn_destination")
        chmod 0644 -- "$cn_destination"
        printf 'Installed config: %s\n' "$cn_destination"
    fi
done

printf 'Installed binaries in %s\n' "$cn_bin_dir"
printf 'Installed application launcher: %s\n' "$cn_app_entry"
printf '%s\n' 'To add the login-screen entry, run: sudo bash scripts/install-session.sh' \
    'No session has been started and no existing desktop has been removed.'
