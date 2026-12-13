pub fn is_valid_connector(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && name.bytes().all(|byte| byte.is_ascii_graphic())
}

pub fn resolve_monitor(flag: Option<String>, config: Option<String>) -> Option<String> {
    flag.or(config)
}

#[derive(Debug, PartialEq, Eq)]
pub struct ColumnChoice {
    pub index: usize,
    pub fallback: bool,
}

pub fn pick_column_monitor(
    connectors: &[String],
    configured: Option<&str>,
) -> Option<ColumnChoice> {
    connectors.first()?;
    let index = configured.and_then(|name| connectors.iter().position(|item| item == name));
    Some(ColumnChoice {
        index: index.unwrap_or(0),
        fallback: configured.is_some() && index.is_none(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn configured_monitor_wins() {
        let choice = pick_column_monitor(&names(&["DP-1", "HDMI-A-1"]), Some("HDMI-A-1")).unwrap();
        assert_eq!(
            choice,
            ColumnChoice {
                index: 1,
                fallback: false
            }
        );
    }

    #[test]
    fn first_monitor_when_unconfigured() {
        let choice = pick_column_monitor(&names(&["DP-1", "HDMI-A-1"]), None).unwrap();
        assert_eq!(
            choice,
            ColumnChoice {
                index: 0,
                fallback: false
            }
        );
    }

    #[test]
    fn unknown_monitor_falls_back_to_first() {
        let choice = pick_column_monitor(&names(&["DP-1"]), Some("DP-9")).unwrap();
        assert_eq!(
            choice,
            ColumnChoice {
                index: 0,
                fallback: true
            }
        );
    }

    #[test]
    fn no_monitors_gives_none() {
        assert_eq!(pick_column_monitor(&[], Some("DP-1")), None);
    }

    #[test]
    fn flag_wins_over_config() {
        assert_eq!(
            resolve_monitor(Some("DP-1".into()), Some("HDMI-A-1".into())),
            Some("DP-1".into())
        );
    }

    #[test]
    fn config_without_flag() {
        assert_eq!(
            resolve_monitor(None, Some("HDMI-A-1".into())),
            Some("HDMI-A-1".into())
        );
    }

    #[test]
    fn neither_is_none() {
        assert_eq!(resolve_monitor(None, None), None);
    }

    #[test]
    fn connector_rule_matches_the_flag() {
        assert!(is_valid_connector("HDMI-A-1"));
        assert!(is_valid_connector("DP-1"));
        assert!(!is_valid_connector(""));
        assert!(!is_valid_connector("--x"));
        assert!(!is_valid_connector("DP 1"));
    }
}
