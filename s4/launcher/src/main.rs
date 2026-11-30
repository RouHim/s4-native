//! Settlers IV launcher: detect the game, run setup, launch `s4play`.

mod app;
mod seal;
mod theme;

use iced::Font;
use iced::window;
use s4_launcher::detect::{self, DetectInput};

const CINZEL: &[u8] = include_bytes!("../assets/fonts/Cinzel.ttf");
const ALEGREYA_SANS: &[u8] = include_bytes!("../assets/fonts/AlegreyaSans-Regular.ttf");
const ALEGREYA_SANS_MEDIUM: &[u8] = include_bytes!("../assets/fonts/AlegreyaSans-Medium.ttf");
const ALEGREYA_SANS_BOLD: &[u8] = include_bytes!("../assets/fonts/AlegreyaSans-Bold.ttf");

fn main() -> iced::Result {
    let detection = detect::detect(&DetectInput::from_process());
    let settings = window::Settings {
        size: [1000.0, 720.0].into(),
        min_size: Some([820.0, 640.0].into()),
        icon: app::window_icon(&detection),
        ..window::Settings::default()
    };
    let boot = detection.clone();
    iced::application(
        move || app::App::new_with(boot.clone()),
        app::App::update,
        app::App::view,
    )
    .title("Settlers IV Launcher")
    .font(CINZEL)
    .font(ALEGREYA_SANS)
    .font(ALEGREYA_SANS_MEDIUM)
    .font(ALEGREYA_SANS_BOLD)
    .default_font(Font::with_name("Alegreya Sans"))
    .theme(|_: &app::App| theme::settlers())
    .window(settings)
    .subscription(|state: &app::App| state.subscription())
    .run()
}
