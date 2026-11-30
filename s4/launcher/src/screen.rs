//! The resolution and scaling contract that `s4play` exposes on its command line.

pub const MIN_SIZE: (u32, u32) = (800, 600);
pub const MAX_SIZE: (u32, u32) = (7680, 4320);

pub const PRESETS: [(u32, u32); 9] = [
    (800, 600),
    (1024, 768),
    (1280, 1024),
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
    (3440, 1440),
    (3840, 2160),
    (7680, 4320),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Auto,
    Keep,
    Size(u32, u32),
}

impl Resolution {
    pub fn as_arg(self) -> String {
        match self {
            Self::Auto => "auto".into(),
            Self::Keep => "keep".into(),
            Self::Size(w, h) => format!("{w}x{h}"),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Auto => "Auto (desktop)".into(),
            Self::Keep => "Keep game setting".into(),
            Self::Size(w, h) => format!("{}×{} ({})", w, h, aspect_label(w, h)),
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase();
        match s.as_str() {
            "auto" | "" => Some(Self::Auto),
            "keep" => Some(Self::Keep),
            _ => parse_size(&s).map(|(w, h)| Self::Size(w, h)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    PixelArt,
    Linear,
    Nearest,
    Integer,
}

impl std::fmt::Display for Scale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

impl Scale {
    pub const ALL: [Scale; 4] = [
        Scale::PixelArt,
        Scale::Linear,
        Scale::Nearest,
        Scale::Integer,
    ];

    pub fn as_arg(self) -> &'static str {
        match self {
            Self::PixelArt => "pixelart",
            Self::Linear => "linear",
            Self::Nearest => "nearest",
            Self::Integer => "integer",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::PixelArt => "Pixel art (sharp, smooth in between)",
            Self::Linear => "Linear (smooth)",
            Self::Nearest => "Nearest (hard pixels)",
            Self::Integer => "Integer (whole-number scales)",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "pixelart" | "sharp" | "" => Some(Self::PixelArt),
            "linear" | "smooth" => Some(Self::Linear),
            "nearest" => Some(Self::Nearest),
            "integer" => Some(Self::Integer),
            _ => None,
        }
    }
}

pub fn parse_size(s: &str) -> Option<(u32, u32)> {
    let (w, h) = s.split_once(['x', 'X'])?;
    let w: u32 = w.trim().parse().ok()?;
    let h: u32 = h.trim().parse().ok()?;
    validate_size(w, h).ok()
}

pub fn validate_size(w: u32, h: u32) -> Result<(u32, u32), String> {
    if w < MIN_SIZE.0 || h < MIN_SIZE.1 || w > MAX_SIZE.0 || h > MAX_SIZE.1 {
        Err(format!(
            "resolution {w}×{h} is outside {}×{}..{}×{}",
            MIN_SIZE.0, MIN_SIZE.1, MAX_SIZE.0, MAX_SIZE.1
        ))
    } else {
        Ok((w, h))
    }
}

pub fn aspect_label(w: u32, h: u32) -> String {
    let ratio = w as f64 / h as f64;
    let same = |target: f64| (ratio - target).abs() < 0.01;
    if same(5.0 / 4.0) {
        "5:4".into()
    } else if same(4.0 / 3.0) {
        "4:3".into()
    } else if same(16.0 / 9.0) {
        "16:9".into()
    } else if same(16.0 / 10.0) {
        "16:10".into()
    } else if (ratio - 21.0 / 9.0).abs() < 0.06 {
        "21:9 (Ultrawide)".into()
    } else if same(32.0 / 9.0) {
        "32:9 (Super Ultrawide)".into()
    } else {
        format!("Custom ({ratio:.2}:1)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_bounded_like_the_game() {
        assert_eq!(parse_size("800x600"), Some((800, 600)));
        assert_eq!(parse_size("1920X1080"), Some((1920, 1080)));
        assert_eq!(parse_size(" 3840 x 2160 "), Some((3840, 2160)));
        assert_eq!(parse_size("7680x4320"), Some((7680, 4320)));
        assert_eq!(parse_size("799x600"), None);
        assert_eq!(parse_size("800x599"), None);
        assert_eq!(parse_size("7681x2160"), None);
        assert_eq!(parse_size("3840x4321"), None);
        assert_eq!(parse_size("1920"), None);
        assert_eq!(parse_size("x1080"), None);
    }

    #[test]
    fn resolution_arguments_match_the_cli() {
        assert_eq!(Resolution::Auto.as_arg(), "auto");
        assert_eq!(Resolution::Keep.as_arg(), "keep");
        assert_eq!(Resolution::Size(3440, 1440).as_arg(), "3440x1440");
        assert_eq!(Resolution::parse("auto"), Some(Resolution::Auto));
        assert_eq!(Resolution::parse("KEEP"), Some(Resolution::Keep));
        assert_eq!(
            Resolution::parse("1920x1080"),
            Some(Resolution::Size(1920, 1080))
        );
        assert_eq!(Resolution::parse("640x480"), None);
    }

    #[test]
    fn labels_carry_the_aspect_ratio() {
        assert_eq!(Resolution::Size(1920, 1080).label(), "1920×1080 (16:9)");
        assert_eq!(Resolution::Size(1024, 768).label(), "1024×768 (4:3)");
        assert_eq!(Resolution::Auto.label(), "Auto (desktop)");
        assert_eq!(Resolution::Keep.label(), "Keep game setting");
    }

    #[test]
    fn aspect_ratios() {
        assert_eq!(aspect_label(1024, 768), "4:3");
        assert_eq!(aspect_label(1280, 1024), "5:4");
        assert_eq!(aspect_label(1920, 1080), "16:9");
        assert_eq!(aspect_label(1920, 1200), "16:10");
        assert_eq!(aspect_label(3440, 1440), "21:9 (Ultrawide)");
        assert_eq!(aspect_label(5120, 1440), "32:9 (Super Ultrawide)");
        assert_eq!(aspect_label(1000, 601), "Custom (1.66:1)");
    }

    #[test]
    fn every_preset_is_acceptable_to_the_game() {
        for (w, h) in PRESETS {
            assert_eq!(validate_size(w, h), Ok((w, h)), "{w}x{h}");
            assert!(Resolution::parse(&format!("{w}x{h}")).is_some());
            assert!(!aspect_label(w, h).is_empty());
        }
    }

    #[test]
    fn scales_match_the_cli() {
        assert_eq!(Scale::PixelArt.as_arg(), "pixelart");
        assert_eq!(Scale::Linear.as_arg(), "linear");
        assert_eq!(Scale::Nearest.as_arg(), "nearest");
        assert_eq!(Scale::Integer.as_arg(), "integer");
        assert_eq!(Scale::parse("PIXELART"), Some(Scale::PixelArt));
        assert_eq!(Scale::parse("integer"), Some(Scale::Integer));
        assert_eq!(Scale::parse("bilinear"), None);
        assert_eq!(Scale::ALL.len(), 4);
    }
}
