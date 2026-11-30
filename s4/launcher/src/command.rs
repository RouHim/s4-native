//! Building the setup, check and launch commands (kept separate from spawning them for tests).

use crate::screen::{Resolution, Scale};
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

fn repo_dir(script: &Path) -> Option<&Path> {
    script.parent().and_then(Path::parent)
}

fn script_command(script: &Path, args: Vec<OsString>) -> Command {
    let mut command = Command::new("bash");
    command.args(args);
    if let Some(repo) = repo_dir(script) {
        command.current_dir(repo);
    }
    command
}

pub fn setup_command(script: &Path, input: &Path, force: bool) -> Command {
    script_command(script, setup_args(script, input, force))
}

pub fn check_command(script: &Path, input: &Path) -> Command {
    script_command(script, check_args(script, input))
}

pub fn launch_command(s4play: &Path, game: &Path, resolution: Resolution, scale: Scale) -> Command {
    let mut command = Command::new(s4play);
    command.args(launch_args(game, resolution, scale));
    command
}

pub fn setup_args(script: &Path, input: &Path, force: bool) -> Vec<OsString> {
    let mut args = vec![script.into(), input.into()];
    if force {
        args.push("--force".into());
    }
    args
}

pub fn check_args(script: &Path, input: &Path) -> Vec<OsString> {
    vec![script.into(), input.into(), "--check".into()]
}

pub fn launch_args(game: &Path, resolution: Resolution, scale: Scale) -> Vec<OsString> {
    vec![
        game.into(),
        "--resolution".into(),
        resolution.as_arg().into(),
        "--scale".into(),
        scale.as_arg().into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(args: Vec<OsString>) -> Vec<String> {
        args.into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn setup_runs_the_supported_script() {
        let script = Path::new("/repo/tools/setup.sh");
        let input = Path::new("/games/Settlers 4 Gold");
        assert_eq!(
            strings(setup_args(script, input, false)),
            ["/repo/tools/setup.sh", "/games/Settlers 4 Gold"]
        );
        assert_eq!(
            strings(setup_args(script, input, true)),
            ["/repo/tools/setup.sh", "/games/Settlers 4 Gold", "--force"]
        );
    }

    #[test]
    fn check_is_non_mutating() {
        let script = Path::new("/repo/tools/setup.sh");
        let input = Path::new("/games/Settlers 4 Gold");
        assert_eq!(
            strings(check_args(script, input)),
            ["/repo/tools/setup.sh", "/games/Settlers 4 Gold", "--check"]
        );
    }

    #[test]
    fn launch_passes_the_cli_contract() {
        let game = Path::new("/games/Settlers 4 Gold");
        assert_eq!(
            strings(launch_args(
                game,
                Resolution::Size(3440, 1440),
                Scale::Linear
            )),
            [
                "/games/Settlers 4 Gold",
                "--resolution",
                "3440x1440",
                "--scale",
                "linear"
            ]
        );
        assert_eq!(
            strings(launch_args(game, Resolution::Keep, Scale::Integer)),
            [
                "/games/Settlers 4 Gold",
                "--resolution",
                "keep",
                "--scale",
                "integer"
            ]
        );
    }

    #[test]
    fn setup_accepts_an_installer_file() {
        let script = Path::new("/repo/tools/setup.sh");
        let installer = Path::new("/home/user/Downloads/setup_the_settlers_4_gold_2.50.1516.exe");
        assert_eq!(
            strings(setup_args(script, installer, false))[1],
            installer.to_string_lossy()
        );
    }

    #[test]
    fn commands_are_built_with_the_expected_program_and_directory() {
        let script = Path::new("/repo/tools/setup.sh");
        let cmd = setup_command(script, Path::new("/games/S4"), false);
        assert_eq!(cmd.get_program(), "bash");
        assert_eq!(cmd.get_current_dir(), Some(Path::new("/repo")));

        let s4play = Path::new("/repo/target/x86_64-unknown-linux-gnu/release/s4play");
        let cmd = launch_command(
            s4play,
            Path::new("/games/S4"),
            Resolution::Auto,
            Scale::PixelArt,
        );
        assert_eq!(cmd.get_program(), s4play);
        assert_eq!(cmd.get_args().count(), 5);
    }
}
