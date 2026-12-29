use crate::absolute_path;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Command, Stdio};

/// Execute an explicit program and argument array; no shell parses filenames,
/// spaces, `$()`, semicolons, or wildcard characters.
///
/// This waits and reaps the child, so it belongs in a background worker. For a
/// graphical app that stays in the foreground, the worker lives until it exits.
pub fn run_program(program: &OsStr, args: &[OsString]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("Cannot start {}: {error}", program.to_string_lossy()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "{} exited with {status}",
            program.to_string_lossy()
        ))
    }
}

/// Ask the user's MIME association to open a file. Call only after explicit
/// activation in the UI. An absolute path prevents it being parsed as an option.
pub fn open_path(path: &Path) -> Result<(), String> {
    let path = absolute_path(path)?;
    run_program(OsStr::new("xdg-open"), &[path.into_os_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_program_produces_a_useful_error() {
        let result = run_program(OsStr::new("/nonexistent/cn-platform-test-program"), &[]);
        assert!(result.unwrap_err().contains("Cannot start"));
    }

    #[cfg(unix)]
    #[test]
    fn arguments_are_passed_literally_without_shell_expansion() {
        // /usr/bin/test sees an actual argument containing shell syntax. If the
        // adapter used a shell, expansion would change it and the comparison.
        let literal = OsString::from("$(printf injected); *");
        let result = run_program(
            OsStr::new("/usr/bin/test"),
            &[literal.clone(), OsString::from("="), literal],
        );
        assert!(result.is_ok(), "{result:?}");
        assert!(
            run_program(
                OsStr::new("/usr/bin/test"),
                &[
                    OsString::from("1"),
                    OsString::from("="),
                    OsString::from("2")
                ]
            )
            .is_err()
        );
    }
}
