use std::fmt;

pub const USAGE: &str = "Usage: noir-lock [--monitor CONNECTOR]

Lock the Wayland session until the owner authenticates with PAM.
  --monitor CONNECTOR      Show the password field on this output.
  -h, --help               Show this help.
  -V, --version            Show the version.

Example: noir-lock --monitor DP-1";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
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
