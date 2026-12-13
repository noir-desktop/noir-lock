use crate::monitor::is_valid_connector;
use std::fmt;

pub const USAGE: &str = "Usage: noir-lock [--monitor CONNECTOR]

Lock the Wayland session until the owner authenticates with PAM.
  --monitor CONNECTOR      Show the password field on this output. Overrides the monitor key of config.toml.
  --watch                  Watch logind and lock before suspend (no window).
  --notify-locked          Print \"locked\" once the session is locked.
  -h, --help               Show this help.
  -V, --version            Show the version.

Example: noir-lock --monitor DP-1";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
    pub monitor: Option<String>,
    pub help: bool,
    pub version: bool,
    pub watch: bool,
    pub notify_locked: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    Unknown(String),
    BadValue(String),
    Conflict(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(flag) => write!(formatter, "unknown argument {flag:?}"),
            Self::BadValue(flag) => write!(formatter, "missing or invalid value for {flag}"),
            Self::Conflict(flag) => write!(formatter, "cannot combine --watch with {flag}"),
        }
    }
}

pub fn parse_args(args: &[String]) -> Result<Cli, CliError> {
    let mut cli = Cli::default();
    let mut args = args.iter().map(String::as_str);
    while let Some(argument) = args.next() {
        let (flag, same_arg) = match argument.split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (argument, None),
        };
        let bad_value = || CliError::BadValue(flag.into());
        match (flag, same_arg) {
            ("-h" | "--help", None) => cli.help = true,
            ("-V" | "--version", None) => cli.version = true,
            ("--watch", None) => cli.watch = true,
            ("--notify-locked", None) => cli.notify_locked = true,
            ("--", None) if args.len() == 0 => break,
            ("--monitor", value) => {
                let name = value.or_else(|| args.next()).ok_or_else(bad_value)?;
                if !is_valid_connector(name) {
                    return Err(bad_value());
                }
                cli.monitor = Some(name.into());
            }
            _ => return Err(CliError::Unknown(argument.into())),
        }
    }
    if cli.watch {
        if cli.monitor.is_some() {
            return Err(CliError::Conflict("--monitor".into()));
        }
        if cli.notify_locked {
            return Err(CliError::Conflict("--notify-locked".into()));
        }
    }
    Ok(cli)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_monitor_and_help_defaults() {
        let cli = parse_args(&args(&["--monitor", "DP-1"])).unwrap();
        assert_eq!(cli.monitor.as_deref(), Some("DP-1"));
        assert!(!cli.help);
    }

    #[test]
    fn unlock_after_is_rejected() {
        assert_eq!(
            parse_args(&[concat!("--unlock", "-after").into(), "5".into()]),
            Err(CliError::Unknown(concat!("--unlock", "-after").into()))
        );
    }

    #[test]
    fn monitor_flag_still_parses() {
        let cli = parse_args(&["--monitor".into(), "DP-1".into()]).unwrap();
        assert_eq!(cli.monitor.as_deref(), Some("DP-1"));
    }

    #[test]
    fn usage_mentions_the_config_key() {
        assert!(USAGE.contains("Overrides the monitor key of config.toml."));
    }

    #[test]
    fn help_flag_is_parsed() {
        assert!(parse_args(&args(&["--help"])).unwrap().help);
    }

    #[test]
    fn unknown_flag_is_a_usage_error() {
        assert_eq!(
            parse_args(&args(&["--bogus"])),
            Err(CliError::Unknown("--bogus".into()))
        );
    }

    #[test]
    fn monitor_needs_a_connector() {
        assert!(matches!(
            parse_args(&args(&["--monitor"])),
            Err(CliError::BadValue(_))
        ));
    }

    #[test]
    fn watch_flag_is_parsed() {
        assert!(parse_args(&args(&["--watch"])).unwrap().watch);
    }

    #[test]
    fn notify_locked_flag_is_parsed() {
        assert!(
            parse_args(&args(&["--notify-locked"]))
                .unwrap()
                .notify_locked
        );
    }

    #[test]
    fn watch_conflicts_with_monitor() {
        assert_eq!(
            parse_args(&args(&["--watch", "--monitor", "DP-1"])),
            Err(CliError::Conflict("--monitor".into()))
        );
    }

    #[test]
    fn watch_conflicts_with_notify_locked() {
        assert_eq!(
            parse_args(&args(&["--watch", "--notify-locked"])),
            Err(CliError::Conflict("--notify-locked".into()))
        );
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn missing_value_does_not_consume_another_flag() {
        let args = ["--monitor".into(), "--help".into()];
        assert!(matches!(parse_args(&args), Err(CliError::BadValue(_))));
    }

    #[test]
    fn unlock_after_with_an_inline_value_is_rejected() {
        assert!(matches!(
            parse_args(&[concat!("--unlock", "-after=0").into()]),
            Err(CliError::Unknown(_))
        ));
    }
}
