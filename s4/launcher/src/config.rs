//! Last-used presentation settings, kept in the user's XDG config directory.
//!
//! Paths are deliberately not stored: detection runs every launch (see [`crate::detect`]).

use crate::screen::{Resolution, Scale};
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

pub const APP_DIR: &str = "s4-native";
pub const FILE_NAME: &str = "launcher.conf";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub resolution: Resolution,
    pub scale: Scale,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            resolution: Resolution::Auto,
            scale: Scale::PixelArt,
        }
    }
}

/// `$XDG_CONFIG_HOME/s4-native/launcher.conf`, else `$HOME/.config/s4-native/launcher.conf`.
pub fn config_path(env: &HashMap<String, String>, home: &Path) -> PathBuf {
    match env.get("XDG_CONFIG_HOME").map(String::as_str) {
        Some(xdg) if Path::new(xdg).is_absolute() => Path::new(xdg).join(APP_DIR).join(FILE_NAME),
        _ => home.join(".config").join(APP_DIR).join(FILE_NAME),
    }
}

/// Reads the config; a missing or unreadable file (or an unknown value) falls back to the default.
pub fn load(path: &Path) -> Config {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Config::default();
    };
    let mut config = Config::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "resolution" => {
                config.resolution = Resolution::parse(value).unwrap_or(Resolution::Auto)
            }
            "scale" => config.scale = Scale::parse(value).unwrap_or(Scale::PixelArt),
            _ => {}
        }
    }
    config
}

/// Writes the config atomically, creating the directory if needed.
pub fn save(path: &Path, config: &Config) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let name = path.file_name().map_or_else(
        || "launcher.conf".into(),
        |n| n.to_string_lossy().into_owned(),
    );
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    let body = format!(
        "resolution = {}\nscale = {}\n",
        config.resolution.as_arg(),
        config.scale.as_arg()
    );
    std::fs::write(&tmp, body)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, write};

    fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn xdg_config_home_wins() {
        let home = Path::new("/home/user");
        assert_eq!(
            config_path(&env(&[("XDG_CONFIG_HOME", "/x/cfg")]), home),
            PathBuf::from("/x/cfg/s4-native/launcher.conf")
        );
        assert_eq!(
            config_path(&env(&[("XDG_CONFIG_HOME", "")]), home),
            PathBuf::from("/home/user/.config/s4-native/launcher.conf")
        );
    }

    #[test]
    fn missing_file_uses_defaults() {
        let dir = TempDir::new("config-missing");
        assert_eq!(load(&dir.path().join("none.conf")), Config::default());
    }

    #[test]
    fn round_trips() {
        let dir = TempDir::new("config-roundtrip");
        let path = dir.path().join("nested/launcher.conf");
        let config = Config {
            resolution: Resolution::Size(3440, 1440),
            scale: Scale::Linear,
        };
        save(&path, &config).unwrap();
        assert_eq!(load(&path), config);
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1
        );
    }

    #[test]
    fn unknown_and_invalid_values_fall_back() {
        let dir = TempDir::new("config-invalid");
        let path = dir.path().join("launcher.conf");
        write(
            &path,
            b"# comment\nresolution = 640x480\nscale = bilinear\nfuture = 1\n",
        );
        assert_eq!(load(&path), Config::default());

        write(&path, b"resolution = keep\nscale = integer\n");
        assert_eq!(
            load(&path),
            Config {
                resolution: Resolution::Keep,
                scale: Scale::Integer
            }
        );
    }

    #[test]
    fn save_replaces_an_existing_file() {
        let dir = TempDir::new("config-replace");
        let path = dir.path().join("launcher.conf");
        write(&path, b"resolution = auto\nscale = pixelart\n");
        save(
            &path,
            &Config {
                resolution: Resolution::Size(3840, 2160),
                scale: Scale::Nearest,
            },
        )
        .unwrap();
        assert_eq!(load(&path).resolution, Resolution::Size(3840, 2160));
        assert_eq!(load(&path).scale, Scale::Nearest);
    }
}
