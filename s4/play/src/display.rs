//! Screen resolution: which of the game's screen modes to use, and how big the window starts.
//!
//! The game knows four screen modes, chosen by `Screenmode` in `Config/GameSettings.cfg`:
//! 1 = 800x600, 2 = 1024x768, 3 = 1280x1024, and 4, the widescreen slot. The original's mode 4 is
//! 1600x1200; here mode 4 takes its size from [`WIDTH_SLOT`] and [`HEIGHT_SLOT`] in guest memory, which this
//! program writes before the game starts. The lifted GfxEngine reads those two values (`--imm-from` in
//! `tools/lift_all.sh`), so any resolution works without translating the game again. The game reads the
//! config file at start-up, so the choice is written before the game is loaded; the game rewrites the file
//! itself when it saves its settings.
//!
//! The game also keeps the mode sizes in a table in its data; entry 4 is changed in memory after the game is
//! loaded (nothing on disk changes), so that both agree. The engine renders any size with the layout of the
//! 1280x1024 mode, so the map view simply gets bigger.

use std::path::Path;

/// Guest addresses of the two 32-bit values the lifted GfxEngine reads for mode 4 (see `tools/lift_all.sh`).
/// They lie just above the main thread's stack (`0x7ff0_0000`, which grows down) and below the high
/// `VirtualAlloc` range, so nothing else maps there.
pub const WIDTH_SLOT: u32 = 0x7ff1_0000;
pub const HEIGHT_SLOT: u32 = WIDTH_SLOT + 4;

/// (mode number, width, height); mode 4's size is the default for the widescreen slot.
pub const MODES: [(u8, u32, u32); 4] = [(1, 800, 600), (2, 1024, 768), (3, 1280, 1024), (4, 1920, 1080)];

/// The widescreen mode whose size comes from guest memory.
pub const WIDESCREEN_MODE: u8 = 4;

/// Bounds for sizes chosen on the command line or taken from the desktop.
pub const MIN_SIZE: (u32, u32) = (800, 600);
pub const MAX_SIZE: (u32, u32) = (7680, 4320);

/// Guest address of the game's table of screen sizes (four pairs of 32-bit width, height), in `S4_Main.exe` of
/// GOG 2.50.1516. Checked before it is changed.
pub const SIZE_TABLE: u32 = 0x665b48;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Choice {
    /// The biggest standard widescreen size that fits the desktop.
    Auto,
    /// Leave the setting of the game folder alone.
    Keep,
    /// One of the game's small built-in modes (1 to 3).
    Mode(u8),
    /// The widescreen mode (4) at any size.
    Size(u32, u32),
}

/// Parses `WxH` within [`MIN_SIZE`]..=[`MAX_SIZE`], or `None` for anything else.
fn parse_size(s: &str) -> Option<(u32, u32)> {
    let (w, h) = s.split_once('x')?;
    let w: u32 = w.trim().parse().ok()?;
    let h: u32 = h.trim().parse().ok()?;
    if w < MIN_SIZE.0 || h < MIN_SIZE.1 || w > MAX_SIZE.0 || h > MAX_SIZE.1 {
        return None;
    }
    Some((w, h))
}

/// `auto`, `keep`, `800x600`, `1024x768`, `1280x1024`, any `WxH` (for example `1920x1080`, `2560x1440`,
/// `3440x1440` or `3840x2160`), or the mode number 1 to 3. `hd`/`fhd`/`1080p` mean 1920x1080.
pub fn parse_choice(s: &str) -> Result<Choice, String> {
    let s = s.trim().to_ascii_lowercase();
    match s.as_str() {
        "auto" | "" => return Ok(Choice::Auto),
        "keep" => return Ok(Choice::Keep),
        "hd" | "fhd" | "1080p" => return Ok(Choice::Size(1920, 1080)),
        "1" => return Ok(Choice::Mode(1)),
        "2" => return Ok(Choice::Mode(2)),
        "3" => return Ok(Choice::Mode(3)),
        "4" => return Ok(Choice::Size(size_of(WIDESCREEN_MODE).0, size_of(WIDESCREEN_MODE).1)),
        _ => {}
    }
    for (n, w, h) in MODES.iter().take(3) {
        if s == format!("{w}x{h}") {
            return Ok(Choice::Mode(*n));
        }
    }
    if let Some(size) = parse_size(&s) {
        return Ok(Choice::Size(size.0, size.1));
    }
    Err(format!(
        "unknown resolution {s:?}: use auto, keep, 800x600, 1024x768, 1280x1024, 1920x1080, or any WxH from {}x{} to {}x{}",
        MIN_SIZE.0, MIN_SIZE.1, MAX_SIZE.0, MAX_SIZE.1
    ))
}

/// Standard widescreen sizes for `auto`, largest first; a little more than the usable height is accepted
/// because the window starts at 90% of the size anyway (and desktop panels take a strip off the height).
const AUTO_MODES: [(u32, u32); 11] = [
    (7680, 4320), // 8K
    (5120, 2880), // 5K
    (3840, 2160), // 4K
    (3440, 1440), // ultrawide
    (2560, 1600),
    (2560, 1440),
    (2560, 1080),
    (1920, 1200),
    (1920, 1080),
    (1600, 900),
    (1280, 720),
];

/// The size for a desktop whose usable area is `usable`: the biggest standard widescreen mode that fits
/// (4K on a 4K desktop, 1440p on 1440p, and so on), else the usable area itself. The window (not full screen)
/// starts at 90% of it.
pub fn auto_choice(usable: (i32, i32)) -> Choice {
    let w = usable.0.max(1) as u32;
    let h = usable.1.max(1) as u32;
    for (mw, mh) in AUTO_MODES {
        if w >= mw && h + 48 >= mh {
            return Choice::Size(mw, mh);
        }
    }
    let w = w.clamp(MIN_SIZE.0, MAX_SIZE.0) & !1;
    let h = h.clamp(MIN_SIZE.1, MAX_SIZE.1) & !1;
    Choice::Size(w, h)
}

/// The game mode (value of `Screenmode`) a choice needs, if it names one.
pub fn mode_of(c: &Choice) -> Option<u8> {
    match c {
        Choice::Mode(m) => Some(*m),
        Choice::Size(..) => Some(WIDESCREEN_MODE),
        _ => None,
    }
}

pub fn size_of(mode: u8) -> (u32, u32) {
    MODES.iter().find(|m| m.0 == mode).map(|m| (m.1, m.2)).unwrap_or((800, 600))
}

/// The screen size a choice gives. `kept` is the mode stored in the game folder (for `Keep`); a kept mode 4
/// uses `desktop`, since its size is not in the file.
pub fn size_of_choice(c: &Choice, kept: Option<u8>, desktop: (u32, u32)) -> (u32, u32) {
    match c {
        Choice::Size(w, h) => (*w, *h),
        Choice::Mode(m) => size_of(*m),
        Choice::Auto => desktop,
        Choice::Keep => match kept.unwrap_or(1) {
            WIDESCREEN_MODE => desktop,
            m => size_of(m),
        },
    }
}

/// Changes entry 4 of the game's table of screen sizes (1600x1200 in the original) to `size`, when the table is
/// the expected one. Returns whether it did. `mem` is the loaded game's address space.
pub fn patch_size_table(mem: &s4_x86::Mem, size: (u32, u32)) -> bool {
    let at = SIZE_TABLE + 3 * 8;
    if mem.r32(at) != 1600 || mem.r32(at + 4) != 1200 || mem.r32(SIZE_TABLE) != 800 || mem.r32(SIZE_TABLE + 4) != 600 {
        return false;
    }
    mem.w32(at, size.0);
    mem.w32(at + 4, size.1);
    true
}

/// The `Screenmode` currently stored in the file, if any.
pub fn read_mode(game: &Path) -> Option<u8> {
    let text = std::fs::read_to_string(game.join("Config/GameSettings.cfg")).ok()?;
    text.lines().find_map(|l| l.trim().strip_prefix("Screenmode")?.trim_start().strip_prefix('=')?.trim().parse().ok())
}

/// Stores `mode` in `Config/GameSettings.cfg` (keeping the file's line endings and everything else). Returns
/// whether the file changed. A missing file or key is left alone: the game then uses its default.
pub fn write_mode(game: &Path, mode: u8) -> std::io::Result<bool> {
    write_keys(game, &[("Screenmode", mode as u32)])
}

/// Sets the game's two hardware-rendering switches (terrain and objects through Direct3D) on or off.
pub fn write_hardware(game: &Path, on: bool) -> std::io::Result<bool> {
    write_keys(game, &[("LandscapeHardware", on as u32), ("ObjectHardware", on as u32)])
}

fn write_keys(game: &Path, keys: &[(&str, u32)]) -> std::io::Result<bool> {
    let path = game.join("Config/GameSettings.cfg");
    let Ok(text) = std::fs::read_to_string(&path) else { return Ok(false) };
    let mut changed = false;
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let t = line.trim_start();
        let key = keys.iter().find(|(k, _)| t.strip_prefix(k).is_some_and(|r| r.trim_start().starts_with('=')));
        if let Some((k, v)) = key {
            let indent = &line[..line.len() - t.len()];
            let eol = &line[line.trim_end_matches(['\r', '\n']).len()..];
            let new = format!("{indent}{k} = {v}{eol}");
            changed |= new != line;
            out.push_str(&new);
        } else {
            out.push_str(line);
        }
    }
    if changed {
        std::fs::write(&path, out)?;
    }
    Ok(changed)
}

/// The size of the window when the game is not full screen: the mode's size, reduced to fit in 90% of the
/// desktop's usable area. (The game starts full screen; Alt+Enter switches to this window.)
pub fn window_size(frame: (u32, u32), usable: (i32, i32)) -> (i32, i32) {
    let (fw, fh) = (frame.0 as f64, frame.1 as f64);
    let k = (usable.0 as f64 * 0.9 / fw).min(usable.1 as f64 * 0.9 / fh).min(1.0);
    ((fw * k).round() as i32, (fh * k).round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices() {
        assert_eq!(parse_choice("auto"), Ok(Choice::Auto));
        assert_eq!(parse_choice("1280X1024"), Ok(Choice::Mode(3)));
        assert_eq!(parse_choice("800x600"), Ok(Choice::Mode(1)));
        assert_eq!(parse_choice("1920x1080"), Ok(Choice::Size(1920, 1080)));
        assert_eq!(parse_choice("HD"), Ok(Choice::Size(1920, 1080)));
        assert_eq!(parse_choice("2560x1440"), Ok(Choice::Size(2560, 1440)));
        assert_eq!(parse_choice("3440x1440"), Ok(Choice::Size(3440, 1440)));
        assert_eq!(parse_choice("3840x2160"), Ok(Choice::Size(3840, 2160)));
        assert_eq!(parse_choice("1920x1200"), Ok(Choice::Size(1920, 1200)));
        assert_eq!(parse_choice("2"), Ok(Choice::Mode(2)));
        assert_eq!(parse_choice("keep"), Ok(Choice::Keep));
        assert!(parse_choice("640x480").is_err());
        assert!(parse_choice("7681x2160").is_err());
    }

    #[test]
    fn auto_follows_the_desktop() {
        assert_eq!(auto_choice((3840, 2160)), Choice::Size(3840, 2160));
        assert_eq!(auto_choice((3840, 2120)), Choice::Size(3840, 2160));
        assert_eq!(auto_choice((3440, 1440)), Choice::Size(3440, 1440));
        assert_eq!(auto_choice((2560, 1400)), Choice::Size(2560, 1440));
        assert_eq!(auto_choice((2560, 1080)), Choice::Size(2560, 1080));
        assert_eq!(auto_choice((1920, 1050)), Choice::Size(1920, 1080));
        assert_eq!(auto_choice((1366, 768)), Choice::Size(1280, 720));
        assert_eq!(auto_choice((1024, 600)), Choice::Size(1024, 600));
        assert_eq!(auto_choice((100, 100)), Choice::Size(800, 600));
    }

    #[test]
    fn the_widescreen_slot_is_two_dwords() {
        assert_eq!(HEIGHT_SLOT, WIDTH_SLOT + 4);
        assert_eq!(mode_of(&Choice::Size(3840, 2160)), Some(WIDESCREEN_MODE));
        assert_eq!(size_of_choice(&Choice::Size(3840, 2160), None, (1920, 1080)), (3840, 2160));
        assert_eq!(size_of_choice(&Choice::Keep, Some(WIDESCREEN_MODE), (2560, 1440)), (2560, 1440));
        assert_eq!(size_of_choice(&Choice::Keep, Some(2), (2560, 1440)), (1024, 768));
    }

    #[test]
    fn window_fits_the_desktop() {
        assert_eq!(window_size((800, 600), (1920, 1050)), (800, 600));
        let (w, h) = window_size((1280, 1024), (1920, 1050));
        assert!(h <= 945 && w * 1024 == h * 1280 || (w * 1024 - h * 1280).abs() < 1024, "{w}x{h}");
    }

    #[test]
    fn the_file_keeps_its_line_endings() {
        let dir = std::env::temp_dir().join(format!("s4disp-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Config")).unwrap();
        let f = dir.join("Config/GameSettings.cfg");
        std::fs::write(&f, "[GAMESETTINGS]\r\n{\r\n    Screenmode = 1\r\n    Other = 5\r\n}").unwrap();
        assert_eq!(read_mode(&dir), Some(1));
        assert!(write_mode(&dir, 3).unwrap());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "[GAMESETTINGS]\r\n{\r\n    Screenmode = 3\r\n    Other = 5\r\n}");
        assert!(!write_mode(&dir, 3).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
