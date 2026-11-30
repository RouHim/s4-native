//! Static iced launcher: detect the game, run setup, launch `s4play`.

mod app;
mod theme;

use iced::window;
use s4_launcher::detect::{self, DetectInput};

fn main() -> iced::Result {
    let detection = detect::detect(&DetectInput::from_process());
    let settings = window::Settings {
        size: [860.0, 860.0].into(),
        min_size: Some([720.0, 620.0].into()),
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
    .theme(|_: &app::App| theme::settlers())
    .window(settings)
    .subscription(|state: &app::App| state.subscription())
    .run()
}
