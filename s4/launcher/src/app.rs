use crate::theme;
use iced::widget::text;
use iced::widget::{button, checkbox, column, container, pick_list, row, scrollable, text_input};
use iced::{Alignment, Color, Element, Font, Length, Subscription, Task, Theme};
use s4_launcher::command;
use s4_launcher::config::{self, Config};
use s4_launcher::detect::{self, DetectInput};
use s4_launcher::icon;
use s4_launcher::process::{self, Event, Process};
use s4_launcher::screen::{self, Resolution, Scale};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Auto,
    Keep,
    Size(u32, u32),
    Custom,
}

const SCALES: [Scale; 4] = Scale::ALL;

impl fmt::Display for Preset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Preset::Auto => f.write_str(&Resolution::Auto.label()),
            Preset::Keep => f.write_str(&Resolution::Keep.label()),
            Preset::Size(w, h) => f.write_str(&Resolution::Size(*w, *h).label()),
            Preset::Custom => f.write_str("Custom…"),
        }
    }
}

fn preset_options() -> Vec<Preset> {
    let mut presets = vec![Preset::Auto, Preset::Keep];
    presets.extend(screen::PRESETS.iter().map(|&(w, h)| Preset::Size(w, h)));
    presets.push(Preset::Custom);
    presets
}

#[derive(Debug, Clone)]
pub enum Message {
    PathChanged(String),
    Browse,
    BrowseInstaller,
    PathPicked(Option<PathBuf>),
    Detect,
    Preset(Preset),
    Width(String),
    Height(String),
    Scale(Scale),
    Check,
    Setup,
    Force(bool),
    Launch,
    Stop,
    Tick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobKind {
    Check,
    Setup,
    Launch,
}

impl JobKind {
    fn name(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Setup => "setup",
            Self::Launch => "game",
        }
    }
}

struct Job {
    kind: JobKind,
    process: Process,
    stopping: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckState {
    Unknown,
    Running,
    Ok,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    Muted,
    Info,
    Good,
    Warn,
    Bad,
}

impl Tone {
    fn color(self) -> Color {
        match self {
            Self::Muted => theme::MUTED,
            Self::Info => theme::CREAM,
            Self::Good => theme::MOSS,
            Self::Warn => theme::AMBER,
            Self::Bad => theme::RUST,
        }
    }
}

struct Status {
    text: String,
    tone: Tone,
}

pub struct App {
    home: PathBuf,
    config_path: PathBuf,
    repo: Option<PathBuf>,
    game_path: String,
    game_valid: bool,
    s4play: Option<PathBuf>,
    presets: Vec<Preset>,
    preset: Preset,
    width: String,
    height: String,
    scale: Scale,
    force: bool,
    check: CheckState,
    job: Option<Job>,
    log: Vec<String>,
    status: Status,
}

impl App {
    pub fn new_with(detection: detect::Detection) -> Self {
        let input = DetectInput::from_process();
        let config_path = config::config_path(&input.env, &input.home);
        let config = config::load(&config_path);
        let (monitor_w, monitor_h) = monitor_size().unwrap_or((1920, 1080));
        let (preset, width, height) = preset_state(config.resolution, monitor_w, monitor_h);
        let game_path = detection
            .game
            .as_ref()
            .map(|g| g.path.display().to_string())
            .unwrap_or_default();
        let game_valid = !game_path.is_empty() && detect::is_game_dir(Path::new(&game_path));
        let mut app = Self {
            home: input.home,
            config_path,
            repo: detection.repo,
            game_path,
            game_valid,
            s4play: detection.s4play.map(|p| p.path),
            presets: preset_options(),
            preset,
            width,
            height,
            scale: config.scale,
            force: false,
            check: CheckState::Unknown,
            job: None,
            log: Vec::new(),
            status: Status {
                text: "Ready.".into(),
                tone: Tone::Muted,
            },
        };
        if app.repo.is_some() && app.game_valid {
            app.begin_check();
        }
        app
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PathChanged(path) => {
                self.game_path = path;
                self.path_changed();
                Task::none()
            }
            Message::Browse => Task::perform(
                async {
                    rfd::FileDialog::new()
                        .set_title("Select the Settlers IV folder (the one with S4.exe)")
                        .pick_folder()
                },
                Message::PathPicked,
            ),
            Message::BrowseInstaller => Task::perform(
                async {
                    rfd::FileDialog::new()
                        .set_title("Select a GOG installer")
                        .add_filter("GOG installer", &["exe"])
                        .pick_file()
                },
                Message::PathPicked,
            ),
            Message::PathPicked(path) => {
                if let Some(path) = path {
                    self.game_path = path.display().to_string();
                    self.path_changed();
                    if self.game_valid && self.repo.is_some() && self.job.is_none() {
                        self.begin_check();
                    }
                }
                Task::none()
            }
            Message::Detect => {
                self.detect_again();
                Task::none()
            }
            Message::Preset(preset) => {
                self.preset = preset;
                if let Preset::Size(w, h) = preset {
                    self.width = w.to_string();
                    self.height = h.to_string();
                }
                self.persist();
                Task::none()
            }
            Message::Width(width) => {
                self.width = width;
                self.preset = Preset::Custom;
                self.persist();
                Task::none()
            }
            Message::Height(height) => {
                self.height = height;
                self.preset = Preset::Custom;
                self.persist();
                Task::none()
            }
            Message::Scale(scale) => {
                self.scale = scale;
                self.persist();
                Task::none()
            }
            Message::Check => {
                self.begin_check();
                Task::none()
            }
            Message::Setup => {
                self.begin_setup();
                Task::none()
            }
            Message::Force(force) => {
                self.force = force;
                Task::none()
            }
            Message::Launch => {
                self.begin_launch();
                Task::none()
            }
            Message::Stop => {
                self.stop();
                Task::none()
            }
            Message::Tick => {
                self.tick();
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let game = column![
            text("Game").size(18),
            row![
                text_input("Game folder or GOG installer", &self.game_path)
                    .on_input(Message::PathChanged)
                    .padding(8)
                    .width(Length::Fill),
                action("Browse…", Some(Message::Browse)),
                action("Installer…", Some(Message::BrowseInstaller)),
                action("Detect", Some(Message::Detect)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![self.check_badge(), self.folder_badge()].spacing(16),
            row![
                action(
                    "Check installation",
                    (self.repo.is_some() && self.game_valid && self.job.is_none())
                        .then_some(Message::Check)
                ),
                text(self.setup_hint()).style(tint(Tone::Muted)),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(6);

        let mut picture = column![
            text("Picture").size(18),
            row![
                text("Resolution"),
                pick_list(&self.presets[..], Some(self.preset), Message::Preset)
                    .padding(6)
                    .width(Length::Fill),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(6);
        if self.preset == Preset::Custom {
            picture = picture.push(
                row![
                    text("Width"),
                    text_input("1920", &self.width)
                        .on_input(Message::Width)
                        .padding(8)
                        .width(Length::Fixed(110.0)),
                    text("Height"),
                    text_input("1080", &self.height)
                        .on_input(Message::Height)
                        .padding(8)
                        .width(Length::Fixed(110.0)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }
        picture = picture.push(
            row![
                text("Scaling"),
                pick_list(&SCALES[..], Some(self.scale), Message::Scale)
                    .padding(6)
                    .width(Length::Fill),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
        let (size_text, size_tone) = self.size_text();
        picture = picture.push(text(size_text).style(tint(size_tone)));

        let setup = column![
            text("Setup").size(18),
            text(self.setup_status()).style(tint(self.setup_tone())),
            checkbox(self.force)
                .label("Force an unsupported game version")
                .on_toggle(Message::Force),
            row![
                action(
                    "Set up / rebuild",
                    (self.repo.is_some() && self.input_exists() && self.job.is_none())
                        .then_some(Message::Setup)
                ),
                action("Stop", self.job.is_some().then_some(Message::Stop)),
            ]
            .spacing(8),
        ]
        .spacing(6);

        let play = column![
            text("Play").size(18),
            row![
                action(
                    "Launch the game",
                    self.can_launch().then_some(Message::Launch)
                ),
                text(self.play_hint()).style(tint(Tone::Muted)),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(6);

        let log = if self.log.is_empty() {
            column![text("No output yet.").style(tint(Tone::Muted))]
                .spacing(2)
                .width(Length::Fill)
        } else {
            let mut lines = column![].spacing(2).width(Length::Fill);
            for line in &self.log {
                lines = lines.push(
                    text(line)
                        .font(Font::MONOSPACE)
                        .size(12)
                        .width(Length::Fill)
                        .wrapping(text::Wrapping::Word),
                );
            }
            lines
        };
        let log = container(
            scrollable(log)
                .height(Length::Fixed(170.0))
                .width(Length::Fill),
        )
        .padding(8)
        .style(theme::log_panel);

        let content = column![
            game,
            picture,
            setup,
            play,
            text("Log").size(18),
            log,
            text(&self.status.text).style(tint(self.status.tone)),
        ]
        .spacing(10);

        container(content)
            .padding(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::panel)
            .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick)
    }

    fn path_changed(&mut self) {
        self.game_valid = detect::is_game_dir(&self.expanded_path());
        self.check = CheckState::Unknown;
        self.status = Status {
            text: if self.game_valid {
                "Game folder updated.".into()
            } else {
                "Path does not look like a Settlers IV folder.".into()
            },
            tone: if self.game_valid {
                Tone::Info
            } else {
                Tone::Muted
            },
        };
    }

    fn detect_again(&mut self) {
        let detection = detect::detect(&DetectInput::from_process());
        self.repo = detection.repo;
        self.s4play = detection.s4play.map(|p| p.path);
        match detection.game {
            Some(found) => {
                self.game_path = found.path.display().to_string();
                self.game_valid = true;
                self.check = CheckState::Unknown;
                self.status = Status {
                    text: "Game detected.".into(),
                    tone: Tone::Good,
                };
                if self.repo.is_some() && self.job.is_none() {
                    self.begin_check();
                }
            }
            None => {
                self.game_valid = detect::is_game_dir(&self.expanded_path());
                self.status = Status {
                    text: if self.game_valid {
                        "No automatic detection; keeping the path you selected.".into()
                    } else {
                        "No Settlers IV folder found automatically. Use Browse… or type the path."
                            .into()
                    },
                    tone: if self.game_valid {
                        Tone::Info
                    } else {
                        Tone::Warn
                    },
                };
            }
        }
    }

    fn begin_check(&mut self) {
        if self.job.is_some() {
            return;
        }
        let Some(repo) = self.repo.clone() else {
            self.status = Status {
                text: "Repository not found: cannot run the setup check.".into(),
                tone: Tone::Warn,
            };
            return;
        };
        if !self.game_valid {
            self.status = Status {
                text: "Choose a valid game folder before checking.".into(),
                tone: Tone::Warn,
            };
            return;
        }
        let input = self.expanded_path();
        self.log.push(format!("== check {}", input.display()));
        let command = command::check_command(&repo.join("tools/setup.sh"), &input);
        self.start(JobKind::Check, command);
    }

    fn begin_setup(&mut self) {
        if self.job.is_some() {
            return;
        }
        if process::game_running() {
            self.status = Status {
                text: "The game is running: quit it before setup.".into(),
                tone: Tone::Bad,
            };
            return;
        }
        let Some(repo) = self.repo.clone() else {
            self.status = Status {
                text: "Repository not found: setup is unavailable.".into(),
                tone: Tone::Warn,
            };
            return;
        };
        let input = self.expanded_path();
        if !input.exists() {
            self.status = Status {
                text: format!("{} does not exist.", input.display()),
                tone: Tone::Bad,
            };
            return;
        }
        self.log.push(format!(
            "== setup {}{}",
            input.display(),
            if self.force { " --force" } else { "" }
        ));
        let command = command::setup_command(&repo.join("tools/setup.sh"), &input, self.force);
        self.start(JobKind::Setup, command);
    }

    fn begin_launch(&mut self) {
        if self.job.is_some() {
            return;
        }
        if process::game_running() {
            self.status = Status {
                text: "The game is already running.".into(),
                tone: Tone::Warn,
            };
            return;
        }
        let Some(s4play) = self.s4play.clone() else {
            self.status = Status {
                text: "No built s4play found. Run setup first.".into(),
                tone: Tone::Warn,
            };
            return;
        };
        if !self.game_valid {
            self.status = Status {
                text: "Choose a valid game folder first.".into(),
                tone: Tone::Bad,
            };
            return;
        }
        let Some(resolution) = self.resolution() else {
            self.status = Status {
                text: "The custom resolution is invalid.".into(),
                tone: Tone::Bad,
            };
            return;
        };
        let game = self.expanded_path();
        self.log.push(format!(
            "== launch {} {} --resolution {} --scale {}",
            s4play.display(),
            game.display(),
            resolution.as_arg(),
            self.scale.as_arg()
        ));
        let command = command::launch_command(&s4play, &game, resolution, self.scale);
        self.start(JobKind::Launch, command);
    }

    fn start(&mut self, kind: JobKind, command: std::process::Command) {
        match Process::spawn(command) {
            Ok(process) => {
                if kind == JobKind::Check {
                    self.check = CheckState::Running;
                }
                self.job = Some(Job {
                    kind,
                    process,
                    stopping: None,
                });
                self.status = Status {
                    text: format!("{} running…", kind.name()),
                    tone: Tone::Info,
                };
            }
            Err(error) => {
                if kind == JobKind::Check {
                    self.check = CheckState::Unknown;
                }
                self.status = Status {
                    text: format!("cannot start {}: {error}", kind.name()),
                    tone: Tone::Bad,
                };
            }
        }
    }

    fn stop(&mut self) {
        if let Some(job) = &mut self.job {
            job.process.terminate();
            job.stopping = Some(Instant::now());
            self.status = Status {
                text: "Stopping…".into(),
                tone: Tone::Warn,
            };
        }
    }

    fn tick(&mut self) {
        if let Some(job) = &self.job
            && job
                .stopping
                .is_some_and(|at| at.elapsed() > Duration::from_secs(3))
        {
            job.process.kill();
        }
        let mut lines = Vec::new();
        let mut exit = None;
        if let Some(job) = &self.job {
            loop {
                match job.process.try_recv() {
                    Some(Event::Line(line)) => lines.push(line),
                    Some(Event::Exited(code)) => {
                        exit = Some(code);
                        break;
                    }
                    None => break,
                }
            }
        }
        for line in lines {
            self.push_log(line);
        }
        if let Some(code) = exit {
            let job = self.job.take().expect("job exists");
            self.finished(job, code);
        }
    }

    fn finished(&mut self, job: Job, code: Option<i32>) {
        let stopped = job.stopping.is_some();
        let ok = code == Some(0);
        match job.kind {
            JobKind::Check => {
                if stopped {
                    self.check = CheckState::Unknown;
                    self.status = Status {
                        text: "Check stopped.".into(),
                        tone: Tone::Warn,
                    };
                } else if ok {
                    self.check = CheckState::Ok;
                    self.status = Status {
                        text: "Check passed.".into(),
                        tone: Tone::Good,
                    };
                } else {
                    self.check = CheckState::Failed;
                    self.status = Status {
                        text: format!("Check failed ({}); see the log.", exit_text(code)),
                        tone: Tone::Bad,
                    };
                }
            }
            JobKind::Setup => {
                if ok {
                    self.refresh_after_setup();
                    self.check = if self.force {
                        CheckState::Unknown
                    } else {
                        CheckState::Ok
                    };
                    self.status = Status {
                        text: "Setup finished: s4play is ready.".into(),
                        tone: Tone::Good,
                    };
                } else if stopped {
                    self.status = Status {
                        text: "Setup stopped; it can be run again.".into(),
                        tone: Tone::Warn,
                    };
                } else {
                    self.status = Status {
                        text: format!("Setup failed ({}); see the log.", exit_text(code)),
                        tone: Tone::Bad,
                    };
                }
            }
            JobKind::Launch => {
                if stopped {
                    self.status = Status {
                        text: "Game stopped.".into(),
                        tone: Tone::Warn,
                    };
                } else {
                    self.status = Status {
                        text: format!("Game exited ({}).", exit_text(code)),
                        tone: if ok { Tone::Good } else { Tone::Warn },
                    };
                }
            }
        }
    }

    fn refresh_after_setup(&mut self) {
        let detection = detect::detect(&DetectInput::from_process());
        self.repo = detection.repo;
        self.s4play = detection.s4play.map(|p| p.path);
        if let Some(game) = detection.game {
            self.game_path = game.path.display().to_string();
            self.game_valid = true;
        }
    }

    fn push_log(&mut self, line: String) {
        self.log.push(line);
        if self.log.len() > 2000 {
            self.log.drain(..self.log.len() - 2000);
        }
    }

    fn persist(&self) {
        if let Some(resolution) = self.resolution() {
            let _ = config::save(
                &self.config_path,
                &Config {
                    resolution,
                    scale: self.scale,
                },
            );
        }
    }

    fn resolution(&self) -> Option<Resolution> {
        match self.preset {
            Preset::Auto => Some(Resolution::Auto),
            Preset::Keep => Some(Resolution::Keep),
            Preset::Size(w, h) => Some(Resolution::Size(w, h)),
            Preset::Custom => {
                let text = format!("{}x{}", self.width.trim(), self.height.trim());
                screen::parse_size(&text).map(|(w, h)| Resolution::Size(w, h))
            }
        }
    }

    fn expanded_path(&self) -> PathBuf {
        let raw = self.game_path.trim();
        if raw == "~" {
            return self.home.clone();
        }
        if let Some(rest) = raw.strip_prefix("~/") {
            return self.home.join(rest);
        }
        PathBuf::from(raw)
    }

    fn input_exists(&self) -> bool {
        let path = self.expanded_path();
        path.is_dir() || path.is_file()
    }

    fn can_launch(&self) -> bool {
        self.game_valid
            && self.s4play.is_some()
            && self.resolution().is_some()
            && self.job.is_none()
    }

    fn check_badge(&self) -> Element<'_, Message> {
        let (label, tone) = match self.check {
            CheckState::Unknown => ("Not checked", Tone::Muted),
            CheckState::Running => ("Checking…", Tone::Warn),
            CheckState::Ok => ("Supported GOG 2.50.1516", Tone::Good),
            CheckState::Failed => ("Version check failed — see log", Tone::Bad),
        };
        text(label).style(tint(tone)).into()
    }

    fn folder_badge(&self) -> Element<'_, Message> {
        let (label, tone) = if self.game_path.trim().is_empty() {
            ("No game selected", Tone::Muted)
        } else if self.game_valid {
            ("Game folder found", Tone::Good)
        } else if self.input_exists() {
            ("Installer / incomplete folder", Tone::Warn)
        } else {
            ("Path not found", Tone::Bad)
        };
        text(label).style(tint(tone)).into()
    }

    fn setup_hint(&self) -> String {
        if self.repo.is_some() {
            "Setup runs tools/setup.sh and streams its output here.".into()
        } else {
            "Repository not found: setup unavailable; an installed s4play can still be launched."
                .into()
        }
    }

    fn setup_status(&self) -> String {
        if self.job.as_ref().is_some_and(|j| j.kind == JobKind::Setup) {
            "Setup is running.".into()
        } else if self.repo.is_none() {
            "Setup unavailable (no repository found).".into()
        } else {
            "Setup checks the version, lifts the game and builds s4play.".into()
        }
    }

    fn setup_tone(&self) -> Tone {
        if self.job.as_ref().is_some_and(|j| j.kind == JobKind::Setup) {
            Tone::Info
        } else if self.repo.is_none() {
            Tone::Warn
        } else {
            Tone::Muted
        }
    }

    fn play_hint(&self) -> String {
        if self.job.is_some() {
            "Busy with another operation.".into()
        } else if self.s4play.is_none() {
            "s4play is not built yet.".into()
        } else if !self.game_valid {
            "Choose a valid game folder.".into()
        } else {
            "Starts s4play with the chosen picture settings.".into()
        }
    }

    fn size_text(&self) -> (String, Tone) {
        match self.resolution() {
            Some(Resolution::Auto) => (
                "The game picks the largest standard size that fits the desktop.".into(),
                Tone::Muted,
            ),
            Some(Resolution::Keep) => (
                "The game keeps the size stored in its own settings.".into(),
                Tone::Muted,
            ),
            Some(Resolution::Size(w, h)) => (
                format!("Aspect ratio: {}.", screen::aspect_label(w, h)),
                Tone::Info,
            ),
            None => (
                format!(
                    "Enter a size from {}×{} to {}×{}.",
                    screen::MIN_SIZE.0,
                    screen::MIN_SIZE.1,
                    screen::MAX_SIZE.0,
                    screen::MAX_SIZE.1
                ),
                Tone::Bad,
            ),
        }
    }
}

fn tint(tone: Tone) -> impl Fn(&Theme) -> text::Style {
    move |_| text::Style {
        color: Some(tone.color()),
    }
}

fn action<'a>(label: &'a str, message: Option<Message>) -> button::Button<'a, Message> {
    let button = button(text(label)).padding(8).style(theme::gold_button);
    match message {
        Some(message) => button.on_press(message),
        None => button,
    }
}

fn preset_state(
    resolution: Resolution,
    monitor_w: u32,
    monitor_h: u32,
) -> (Preset, String, String) {
    let monitor = (monitor_w.to_string(), monitor_h.to_string());
    match resolution {
        Resolution::Auto => (Preset::Auto, monitor.0, monitor.1),
        Resolution::Keep => (Preset::Keep, monitor.0, monitor.1),
        Resolution::Size(w, h) => {
            let preset = if screen::PRESETS.contains(&(w, h)) {
                Preset::Size(w, h)
            } else {
                Preset::Custom
            };
            (preset, w.to_string(), h.to_string())
        }
    }
}

fn monitor_size() -> Option<(u32, u32)> {
    let displays = display_info::DisplayInfo::all().ok()?;
    displays
        .iter()
        .find(|d| d.is_primary)
        .or_else(|| displays.first())
        .map(|d| (d.width, d.height))
}

fn exit_text(code: Option<i32>) -> String {
    match code {
        Some(code) => format!("exit {code}"),
        None => "terminated by a signal".into(),
    }
}

pub fn window_icon(detection: &detect::Detection) -> Option<iced::window::Icon> {
    let image = detection
        .game
        .as_ref()
        .and_then(|game| icon::find_game_icon(&game.path))
        .and_then(|path| icon::load(&path).ok())
        .map(icon::with_badge)
        .or_else(|| icon::fallback().ok())?;
    iced::window::icon::from_rgba(image.rgba, image.width, image.height).ok()
}
