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
    xdg_config_file(xdg, home, "noir-lock/config.toml")
}

pub fn shell_config_path(xdg: Option<&str>, home: &Path) -> PathBuf {
    xdg_config_file(xdg, home, "noir-shell/config.json")
}

fn xdg_config_file(xdg: Option<&str>, home: &Path, relative: &str) -> PathBuf {
    if let Some(dir) = xdg
        && !dir.is_empty()
        && Path::new(dir).is_absolute()
    {
        return Path::new(dir).join(relative);
    }
    home.join(".config").join(relative)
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
    out.push(home.join(".face.icon"));
    out
}

pub fn parse_shell_profile(text: &str, home: &Path) -> (Option<String>, Option<PathBuf>) {
    let Some(profile_body) = find_top_level_object(text, "profile") else {
        return (None, None);
    };
    let name = find_top_level_string(profile_body, "name").and_then(|raw| clean_name(&raw));
    let avatar =
        find_top_level_string(profile_body, "avatar").and_then(|raw| resolve_path(&raw, home));
    (name, avatar)
}

pub fn parse_shell_wallpaper(text: &str, home: &Path) -> Option<PathBuf> {
    let wp_body = find_top_level_object(text, "wallpaper")?;
    let current = find_top_level_string(wp_body, "current")?;
    let trimmed = current.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(abs) = resolve_path(trimmed, home) {
        return Some(abs);
    }
    // Plain filename relative to wallpaper.directory (reject traversal or subpaths).
    if trimmed.contains('/') || trimmed.contains('\\') || trimmed == "." || trimmed == ".." {
        return None;
    }
    let dir_raw = find_top_level_string(wp_body, "directory")?;
    let dir = resolve_path(&dir_raw, home)?;
    Some(dir.join(trimmed))
}

pub fn merge_shell_profile(config: &mut Config, shell_text: &str, home: &Path) {
    let (shell_name, shell_avatar) = parse_shell_profile(shell_text, home);
    if shell_name.is_some() {
        config.name = shell_name;
    }
    if shell_avatar.is_some() {
        config.avatar = shell_avatar;
    }
    if let Some(shell_wallpaper) = parse_shell_wallpaper(shell_text, home) {
        config.wallpaper = Some(shell_wallpaper);
    }
}

fn find_top_level_object<'a>(json: &'a str, target_key: &str) -> Option<&'a str> {
    let bytes = json.as_bytes();
    let mut i = skip_ws(bytes, 0);
    if bytes.get(i) != Some(&b'{') {
        return None;
    }
    i += 1;
    loop {
        i = skip_ws(bytes, i);
        if i >= bytes.len() || bytes[i] == b'}' {
            return None;
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        let (key, next) = read_json_string(json, i)?;
        i = skip_ws(bytes, next);
        if bytes.get(i) != Some(&b':') {
            return None;
        }
        i = skip_ws(bytes, i + 1);
        let val_end = skip_json_value(bytes, i)?;
        if key == target_key && bytes.get(i) == Some(&b'{') {
            return Some(&json[i..val_end]);
        }
        i = val_end;
    }
}

fn find_top_level_string(json: &str, target_key: &str) -> Option<String> {
    let bytes = json.as_bytes();
    let mut i = skip_ws(bytes, 0);
    if bytes.get(i) != Some(&b'{') {
        return None;
    }
    i += 1;
    loop {
        i = skip_ws(bytes, i);
        if i >= bytes.len() || bytes[i] == b'}' {
            return None;
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        let (key, next) = read_json_string(json, i)?;
        i = skip_ws(bytes, next);
        if bytes.get(i) != Some(&b':') {
            return None;
        }
        i = skip_ws(bytes, i + 1);
        if key == target_key && bytes.get(i) == Some(&b'"') {
            let (val, _) = read_json_string(json, i)?;
            return Some(val);
        }
        i = skip_json_value(bytes, i)?;
    }
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn read_json_string(json: &str, start: usize) -> Option<(String, usize)> {
    let bytes = json.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some((out, i + 1)),
            b'\\' => {
                i += 1;
                let esc = *bytes.get(i)?;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    _ => out.push(esc as char),
                }
                i += 1;
            }
            _ => {
                let ch = json[i..].chars().next()?;
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    None
}

fn skip_json_value(bytes: &[u8], start: usize) -> Option<usize> {
    let first = *bytes.get(start)?;
    if first == b'"' {
        let mut i = start + 1;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                i += 2;
            } else if bytes[i] == b'"' {
                return Some(i + 1);
            } else {
                i += 1;
            }
        }
        return None;
    }
    if first == b'{' || first == b'[' {
        let mut depth = 0usize;
        let mut i = start;
        let mut in_str = false;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' if in_str => i += 1,
                b'"' => in_str = !in_str,
                b'{' | b'[' if !in_str => depth += 1,
                b'}' | b']' if !in_str => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
            i += 1;
        }
        return None;
    }
    let mut i = start;
    while i < bytes.len() && !matches!(bytes[i], b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r')
    {
        i += 1;
    }
    (i > start).then_some(i)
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
    let mut config = match std::fs::read_to_string(&path) {
        Ok(text) => parse(&text, &home),
        Err(_) => Config::default(),
    };
    let shell_path = shell_config_path(xdg.as_deref(), &home);
    if let Ok(shell_text) = std::fs::read_to_string(&shell_path) {
        merge_shell_profile(&mut config, &shell_text, &home);
    }
    config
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
            vec![home().join(".face"), home().join(".face.icon")]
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

    #[test]
    fn shell_config_path_prefers_absolute_xdg() {
        assert_eq!(
            shell_config_path(Some("/tmp/xdg"), &home()),
            PathBuf::from("/tmp/xdg/noir-shell/config.json")
        );
        assert_eq!(
            shell_config_path(None, &home()),
            home().join(".config/noir-shell/config.json")
        );
    }

    #[test]
    fn parse_shell_profile_extracts_name_and_avatar() {
        let raw = r#"{"bar":{"height":36},"profile":{"name":"  Ada \"L.\"  ","avatar":"~/Pictures/ada.png"}}"#;
        let (name, avatar) = parse_shell_profile(raw, &home());
        assert_eq!(name.as_deref(), Some("Ada \"L.\""));
        assert_eq!(avatar, Some(home().join("Pictures/ada.png")));
    }

    #[test]
    fn parse_shell_profile_ignores_invalid_or_missing_fields() {
        assert_eq!(parse_shell_profile("not json", &home()), (None, None));
        assert_eq!(
            parse_shell_profile(
                r#"{"profile":{"name":123,"avatar":"relative.png"}}"#,
                &home()
            ),
            (None, None)
        );
        assert_eq!(
            parse_shell_profile(r#"{"other":{"name":"Wrong"}}"#, &home()),
            (None, None)
        );
    }

    #[test]
    fn merge_shell_profile_prefers_shell_and_falls_back_to_lock() {
        let mut config = parse("name = \"Lock Name\"\navatar = \"~/lock.png\"", &home());
        merge_shell_profile(
            &mut config,
            r#"{"profile":{"name":"Shell Name","avatar":"/tmp/shell.png"}}"#,
            &home(),
        );
        assert_eq!(config.name.as_deref(), Some("Shell Name"));
        assert_eq!(config.avatar, Some(PathBuf::from("/tmp/shell.png")));

        let mut fallback = parse("name = \"Lock Name\"\navatar = \"~/lock.png\"", &home());
        merge_shell_profile(&mut fallback, r#"{}"#, &home());
        assert_eq!(fallback.name.as_deref(), Some("Lock Name"));
        assert_eq!(fallback.avatar, Some(home().join("lock.png")));
    }

    #[test]
    fn parse_shell_wallpaper_resolves_file_and_overrides_lock() {
        let raw = r#"{"wallpaper":{"directory":"~/Imagens/wallpapers","current":"wallhaven_5yrdl1.jpg"}}"#;
        assert_eq!(
            parse_shell_wallpaper(raw, &home()),
            Some(home().join("Imagens/wallpapers/wallhaven_5yrdl1.jpg"))
        );

        let mut config = parse("wallpaper = \"~/Imagens/other.jpg\"", &home());
        merge_shell_profile(&mut config, raw, &home());
        assert_eq!(
            config.wallpaper,
            Some(home().join("Imagens/wallpapers/wallhaven_5yrdl1.jpg"))
        );

        // Traversal or missing directory is rejected safely.
        assert_eq!(
            parse_shell_wallpaper(r#"{"wallpaper":{"directory":"~/w","current":"../x.jpg"}}"#, &home()),
            None
        );
    }
}
