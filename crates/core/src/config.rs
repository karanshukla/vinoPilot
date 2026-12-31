//! Where source checkouts go, and whether the window uses the desktop's title
//! bar and colours. Shared by the CLI and the window, in `~/.config/vinopilot/config`, one `key = value` per line.

use std::path::{Path, PathBuf};

use crate::detect::Paths;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub source_root: PathBuf,
    /// `"system"`, `"light"`, or `"dark"`.
    pub theme: String,
    /// The desktop's title bar on the window instead of its own.
    pub system_title_bar: bool,
    /// The desktop's colours in the window instead of vinoPilot's.
    pub system_colors: bool,
    /// Check for updates once a day while the window stays open, not only when
    /// it opens.
    pub update_reminders: bool,
    /// Update vinoPilot itself then, if it's a release install.
    pub auto_update: bool,
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn file() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
        .join("vinopilot/config")
}

/// `~/Development` when there is one (where the vinoPilot checkouts
/// usually are), else `~/src`.
pub fn default_source_root(home: &Path) -> PathBuf {
    let dev = home.join("Development");
    if dev.is_dir() { dev } else { home.join("src") }
}

/// `~/x` to `$HOME/x`.
pub fn expand(text: &str, home: &Path) -> PathBuf {
    match text.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if text == "~" => home.to_path_buf(),
        None => PathBuf::from(text),
    }
}

fn parse_theme(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "light" => "light".into(),
        "dark" => "dark".into(),
        _ => "system".into(),
    }
}

pub fn parse(text: &str, home: &Path) -> Config {
    let mut config = Config {
        source_root: default_source_root(home),
        theme: "system".into(),
        system_title_bar: false,
        system_colors: false,
        update_reminders: false,
        auto_update: false,
    };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        match key.trim() {
            "source_root" if !value.is_empty() => config.source_root = expand(value, home),
            "theme" => config.theme = parse_theme(value),
            "system_title_bar" => config.system_title_bar = value == "true",
            "system_colors" => config.system_colors = value == "true",
            "update_reminders" => config.update_reminders = value == "true",
            "auto_update" => config.auto_update = value == "true",
            _ => {}
        }
    }
    config
}

impl Config {
    pub fn load() -> Config {
        let home = home();
        parse(&std::fs::read_to_string(file()).unwrap_or_default(), &home)
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = file();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.text())
    }

    fn text(&self) -> String {
        format!(
            "source_root = {}\ntheme = {}\nsystem_title_bar = {}\nsystem_colors = {}\nupdate_reminders = {}\nauto_update = {}\n",
            self.source_root.display(),
            parse_theme(&self.theme),
            self.system_title_bar,
            self.system_colors,
            self.update_reminders,
            self.auto_update
        )
    }

    pub fn paths(&self) -> Paths {
        Paths {
            home: home(),
            source_root: self.source_root.clone(),
            system_bin: PathBuf::from("/usr/bin"),
            system_flatpak: PathBuf::from("/var/lib/flatpak"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_source_root_and_expands_home() {
        let home = Path::new("/home/k");
        assert_eq!(
            parse("source_root = ~/code\n", home).source_root,
            PathBuf::from("/home/k/code")
        );
        assert_eq!(
            parse("# nothing\n", home).source_root,
            default_source_root(home)
        );
    }

    #[test]
    fn the_system_title_bar_and_colors_are_off_until_saved_on() {
        let home = Path::new("/home/k");
        let mut config = parse("source_root = /srv/code\n", home);
        assert!(!config.system_title_bar && !config.system_colors);
        config.system_title_bar = true;
        assert_eq!(parse(&config.text(), home), config);
        config.system_colors = true;
        assert_eq!(parse(&config.text(), home), config);
    }

    #[test]
    fn updates_are_neither_looked_for_nor_installed_until_saved_on() {
        let home = Path::new("/home/k");
        let mut config = parse("source_root = /srv/code\n", home);
        assert!(!config.update_reminders && !config.auto_update);
        config.update_reminders = true;
        config.auto_update = true;
        assert_eq!(parse(&config.text(), home), config);
    }
}
