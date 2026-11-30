//! Settlers IV launcher theme: original stone, iron, parchment and old-gold work.

use iced::border::{self, Border};
use iced::gradient::Linear;
use iced::widget::{button, checkbox, container, pick_list, scrollable, text_input};
use iced::{Background, Color, Font, Gradient, Shadow, Theme};

pub const BASALT: Color = Color::from_rgb(0.075, 0.086, 0.055);
pub const STONE: Color = Color::from_rgb(0.145, 0.165, 0.105);
pub const STONE_RAISED: Color = Color::from_rgb(0.190, 0.210, 0.135);
pub const IRON: Color = Color::from_rgb(0.060, 0.070, 0.045);
pub const CREAM: Color = Color::from_rgb(0.937, 0.894, 0.765);
pub const MUTED: Color = Color::from_rgb(0.627, 0.596, 0.471);
pub const GOLD: Color = Color::from_rgb(0.784, 0.643, 0.302);
pub const GOLD_LIGHT: Color = Color::from_rgb(0.902, 0.792, 0.494);
pub const GOLD_DARK: Color = Color::from_rgb(0.396, 0.302, 0.125);
pub const SAPPHIRE: Color = Color::from_rgb(0.250, 0.450, 0.650);
pub const MOSS: Color = Color::from_rgb(0.514, 0.635, 0.320);
pub const AMBER: Color = Color::from_rgb(0.851, 0.639, 0.259);
pub const RUST: Color = Color::from_rgb(0.851, 0.443, 0.320);

pub fn display() -> Font {
    Font::with_name("Cinzel")
}

pub fn ui() -> Font {
    Font::with_name("Alegreya Sans")
}

pub fn settlers() -> Theme {
    Theme::custom(
        "Settlers IV — stone and gold".to_string(),
        iced::theme::Palette {
            background: BASALT,
            text: CREAM,
            primary: GOLD,
            success: MOSS,
            danger: RUST,
            warning: AMBER,
        },
    )
}

pub fn backdrop(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BASALT)),
        ..container::Style::default()
    }
}

pub fn app_shell(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Gradient(Gradient::Linear(
            Linear::new(std::f32::consts::FRAC_PI_2)
                .add_stop(0.0, Color::from_rgb(0.110, 0.129, 0.075))
                .add_stop(1.0, Color::from_rgb(0.043, 0.055, 0.031)),
        ))),
        border: Border {
            color: GOLD_DARK,
            width: 1.0,
            radius: border::Radius::from(0.0),
        },
        ..container::Style::default()
    }
}

pub fn tablet(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(CREAM),
        background: Some(Background::Gradient(Gradient::Linear(
            Linear::new(std::f32::consts::FRAC_PI_2)
                .add_stop(0.0, STONE_RAISED)
                .add_stop(1.0, STONE),
        ))),
        border: Border {
            color: GOLD_DARK,
            width: 2.0,
            radius: border::Radius::from(14.0),
        },
        ..container::Style::default()
    }
}

pub fn iron_panel(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(CREAM),
        background: Some(Background::Color(IRON)),
        border: Border {
            color: GOLD_DARK,
            width: 2.0,
            radius: border::Radius::from(12.0),
        },
        ..container::Style::default()
    }
}

pub fn rule(_theme: &Theme) -> iced::widget::rule::Style {
    iced::widget::rule::Style {
        color: Color {
            a: 0.35,
            ..GOLD_DARK
        },
        radius: border::Radius::from(0.0),
        fill_mode: iced::widget::rule::FillMode::Full,
        snap: false,
    }
}

pub fn chip(tone: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        text_color: Some(tone),
        background: Some(Background::Color(Color { a: 0.14, ..tone })),
        border: Border {
            color: Color { a: 0.55, ..tone },
            width: 1.0,
            radius: border::Radius::from(4.0),
        },
        ..container::Style::default()
    }
}

pub fn seal_hit(_theme: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: None,
        text_color: BASALT,
        border: Border {
            radius: border::Radius::from(98.0),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        shadow: Shadow::default(),
        snap: false,
    };
    match status {
        button::Status::Active => base,
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(Color {
                a: 0.10,
                ..Color::BLACK
            })),
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(Background::Color(Color {
                a: 0.18,
                ..Color::BLACK
            })),
            ..base
        },
        button::Status::Disabled => button::Style {
            text_color: MUTED,
            ..base
        },
    }
}

pub fn secondary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: Some(Background::Color(IRON)),
        text_color: CREAM,
        border: Border {
            color: GOLD_DARK,
            width: 1.0,
            radius: border::Radius::from(6.0),
        },
        shadow: Shadow::default(),
        snap: false,
    };
    match status {
        button::Status::Active => base,
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(STONE_RAISED)),
            border: Border {
                color: GOLD,
                width: 1.0,
                radius: border::Radius::from(6.0),
            },
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(Background::Color(STONE)),
            border: Border {
                color: GOLD_DARK,
                width: 1.0,
                radius: border::Radius::from(6.0),
            },
            ..base
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(Color { a: 0.55, ..IRON })),
            text_color: MUTED,
            border: Border {
                color: Color {
                    a: 0.5,
                    ..GOLD_DARK
                },
                width: 1.0,
                radius: border::Radius::from(6.0),
            },
            ..base
        },
    }
}

pub fn text_input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(IRON),
        border: Border {
            color: if focused { GOLD } else { GOLD_DARK },
            width: 1.0,
            radius: border::Radius::from(6.0),
        },
        icon: GOLD,
        placeholder: MUTED,
        value: CREAM,
        selection: Color {
            a: 0.38,
            ..SAPPHIRE
        },
    }
}

pub fn pick_list_style(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let open = matches!(status, pick_list::Status::Opened { .. });
    let hovered = matches!(status, pick_list::Status::Hovered);
    pick_list::Style {
        text_color: CREAM,
        placeholder_color: MUTED,
        handle_color: GOLD,
        background: Background::Color(IRON),
        border: Border {
            color: if open || hovered { GOLD } else { GOLD_DARK },
            width: 1.0,
            radius: border::Radius::from(6.0),
        },
    }
}

pub fn checkbox_style(_theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let hovered = matches!(status, checkbox::Status::Hovered { .. });
    checkbox::Style {
        background: Background::Color(IRON),
        icon_color: MOSS,
        border: Border {
            color: if hovered { GOLD } else { GOLD_DARK },
            width: 1.0,
            radius: border::Radius::from(4.0),
        },
        text_color: Some(CREAM),
    }
}

pub fn scrollable_style(_theme: &Theme, _status: scrollable::Status) -> scrollable::Style {
    let rail = scrollable::Rail {
        background: Some(Background::Color(Color { a: 0.55, ..IRON })),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: border::Radius::from(4.0),
        },
        scroller: scrollable::Scroller {
            background: Background::Color(GOLD_DARK),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: border::Radius::from(4.0),
            },
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(STONE),
            border: Border {
                color: GOLD_DARK,
                width: 1.0,
                radius: border::Radius::from(4.0),
            },
            shadow: Shadow::default(),
            icon: GOLD,
        },
    }
}
