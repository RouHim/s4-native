//! An original stone-and-gold palette for the launcher (no game or third-party art).

use iced::theme::Palette;
use iced::widget::{button, container};
use iced::{Background, Color, Shadow, Theme, Vector, border};

pub const STONE: Color = Color::from_rgb(0.155, 0.145, 0.105);
pub const STONE_LIGHT: Color = Color::from_rgb(0.215, 0.200, 0.145);
pub const GOLD: Color = Color::from_rgb(0.780, 0.627, 0.290);
pub const GOLD_DARK: Color = Color::from_rgb(0.420, 0.310, 0.110);
pub const CREAM: Color = Color::from_rgb(0.950, 0.910, 0.780);
pub const MOSS: Color = Color::from_rgb(0.470, 0.590, 0.290);
pub const AMBER: Color = Color::from_rgb(0.850, 0.620, 0.250);
pub const RUST: Color = Color::from_rgb(0.760, 0.330, 0.240);
pub const MUTED: Color = Color::from_rgba(0.950, 0.910, 0.780, 0.62);

pub fn settlers() -> Theme {
    Theme::custom(
        "Settlers stone and gold".to_string(),
        Palette {
            background: STONE,
            text: CREAM,
            primary: GOLD,
            success: MOSS,
            danger: RUST,
            warning: AMBER,
        },
    )
}

pub fn panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(CREAM),
        background: Some(Background::Color(STONE_LIGHT)),
        border: border::rounded(10).width(2.0).color(GOLD_DARK),
        shadow: Shadow {
            color: Color {
                a: 0.45,
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 3.0),
            blur_radius: 6.0,
        },
        snap: false,
    }
}

pub fn log_panel(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.25))),
        border: border::rounded(6).width(1.0).color(GOLD_DARK),
        ..container::Style::default()
    }
}

pub fn gold_button(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();
    let base = button::Style {
        background: Some(Background::Color(GOLD)),
        text_color: STONE,
        border: border::rounded(6).width(1.5).color(GOLD_DARK),
        shadow: Shadow {
            color: Color {
                a: 0.35,
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 2.0),
            blur_radius: 4.0,
        },
        snap: false,
    };
    match status {
        button::Status::Active => base,
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(palette.primary.strong.color)),
            ..base
        },
        button::Status::Pressed => button::Style {
            shadow: Shadow::default(),
            ..base
        },
        button::Status::Disabled => button::Style {
            background: base.background.map(|bg| match bg {
                Background::Color(color) => Background::Color(Color {
                    a: color.a * 0.45,
                    ..color
                }),
                other => other,
            }),
            text_color: Color {
                a: 0.45,
                ..base.text_color
            },
            shadow: Shadow::default(),
            ..base
        },
    }
}
