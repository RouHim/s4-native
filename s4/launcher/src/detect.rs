//! Finding the game, the repository and the built `s4play` without storing any path.
//!
//! Order (agreed): environment overrides, then the repository (current directory or the
//! launcher executable), then `extracted/s4`, then a `$HOME/Games` scan like the Linux
//! widescreen patcher, then the Lutris default install, then `s4play` on `PATH`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const GAME_FILES: [&str; 4] = [
    "S4.exe",
    "Exe/S4_Main.exe",
    "Exe/GfxEngine.dll",
    "Config/GameSettings.cfg",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Environment,
    Repository,
    GamesDirectory,
    Lutris,
    Build,
    Path,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub repo: Option<PathBuf>,
    pub game: Option<Found>,
    pub s4play: Option<Found>,
}

#[derive(Debug, Clone)]
pub struct DetectInput {
    pub env: HashMap<String, String>,
    pub cwd: PathBuf,
    pub exe: PathBuf,
    pub home: PathBuf,
}

impl DetectInput {
    pub fn from_process() -> Self {
        let env = std::env::vars_os()
            .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
            .collect();
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let exe = std::env::current_exe().unwrap_or_else(|_| cwd.join("s4launch"));
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        Self {
            env,
            cwd,
            exe,
            home,
        }
    }
}

pub fn detect(input: &DetectInput) -> Detection {
    let repo = input
        .env
        .get("S4_ROOT")
        .map(PathBuf::from)
        .filter(|p| is_repo(p))
        .or_else(|| find_repo(&input.cwd))
        .or_else(|| input.exe.parent().and_then(find_repo));

    let env_game = input
        .env
        .get("S4_GAME")
        .map(PathBuf::from)
        .filter(|p| is_game_dir(p));
    let game = env_game
        .map(|path| found_game(path, Source::Environment))
        .or_else(|| {
            let path = repo.as_ref()?.join("extracted/s4");
            is_game_dir(&path).then(|| found_game(path, Source::Repository))
        })
        .or_else(|| scan_games(&input.home).map(|path| found_game(path, Source::GamesDirectory)))
        .or_else(|| {
            let path = lutris_default(&input.home);
            is_game_dir(&path).then(|| found_game(path, Source::Lutris))
        });

    let env_player = input
        .env
        .get("S4PLAY")
        .map(PathBuf::from)
        .filter(|p| is_executable(p));
    let s4play = env_player
        .map(|path| Found {
            path,
            source: Source::Environment,
        })
        .or_else(|| {
            repo.as_ref().and_then(|r| {
                built_player(r).map(|path| Found {
                    path,
                    source: Source::Build,
                })
            })
        })
        .or_else(|| {
            find_on_path(&input.env, "s4play").map(|path| Found {
                path,
                source: Source::Path,
            })
        });

    Detection { repo, game, s4play }
}

fn found_game(path: PathBuf, source: Source) -> Found {
    let path = std::fs::canonicalize(&path).unwrap_or(path);
    Found { path, source }
}

fn is_repo(path: &Path) -> bool {
    path.join("Cargo.toml").is_file() && path.join("tools/setup.sh").is_file()
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn built_player(repo: &Path) -> Option<PathBuf> {
    let target = repo.join("target");
    let mut candidates = Vec::new();
    let direct = target.join("release/s4play");
    if is_executable(&direct) {
        candidates.push(direct);
    }
    if let Ok(entries) = std::fs::read_dir(&target) {
        for entry in entries.flatten() {
            let path = entry.path().join("release/s4play");
            if is_executable(&path) {
                candidates.push(path);
            }
        }
    }
    candidates.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    candidates.pop()
}

/// A directory holding the supported GOG layout (file contents are checked separately by setup).
pub fn is_game_dir(path: &Path) -> bool {
    GAME_FILES.iter().all(|f| path.join(f).is_file())
}

/// Walks `start` and its ancestors for the workspace marker (`Cargo.toml` + `tools/setup.sh`).
pub fn find_repo(start: &Path) -> Option<PathBuf> {
    let mut dir = Some(start);
    while let Some(path) = dir {
        if is_repo(path) {
            return Some(path.to_path_buf());
        }
        dir = path.parent();
    }
    None
}

/// Breadth-first scan of `$HOME/Games`, at most five directories deep.
pub fn scan_games(home: &Path) -> Option<PathBuf> {
    let root = home.join("Games");
    if !root.is_dir() {
        return None;
    }
    let mut queue = std::collections::VecDeque::from([(root, 0u32)]);
    while let Some((dir, depth)) = queue.pop_front() {
        if depth >= 5 {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) || path.is_dir() {
                if is_game_dir(&path) {
                    return Some(path);
                }
                queue.push_back((path, depth + 1));
            }
        }
    }
    None
}

pub fn lutris_default(home: &Path) -> PathBuf {
    home.join("lutris/gog/the-settlers-iv-gold-edition/drive_c/GOG Games/Settlers 4 Gold")
}

pub fn find_on_path(env: &HashMap<String, String>, name: &str) -> Option<PathBuf> {
    env.get("PATH")?
        .split(':')
        .filter(|d| !d.is_empty())
        .find_map(|dir| {
            let path = Path::new(dir).join(name);
            is_executable(&path).then_some(path)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, write};
    use std::os::unix::fs::PermissionsExt;

    fn make_game(root: impl AsRef<Path>) -> PathBuf {
        let game = root.as_ref().join("Settlers 4 Gold");
        for f in GAME_FILES {
            write(game.join(f), b"x");
        }
        game
    }

    fn make_repo(root: &Path) -> PathBuf {
        write(root.join("Cargo.toml"), b"[workspace]\n");
        write(root.join("tools/setup.sh"), b"#!/bin/sh\n");
        root.to_path_buf()
    }

    fn executable(path: &Path) {
        write(path, b"#!/bin/sh\n");
        let mut perms = std::fs::metadata(path).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms).unwrap();
    }

    fn input(root: &Path, env: &[(&str, &str)]) -> DetectInput {
        DetectInput {
            env: env
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            cwd: root.to_path_buf(),
            exe: root.join("bin/s4launch"),
            home: root.join("home"),
        }
    }

    #[test]
    fn game_layout_is_recognised() {
        let dir = TempDir::new("detect-layout");
        let game = make_game(dir.path());
        assert!(is_game_dir(&game));
        std::fs::remove_file(game.join("Exe/GfxEngine.dll")).unwrap();
        assert!(!is_game_dir(&game));
    }

    #[test]
    fn repository_is_found_from_a_nested_directory() {
        let dir = TempDir::new("detect-repo");
        let repo = make_repo(dir.path());
        std::fs::create_dir_all(repo.join("a/b/c")).unwrap();
        assert_eq!(find_repo(&repo.join("a/b/c")), Some(repo.clone()));
        let outside = TempDir::new("detect-repo-outside");
        assert_eq!(find_repo(outside.path()), None);
    }

    #[test]
    fn environment_game_wins_over_repository() {
        let dir = TempDir::new("detect-env-game");
        let repo = make_repo(dir.path());
        let linked = make_game(repo.join("extracted"));
        let elsewhere = make_game(dir.path().join("elsewhere"));
        let mut i = input(&repo, &[("S4_GAME", elsewhere.to_str().unwrap())]);
        i.cwd = repo.clone();
        i.exe = repo.join("target/release/s4launch");
        let d = detect(&i);
        let found = d.game.unwrap();
        assert_eq!(found.path, elsewhere);
        assert_ne!(found.path, linked);
        assert_eq!(found.source, Source::Environment);
    }

    #[test]
    fn repository_extracted_game_is_next() {
        let dir = TempDir::new("detect-extracted");
        let repo = make_repo(dir.path());
        let game = make_game(repo.join("extracted"));
        std::os::unix::fs::symlink(&game, repo.join("extracted/s4")).unwrap();
        let mut i = input(&repo, &[]);
        i.cwd = repo.clone();
        let d = detect(&i);
        assert_eq!(d.repo, Some(repo));
        let found = d.game.unwrap();
        assert_eq!(found.path, game);
        assert_eq!(found.source, Source::Repository);
    }

    #[test]
    fn games_directory_scan_beats_lutris() {
        let dir = TempDir::new("detect-games-scan");
        let home = dir.path().join("home");
        let scanned = make_game(home.join("Games/GOG/Settlers"));
        let lutris =
            make_game(home.join("lutris/gog/the-settlers-iv-gold-edition/drive_c/GOG Games"));
        assert!(scanned.exists() && lutris.exists());
        let i = input(dir.path(), &[]);
        let d = detect(&i);
        let found = d.game.unwrap();
        assert_eq!(found.path, scanned);
        assert_eq!(found.source, Source::GamesDirectory);
    }

    #[test]
    fn lutris_is_the_last_game_location() {
        let dir = TempDir::new("detect-lutris");
        let home = dir.path().join("home");
        let lutris =
            make_game(home.join("lutris/gog/the-settlers-iv-gold-edition/drive_c/GOG Games"));
        let i = input(dir.path(), &[]);
        let d = detect(&i);
        let found = d.game.unwrap();
        assert_eq!(found.path, lutris);
        assert_eq!(found.source, Source::Lutris);
    }

    #[test]
    fn a_deep_games_scan_is_bounded() {
        let dir = TempDir::new("detect-depth");
        let home = dir.path().join("home");
        let deep = make_game(home.join("Games/1/2/3/4/5/6"));
        assert!(scan_games(&home).is_none(), "found {deep:?}");
    }

    #[test]
    fn games_scan_stops_after_five_levels() {
        let dir = TempDir::new("detect-boundary");
        let home = dir.path().join("home");
        let at_five = make_game(home.join("Games/1/2/3/4"));
        assert_eq!(scan_games(&home), Some(at_five));

        let dir = TempDir::new("detect-boundary-deep");
        let home = dir.path().join("home");
        make_game(home.join("Games/1/2/3/4/5"));
        assert!(scan_games(&home).is_none());
    }

    #[test]
    fn build_output_and_path_are_fallbacks() {
        let dir = TempDir::new("detect-player");
        let repo = make_repo(dir.path());
        let built = repo.join("target/x86_64-unknown-linux-gnu/release/s4play");
        executable(&built);
        let mut i = input(&repo, &[]);
        i.cwd = repo.clone();
        let d = detect(&i);
        let found = d.s4play.unwrap();
        assert_eq!(found.path, built);
        assert_eq!(found.source, Source::Build);

        let installed = TempDir::new("detect-player-installed");
        let bin = installed.path().join("bin");
        executable(&bin.join("s4play"));
        let i = input(installed.path(), &[("PATH", bin.to_str().unwrap())]);
        let d = detect(&i);
        let found = d.s4play.unwrap();
        assert_eq!(found.path, bin.join("s4play"));
        assert_eq!(found.source, Source::Path);
    }

    #[test]
    fn environment_player_wins_over_build() {
        let dir = TempDir::new("detect-env-player");
        let repo = make_repo(dir.path());
        let built = repo.join("target/x86_64-unknown-linux-gnu/release/s4play");
        executable(&built);
        let chosen = dir.path().join("chosen/s4play");
        executable(&chosen);
        let mut i = input(&repo, &[("S4PLAY", chosen.to_str().unwrap())]);
        i.cwd = repo.clone();
        let d = detect(&i);
        let found = d.s4play.unwrap();
        assert_eq!(found.path, chosen);
        assert_eq!(found.source, Source::Environment);
    }

    #[test]
    fn invalid_environment_paths_are_ignored() {
        let dir = TempDir::new("detect-invalid-env");
        let home = dir.path().join("home");
        let game = make_game(home.join("Games/Settlers"));
        let i = input(
            dir.path(),
            &[("S4_GAME", "/does/not/exist"), ("S4ROOT", "/nope")],
        );
        let d = detect(&i);
        let found = d.game.unwrap();
        assert_eq!(found.path, game);
        assert_eq!(found.source, Source::GamesDirectory);
    }
}
