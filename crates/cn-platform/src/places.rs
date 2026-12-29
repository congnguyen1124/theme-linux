use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub name: String,
    pub path: PathBuf,
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// Read XDG user-dirs instead of assuming Documents/Downloads are English.
/// Missing configured directories are omitted. A conventional English directory
/// is only offered as a fallback when it already exists on the user's machine.
pub fn common_places() -> Vec<Place> {
    let home = home_dir();
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".config"));
    let configured = std::fs::read_to_string(config_home.join("user-dirs.dirs"))
        .map(|text| parse_user_dirs(&text, &home))
        .unwrap_or_default();
    let mut places = vec![Place {
        name: "Home".to_string(),
        path: home.clone(),
    }];
    for (key, name, fallback) in [
        ("XDG_DESKTOP_DIR", "Desktop", "Desktop"),
        ("XDG_DOCUMENTS_DIR", "Documents", "Documents"),
        ("XDG_DOWNLOAD_DIR", "Downloads", "Downloads"),
        ("XDG_PICTURES_DIR", "Pictures", "Pictures"),
        ("XDG_MUSIC_DIR", "Music", "Music"),
        ("XDG_VIDEOS_DIR", "Videos", "Videos"),
    ] {
        let path = configured
            .get(key)
            .cloned()
            .unwrap_or_else(|| home.join(fallback));
        if path.is_dir() && !places.iter().any(|place| place.path == path) {
            places.push(Place {
                name: name.to_string(),
                path,
            });
        }
    }
    if !places.iter().any(|place| place.path == Path::new("/")) {
        places.push(Place {
            name: "File system".to_string(),
            path: PathBuf::from("/"),
        });
    }
    places
}

/// Resolve an address-bar location without shell or environment expansion.
/// Only `~` / `~/...` expand; other relative locations are relative to the tab.
pub fn resolve_location(input: &str, current: &Path) -> Result<PathBuf, String> {
    if input.is_empty() {
        return Err("Enter a directory path".to_string());
    }
    if input == "~" {
        return Ok(home_dir());
    }
    if let Some(suffix) = input.strip_prefix("~/") {
        return Ok(home_dir().join(suffix));
    }
    let path = Path::new(input);
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Ok(current.join(path))
    }
}

fn parse_user_dirs(text: &str, home: &Path) -> HashMap<String, PathBuf> {
    let mut result = HashMap::new();
    for line in text.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let key = key.trim();
        if !key.starts_with("XDG_") || !key.ends_with("_DIR") {
            continue;
        }
        let raw = value.trim();
        let Some(decoded) = decode_quoted(raw) else {
            continue;
        };
        // Only an unescaped leading HOME variable is expanded. No shell is ever
        // invoked, and all other variables/commands remain literal strings.
        let path = if raw.starts_with("\"$HOME/") {
            home.join(&decoded[6..])
        } else if raw.starts_with("\"${HOME}/") {
            home.join(&decoded[8..])
        } else if raw.starts_with("\"$HOME\"") || raw.starts_with("\"${HOME}\"") {
            home.to_path_buf()
        } else {
            PathBuf::from(decoded)
        };
        if path.is_absolute() {
            result.insert(key.to_string(), path);
        }
    }
    result
}

fn decode_quoted(raw: &str) -> Option<String> {
    let mut chars = raw.strip_prefix('"')?.chars();
    let mut decoded = String::new();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                let remaining = chars.as_str().trim();
                return (remaining.is_empty() || remaining.starts_with('#')).then_some(decoded);
            }
            '\\' => {
                let next = chars.next()?;
                if !matches!(next, '"' | '\\' | '$' | '`') {
                    decoded.push('\\');
                }
                decoded.push(next);
            }
            _ => decoded.push(ch),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_xdg_directories_and_escaped_characters_are_parsed_without_a_shell() {
        let content = r#"
            # Comment
            XDG_DOCUMENTS_DIR="$HOME/Tài liệu"
            XDG_DOWNLOAD_DIR="${HOME}/Tải xuống"
            XDG_PICTURES_DIR="/data/My \"Pictures\"" # trailing comment
            XDG_MUSIC_DIR="$OTHER/Music"
            XDG_DESKTOP_DIR="$HOME"
            XDG_VIDEOS_DIR="$(touch /tmp/never-run)"
            XDG_TEMPLATES_DIR="/tmp/literal-$(whoami)"
        "#;
        let parsed = parse_user_dirs(content, Path::new("/home/demo"));
        assert_eq!(
            parsed["XDG_DOCUMENTS_DIR"],
            PathBuf::from("/home/demo/Tài liệu")
        );
        assert_eq!(
            parsed["XDG_DOWNLOAD_DIR"],
            PathBuf::from("/home/demo/Tải xuống")
        );
        assert_eq!(
            parsed["XDG_PICTURES_DIR"],
            PathBuf::from("/data/My \"Pictures\"")
        );
        assert_eq!(parsed["XDG_DESKTOP_DIR"], PathBuf::from("/home/demo"));
        assert!(!parsed.contains_key("XDG_MUSIC_DIR"));
        assert!(!parsed.contains_key("XDG_VIDEOS_DIR"));
        assert_eq!(
            parsed["XDG_TEMPLATES_DIR"],
            PathBuf::from("/tmp/literal-$(whoami)")
        );
    }

    #[test]
    fn address_bar_preserves_spaces_and_resolves_relative_to_current_directory() {
        assert_eq!(
            resolve_location("my files", Path::new("/tmp")).unwrap(),
            PathBuf::from("/tmp/my files")
        );
        assert_eq!(
            resolve_location("/a path", Path::new("/tmp")).unwrap(),
            PathBuf::from("/a path")
        );
        assert_eq!(
            resolve_location(" leading ", Path::new("/tmp")).unwrap(),
            PathBuf::from("/tmp/ leading ")
        );
        assert!(resolve_location("", Path::new("/tmp")).is_err());
    }
}
