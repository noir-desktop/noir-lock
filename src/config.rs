use crate::monitor::is_valid_connector;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub wallpaper: Option<PathBuf>,
    pub avatar: Option<PathBuf>,
    pub name: Option<String>,
    pub monitor: Option<String>,
    /// Blur the wallpaper behind the dark layer. `false` leaves the image sharp.
    pub blur: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            wallpaper: None,
            avatar: None,
            name: None,
            monitor: None,
            blur: true,
        }
    }
}

fn resolve_path(raw: &str, home: &Path) -> Option<PathBuf> {
    if raw.is_empty() {
        return None;
    }
    if let Some(rest) = raw.strip_prefix("~/") {
        if rest.is_empty() || home.as_os_str().is_empty() {
            return None;
        }
        Some(home.join(rest))
    } else if raw == "~" || raw.starts_with('~') {
        None
    } else {
        let path = Path::new(raw);
        if path.is_absolute() && !raw.contains("://") {
            Some(path.to_path_buf())
        } else {
            None
        }
    }
}

fn clean_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let cut: String = trimmed.chars().take(64).collect();
    if cut.is_empty() { None } else { Some(cut) }
}

pub fn parse(text: &str, home: &Path) -> Config {
    let table: toml::Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(_) => {
            eprintln!("warning: ignoring invalid lock config; using defaults");
            return Config::default();
        }
    };
    let table = Some(&table);
    let get_str = |key: &str| -> Option<Option<String>> {
        let table = table?;
        match table.get(key) {
            None => None,
            Some(toml::Value::String(value)) => Some(Some(value.clone())),
            Some(_) => {
                eprintln!("warning: ignoring invalid lock config value for `{key}`");
                Some(None)
            }
        }
    };

    let name = match get_str("name") {
        Some(Some(raw)) => clean_name(&raw),
        Some(None) => None,
        None => None,
    };

    let mut wallpaper = None;
    if let Some(Some(raw)) = get_str("wallpaper") {
        match resolve_path(&raw, home) {
            Some(path) => wallpaper = Some(path),
            None => eprintln!("warning: ignoring invalid lock config value for `wallpaper`"),
        }
    }

    let mut avatar = None;
    if let Some(Some(raw)) = get_str("avatar") {
        match resolve_path(&raw, home) {
            Some(path) => avatar = Some(path),
            None => eprintln!("warning: ignoring invalid lock config value for `avatar`"),
        }
    }

    let monitor = match get_str("monitor") {
        Some(Some(raw)) => {
            if is_valid_connector(&raw) {
                Some(raw)
            } else {
                eprintln!("warning: ignoring invalid lock config value for `monitor`");
                None
            }
        }
        Some(None) => None,
        None => None,
    };

    let blur = match table.and_then(|t| t.get("blur")) {
        None => true,
        Some(toml::Value::Boolean(value)) => *value,
        Some(_) => {
            eprintln!("warning: ignoring invalid lock config value for `blur`");
            true
        }
    };

    Config {
        wallpaper,
        avatar,
        name,
        monitor,
        blur,
    }
}

pub fn config_path(xdg: Option<&str>, home: &Path) -> PathBuf {
    if let Some(dir) = xdg
        && !dir.is_empty()
        && Path::new(dir).is_absolute()
    {
        return Path::new(dir).join("noir-lock/config.toml");
    }
    home.join(".config/noir-lock/config.toml")
}

pub fn resolve_name(config: &Config, system_name: Option<&str>, login: &str) -> String {
    if let Some(name) = &config.name {
        return name.clone();
    }
    if let Some(system) = system_name {
        let first = system.split(',').next().unwrap_or("").trim();
        if !first.is_empty() {
            return first.to_string();
        }
    }
    login.to_string()
}

pub fn avatar_candidates(config: &Config, home: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(avatar) = &config.avatar {
        out.push(avatar.clone());
    }
    out.push(home.join(".face"));
    out
}

pub fn load_from_path(path: &Path) -> Config {
    let home = home_dir_fallback();
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => return Config::default(),
    };
    parse(&text, &home)
}

fn home_dir_fallback() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn load() -> Config {
    let home = home_dir_fallback();
    if home.as_os_str().is_empty() {
        return Config::default();
    }
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    let path = config_path(xdg.as_deref(), &home);
    match std::fs::read_to_string(&path) {
        Ok(text) => parse(&text, &home),
        Err(_) => Config::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> PathBuf {
        PathBuf::from("/var/tmp/tester")
    }

    #[test]
    fn missing_file_gives_empty_config() {
        assert_eq!(parse("", &home()), Config::default());
    }

    #[test]
    fn name_is_trimmed() {
        let config = parse("name = \"  Fernando Moreira  \"", &home());
        assert_eq!(config.name.as_deref(), Some("Fernando Moreira"));
    }

    #[test]
    fn home_relative_paths_expand() {
        let config = parse("avatar = \"~/Imagens/me1.jpg\"", &home());
        assert_eq!(config.avatar, Some(home().join("Imagens/me1.jpg")));
    }

    #[test]
    fn urls_and_relative_paths_are_absent() {
        let config = parse(
            "wallpaper = \"http://x/y.jpg\"\navatar = \"relativa.png\"",
            &home(),
        );
        assert_eq!(config.wallpaper, None);
        assert_eq!(config.avatar, None);
    }

    #[test]
    fn invalid_toml_gives_defaults() {
        let config = parse("name = [unclosed", &home());
        assert_eq!(config, Config::default());
    }

    #[test]
    fn wrong_type_keeps_other_fields() {
        let config = parse("name = 5\nwallpaper = \"/tmp/w.jpg\"", &home());
        assert_eq!(config.name, None);
        assert_eq!(config.wallpaper, Some(PathBuf::from("/tmp/w.jpg")));
    }

    #[test]
    fn gecos_first_field_wins_then_login() {
        let config = Config::default();
        assert_eq!(
            resolve_name(&config, Some("Fernando Moreira,,,"), "tester"),
            "Fernando Moreira"
        );
        assert_eq!(resolve_name(&config, Some(""), "tester"), "tester");
        assert_eq!(resolve_name(&config, None, "tester"), "tester");
    }

    #[test]
    fn avatar_candidates_fall_back_to_face() {
        let config = Config::default();
        assert_eq!(
            avatar_candidates(&config, &home()),
            vec![home().join(".face")]
        );
    }

    #[test]
    fn tilde_variants_are_absent() {
        let config = parse("avatar = \"~\"\nwallpaper = \"~other/x.jpg\"", &home());
        assert_eq!(config.avatar, None);
        assert_eq!(config.wallpaper, None);
    }

    #[test]
    fn home_relative_paths_are_absent_without_a_home() {
        let config = parse("avatar = \"~/me.jpg\"", Path::new(""));
        assert_eq!(config.avatar, None);
    }

    #[test]
    fn empty_name_is_absent_and_long_names_cut_at_64_chars() {
        let config = parse("name = \"   \"", &home());
        assert_eq!(config.name, None);
        let long = "a".repeat(100);
        let config = parse(&format!("name = \"{long}\""), &home());
        assert_eq!(config.name.unwrap().chars().count(), 64);
    }

    #[test]
    fn unknown_keys_are_ignored() {
        let config = parse("mystery = 1\nname = \"Ok\"", &home());
        assert_eq!(config.name.as_deref(), Some("Ok"));
    }

    #[test]
    fn config_path_prefers_absolute_xdg() {
        assert_eq!(
            config_path(Some("/tmp/xdg"), &home()),
            PathBuf::from("/tmp/xdg/noir-lock/config.toml")
        );
        assert_eq!(
            config_path(Some(""), &home()),
            home().join(".config/noir-lock/config.toml")
        );
        assert_eq!(
            config_path(Some("relativa"), &home()),
            home().join(".config/noir-lock/config.toml")
        );
    }

    #[test]
    fn monitor_key_is_read() {
        let config = parse("monitor = \"HDMI-A-1\"", &home());
        assert_eq!(config.monitor.as_deref(), Some("HDMI-A-1"));
    }

    #[test]
    fn invalid_monitor_values_are_ignored() {
        for raw in ["monitor = \"\"", "monitor = \"--x\"", "monitor = \"DP 1\""] {
            let config = parse(raw, &home());
            assert_eq!(config.monitor, None, "raw: {raw}");
        }
        let config = parse("monitor = 3\nname = \"Ok\"", &home());
        assert_eq!(config.monitor, None);
        assert_eq!(config.name.as_deref(), Some("Ok"));
    }

    #[test]
    fn missing_monitor_key_is_absent() {
        let config = parse("name = \"Ok\"", &home());
        assert_eq!(config.monitor, None);
    }

    #[test]
    fn load_reads_from_a_temp_dir() {
        let dir = std::env::temp_dir().join(format!("noir-lock-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("config.toml");
        std::fs::write(&path, "name = \"Temp User\"\n").unwrap();
        let config = load_from_path(&path);
        assert_eq!(config.name.as_deref(), Some("Temp User"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn blur_defaults_to_on() {
        assert!(parse("", &home()).blur);
        assert!(Config::default().blur);
    }

    #[test]
    fn blur_key_is_read() {
        assert!(!parse("blur = false", &home()).blur);
        assert!(parse("blur = true", &home()).blur);
    }

    #[test]
    fn invalid_blur_values_keep_the_blur_on() {
        for raw in ["blur = \"no\"", "blur = 0", "blur = [true]"] {
            assert!(parse(raw, &home()).blur, "{raw} should keep the blur on");
        }
    }

    #[test]
    fn other_keys_survive_an_invalid_blur() {
        let config = parse("blur = 1\nname = \"Ada\"", &home());
        assert_eq!(config.name.as_deref(), Some("Ada"));
        assert!(config.blur);
    }
}
