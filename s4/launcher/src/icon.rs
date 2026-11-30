//! The window icon: the user's own game icon, modified in memory, with an original fallback.

use std::path::{Path, PathBuf};

pub const GOLD: [u8; 4] = [199, 160, 74, 255];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl IconImage {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            width,
            height,
            rgba,
        }
    }
}

/// The GOG icon in the game folder, if present.
pub fn find_game_icon(game: &Path) -> Option<PathBuf> {
    let mut icons: Vec<PathBuf> = std::fs::read_dir(game)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ico")))
        .collect();
    icons.sort();
    icons
        .iter()
        .find(|p| {
            p.file_name().is_some_and(|n| {
                n.to_string_lossy()
                    .to_ascii_lowercase()
                    .starts_with("goggame")
            })
        })
        .cloned()
        .or_else(|| icons.into_iter().next())
}

pub fn load(path: &Path) -> Result<IconImage, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Ico)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let rgba = image.to_rgba8();
    Ok(IconImage::new(rgba.width(), rgba.height(), rgba.into_raw()))
}

/// Adds a gold border and corner mark; the pixels are changed only in memory.
pub fn with_badge(mut icon: IconImage) -> IconImage {
    let (w, h) = (icon.width, icon.height);
    if w == 0 || h == 0 {
        return icon;
    }
    let border = (w.min(h) / 32).max(1);
    let mark = (w.min(h) / 4).max(2);
    let mut put = |x: u32, y: u32| {
        let i = ((y * w + x) * 4) as usize;
        icon.rgba[i..i + 4].copy_from_slice(&GOLD);
    };
    for y in 0..h {
        for x in 0..w {
            if x < border || y < border || x + border >= w || y + border >= h {
                put(x, y);
            }
        }
    }
    for y in h.saturating_sub(mark)..h.saturating_sub(border) {
        for x in w.saturating_sub(mark)..w.saturating_sub(border) {
            put(x, y);
        }
    }
    icon
}

/// The original launcher icon, embedded so a static binary works without a game folder.
pub fn fallback() -> Result<IconImage, String> {
    let image = image::load_from_memory(include_bytes!("../assets/s4launch.png"))
        .map_err(|e| format!("embedded launcher icon: {e}"))?;
    let rgba = image.to_rgba8();
    Ok(IconImage::new(rgba.width(), rgba.height(), rgba.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, write};
    use image::ImageEncoder;

    fn icon(width: u32, height: u32, color: [u8; 4]) -> IconImage {
        IconImage::new(
            width,
            height,
            color
                .iter()
                .copied()
                .cycle()
                .take((width * height * 4) as usize)
                .collect(),
        )
    }

    #[test]
    fn finds_the_gog_icon_first() {
        let dir = TempDir::new("icon-find");
        write(dir.path().join("gog.ico"), b"x");
        write(dir.path().join("goggame-1207659254.ico"), b"x");
        assert_eq!(
            find_game_icon(dir.path()).unwrap().file_name().unwrap(),
            "goggame-1207659254.ico"
        );
        std::fs::remove_file(dir.path().join("goggame-1207659254.ico")).unwrap();
        assert_eq!(
            find_game_icon(dir.path()).unwrap().file_name().unwrap(),
            "gog.ico"
        );
        std::fs::remove_file(dir.path().join("gog.ico")).unwrap();
        assert!(find_game_icon(dir.path()).is_none());
    }

    #[test]
    fn badge_marks_the_border_without_moving_the_centre() {
        let icon = icon(16, 16, [1, 2, 3, 255]);
        let marked = with_badge(icon.clone());
        assert_eq!(marked.rgba.len(), icon.rgba.len());
        let at = |x: u32, y: u32| {
            let i = ((y * 16 + x) * 4) as usize;
            &marked.rgba[i..i + 4]
        };
        assert_eq!(at(0, 0), GOLD);
        assert_eq!(at(8, 8), &[1, 2, 3, 255]);
    }

    #[test]
    fn decodes_an_ico() {
        let dir = TempDir::new("icon-decode");
        let path = dir.path().join("icon.ico");
        let rgba = icon(32, 32, [9, 8, 7, 255]).rgba;
        let file = std::fs::File::create(&path).unwrap();
        image::codecs::ico::IcoEncoder::new(file)
            .write_image(&rgba, 32, 32, image::ExtendedColorType::Rgba8)
            .unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!((loaded.width, loaded.height), (32, 32));
        assert_eq!(&loaded.rgba[..4], &[9, 8, 7, 255]);
    }

    #[test]
    fn original_fallback_icon_decodes() {
        let icon = fallback().unwrap();
        assert!(icon.width >= 64 && icon.height >= 64);
        assert_eq!(icon.rgba.len(), (icon.width * icon.height * 4) as usize);
    }

    #[test]
    fn load_reports_bad_files() {
        let dir = TempDir::new("icon-bad");
        let path = dir.path().join("bad.ico");
        write(&path, b"not an icon");
        assert!(load(&path).is_err());
    }
}
