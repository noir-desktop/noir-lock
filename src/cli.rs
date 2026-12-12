use std::fmt;

pub const USAGE: &str = "Usage: noir-lock [--monitor CONNECTOR] [--unlock-after SECONDS]

Request a Wayland session lock for the spike.
  --monitor CONNECTOR      Show the spike label on this output.
  --unlock-after SECONDS   Unlock after confirmation and a positive delay.
  -h, --help               Show this help.
  -V, --version            Show the version.

Example: noir-lock --monitor DP-1 --unlock-after 5";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
    pub unlock_after: Option<u32>,
    pub monitor: Option<String>,
    pub help: bool,
    pub version: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    Unknown(String),
    BadValue(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(flag) => write!(formatter, "unknown argument {flag:?}"),
            Self::BadValue(flag) => write!(formatter, "missing or invalid value for {flag}"),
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
            ("--", None) if args.len() == 0 => break,
            ("--monitor", value) => {
                let name = value.or_else(|| args.next()).ok_or_else(bad_value)?;
                if name.is_empty()
                    || name.starts_with('-')
                    || !name.bytes().all(|byte| byte.is_ascii_graphic())
                {
                    return Err(bad_value());
                }
                cli.monitor = Some(name.into());
            }
            ("--unlock-after", value) => {
                cli.unlock_after = Some(
                    value
                        .or_else(|| args.next())
                        .and_then(|seconds| seconds.parse::<std::num::NonZeroU32>().ok())
                        .ok_or_else(bad_value)?
                        .get(),
                );
            }
            _ => return Err(CliError::Unknown(argument.into())),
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
    fn parses_unlock_after_and_monitor() {
        let cli = parse_args(&args(&["--unlock-after", "5", "--monitor", "DP-1"])).unwrap();
        assert_eq!(cli.unlock_after, Some(5));
        assert_eq!(cli.monitor.as_deref(), Some("DP-1"));
        assert!(!cli.help);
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
    fn unlock_after_needs_a_number() {
        assert!(matches!(
            parse_args(&args(&["--unlock-after", "x"])),
            Err(CliError::BadValue(_))
        ));
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn missing_value_does_not_consume_another_flag() {
        let args = ["--monitor".into(), "--unlock-after".into(), "5".into()];
        assert!(matches!(parse_args(&args), Err(CliError::BadValue(_))));
    }

    #[test]
    fn zero_seconds_is_not_a_useful_spike() {
        assert!(matches!(
            parse_args(&["--unlock-after=0".into()]),
            Err(CliError::BadValue(_))
        ));
    }
}
