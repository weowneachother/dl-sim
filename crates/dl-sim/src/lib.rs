//! Shared command-line helpers for the dl-sim binaries.
//!
//! Every binary offers `-h`/`--help`, reports a missing scenario argument
//! with exit code 2, and reports an unreadable or invalid scenario file as
//! a single line on stderr with exit code 1, instead of panicking.

use serde::de::DeserializeOwned;
use std::fmt::Display;

/// True when any argument asks for help (`-h` or `--help`).
pub fn help_requested<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter()
        .any(|arg| matches!(arg.as_ref(), "-h" | "--help"))
}

/// Print `help` and exit 0 when `-h`/`--help` appears in the arguments.
pub fn check_help(help: &str) {
    if help_requested(std::env::args().skip(1)) {
        print!("{help}");
        std::process::exit(0);
    }
}

/// The scenario path from the first argument.
///
/// When it is missing, print an error plus `help` to stderr and exit 2.
pub fn scenario_path(help: &str) -> String {
    match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            eprintln!("error: missing scenario file\n\n{help}");
            std::process::exit(2);
        }
    }
}

/// Read a scenario file, naming the path when it cannot be read.
pub fn read_scenario(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|err| format!("cannot read scenario '{path}': {err}"))
}

/// Unwrap a scenario result, or print it as one `error: ...` line on
/// stderr (whitespace collapsed) and exit 1.
pub fn scenario_or_exit<T, E: Display>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(err) => {
            let message = err
                .to_string()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            eprintln!("error: {message}");
            std::process::exit(1);
        }
    }
}

/// Read and parse the TOML scenario at `path`, exiting as described above
/// when the file is unreadable or its contents are invalid.
pub fn load_scenario<T: DeserializeOwned>(path: &str) -> T {
    let text = scenario_or_exit(read_scenario(path));
    scenario_or_exit(
        toml::from_str(&text)
            .map_err(|err| format!("invalid TOML in scenario '{path}': {err}")),
    )
}

#[cfg(test)]
mod tests {
    use super::help_requested;

    #[test]
    fn help_flags_are_recognised() {
        assert!(help_requested(["-h"]));
        assert!(help_requested(["scenario.toml", "--help"]));
        assert!(!help_requested(["scenario.toml"]));
        assert!(!help_requested(["--trace"]));
        assert!(!help_requested(Vec::<&str>::new()));
    }
}
