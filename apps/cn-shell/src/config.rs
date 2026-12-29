use serde::Deserialize;
use std::{env, fs, path::PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub clock_format: String,
    pub dock: Vec<Launcher>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Launcher {
    pub label: String,
    pub icon: String,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            clock_format: "%a %d %b  %H:%M".into(),
            dock: vec![
                Launcher::new("Files", "files", "cn-files", &[]),
                Launcher::new("Terminal", "terminal", "foot", &[]),
                Launcher::new("Browser", "browser", "firefox", &[]),
                Launcher::new(
                    "Overview",
                    "overview",
                    "niri",
                    &["msg", "action", "toggle-overview"],
                ),
            ],
        }
    }
}

impl Launcher {
    pub fn new(label: &str, icon: &str, program: &str, args: &[&str]) -> Self {
        Self {
            label: label.into(),
            icon: icon.into(),
            program: program.into(),
            args: args.iter().map(|value| (*value).into()).collect(),
        }
    }
}

impl Config {
    pub fn load(explicit: Option<PathBuf>) -> Result<Self, String> {
        let was_explicit = explicit.is_some();
        let path = explicit.unwrap_or_else(default_path);
        let config = match fs::read_to_string(&path) {
            Ok(contents) => toml::from_str::<Self>(&contents)
                .map_err(|error| format!("Invalid config {}: {error}", path.display()))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && !was_explicit => {
                Self::default()
            }
            Err(error) => return Err(format!("Cannot read {}: {error}", path.display())),
        };
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), String> {
        if self.dock.is_empty() || self.dock.len() > 12 {
            return Err("dock must contain between 1 and 12 launchers".into());
        }
        for launcher in &self.dock {
            if launcher.program.is_empty() || launcher.program.contains('\0') {
                return Err(format!("Invalid program for launcher {:?}", launcher.label));
            }
            if launcher.label.trim().is_empty() || launcher.label.chars().count() > 24 {
                return Err("Launcher labels must contain 1–24 characters".into());
            }
            if launcher.args.iter().any(|argument| argument.contains('\0')) {
                return Err(format!("NUL byte in arguments for {:?}", launcher.label));
            }
        }
        // Chrono treats invalid directives as formatting errors. Validate before
        // passing user-provided format strings to Display, which may panic.
        if chrono::format::StrftimeItems::new(&self.clock_format)
            .any(|item| matches!(item, chrono::format::Item::Error))
        {
            return Err("clock_format contains an invalid strftime directive".into());
        }
        Ok(())
    }
}

fn default_path() -> PathBuf {
    let directory = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config")
        });
    directory.join("cn-desktop/shell.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_remain_literal_argv() {
        let config: Config = toml::from_str(
            r#"[[dock]]
label = "Test"
icon = "terminal"
program = "my-program"
args = ["a b", "$(touch impossible)", "; echo not-a-shell"]
"#,
        )
        .unwrap();
        config.validate().unwrap();
        assert_eq!(config.dock[0].args.len(), 3);
        assert_eq!(config.dock[0].args[1], "$(touch impossible)");
    }

    #[test]
    fn malformed_clock_and_empty_program_fail_early() {
        let mut config = Config {
            clock_format: "%Q".into(),
            ..Config::default()
        };
        assert!(config.validate().is_err());
        config.clock_format = "%H:%M".into();
        config.dock[0].program.clear();
        assert!(config.validate().is_err());
    }

    #[test]
    fn unknown_config_keys_are_not_silently_ignored() {
        assert!(toml::from_str::<Config>("clock_formt = '%H:%M'").is_err());
    }
}
