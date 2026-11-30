use crate::seal;
use crate::theme;
use iced::widget::text;
use iced::widget::{
    button, checkbox, column, container, pick_list, row, rule, scrollable, space, stack, text_input,
};
use iced::{Alignment, Color, Element, Font, Length, Padding, Subscription, Task, Theme};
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
    Activate,
    Noop,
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
            Message::Activate => {
                let message = self.gate().message();
                self.update(message)
            }
            Message::Noop => Task::none(),
            Message::Tick => {
                self.tick();
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let header = row![
            column![
                engraved("SETTLERS IV", 26.0),
                text("Native launcher · GOG 2.50.1516")
                    .font(theme::ui())
                    .size(12)
                    .style(ink(theme::MUTED)),
            ]
            .spacing(0),
            space::horizontal(),
            self.status_pill(),
        ]
        .align_y(Alignment::Center);

        let step_game = step(
            "I",
            "Game folder",
            self.game_state(),
            column![
                row![
                    text_input("Game folder or GOG installer", &self.game_path)
                        .on_input(Message::PathChanged)
                        .on_submit(Message::Noop)
                        .padding(8)
                        .style(theme::text_input_style)
                        .width(Length::Fill),
                    secondary("Browse", Some(Message::Browse)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                row![
                    secondary("Installer", Some(Message::BrowseInstaller)),
                    secondary("Detect", Some(Message::Detect)),
                    text(self.input_hint())
                        .font(theme::ui())
                        .size(11)
                        .style(ink(theme::MUTED)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .spacing(6)
            .into(),
        );

        let step_version = step(
            "II",
            "Version and requirements",
            self.version_state(),
            column![
                row![
                    secondary(
                        "Check installation",
                        (self.repo.is_some() && self.game_valid && self.job.is_none())
                            .then_some(Message::Check),
                    ),
                    text(self.version_hint())
                        .font(theme::ui())
                        .size(11)
                        .style(ink(theme::MUTED)),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
            ]
            .spacing(4)
            .into(),
        );

        let mut build = column![
            row![
                secondary(
                    "Set up / rebuild",
                    (self.repo.is_some() && self.input_exists() && self.job.is_none())
                        .then_some(Message::Setup),
                ),
                checkbox(self.force)
                    .label("Force unsupported version")
                    .on_toggle(Message::Force)
                    .style(theme::checkbox_style),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            text(self.build_hint())
                .font(theme::ui())
                .size(11)
                .style(ink(theme::MUTED)),
        ]
        .spacing(4);
        if let Some(path) = &self.s4play {
            build = build.push(
                text(path.display().to_string())
                    .font(theme::ui())
                    .size(11)
                    .style(ink(theme::MUTED)),
            );
        }
        let step_build = step("III", "Build", self.build_state(), build.into());

        let tablet = container(
            column![
                engraved("READINESS", 12.0),
                step_game,
                space::vertical(),
                rule::horizontal(2).style(theme::rule),
                step_version,
                space::vertical(),
                rule::horizontal(2).style(theme::rule),
                step_build,
            ]
            .spacing(8)
            .height(Length::Fill),
        )
        .padding(14)
        .height(Length::Fill)
        .style(theme::tablet);

        let left = column![tablet, self.picture_panel()]
            .spacing(10)
            .height(Length::Fill)
            .width(Length::Fill);

        let right = column![self.chronicle(), self.seal()]
            .spacing(10)
            .height(Length::Fill)
            .width(Length::Fixed(330.0));

        let body = row![left, right]
            .spacing(12)
            .height(Length::Fill)
            .width(Length::Fill);

        let footer = row![
            text(&self.status.text)
                .font(theme::ui())
                .size(13)
                .style(tint(self.status.tone)),
            space::horizontal(),
            text(self.next_hint())
                .font(theme::ui())
                .size(11)
                .style(ink(theme::MUTED)),
        ]
        .spacing(16)
        .align_y(Alignment::Center);

        let board = container(
            column![
                header,
                rule::horizontal(2).style(theme::rule),
                body,
                rule::horizontal(2).style(theme::rule),
                footer
            ]
            .spacing(10),
        )
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .max_width(1000.0)
        .max_height(720.0)
        .style(theme::app_shell);

        container(board)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(theme::backdrop)
            .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick),
            iced::event::listen_with(|event, status, _| {
                if status != iced::event::Status::Ignored {
                    return None;
                }
                match event {
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                        key,
                        repeat,
                        ..
                    }) if is_activation(&key, repeat) => Some(Message::Activate),
                    _ => None,
                }
            }),
        ])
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

    fn input_is_file(&self) -> bool {
        self.expanded_path().is_file()
    }

    fn gate(&self) -> Gate {
        if self.job.is_some() {
            Gate::Stop
        } else if !self.input_exists() {
            Gate::Browse
        } else if self.game_valid && self.s4play.is_some() {
            // A built game is launchable even when the version check needs attention.
            Gate::Launch
        } else if self.repo.is_none() {
            Gate::Browse
        } else if !self.game_valid {
            if self.input_is_file() {
                Gate::Setup
            } else {
                Gate::Browse
            }
        } else if self.check == CheckState::Failed && self.force {
            Gate::Setup
        } else if self.check != CheckState::Ok {
            Gate::Check
        } else if self.s4play.is_none() {
            Gate::Setup
        } else {
            Gate::Launch
        }
    }

    fn status_pill(&self) -> Element<'_, Message> {
        let (label, tone) = self.overall();
        container(
            text(label)
                .font(theme::ui())
                .size(11)
                .style(ink(theme::CREAM)),
        )
        .padding([3, 9])
        .style(theme::chip(tone.color()))
        .into()
    }

    fn overall(&self) -> (String, Tone) {
        if self.job.is_some() {
            ("WORKING".into(), Tone::Warn)
        } else if self.game_valid
            && self.s4play.is_some()
            && (self.check == CheckState::Ok || self.repo.is_none())
        {
            ("READY".into(), Tone::Good)
        } else if self.check == CheckState::Failed {
            ("ATTENTION".into(), Tone::Bad)
        } else if !self.game_valid {
            ("GAME NEEDED".into(), Tone::Warn)
        } else {
            ("SETUP NEEDED".into(), Tone::Warn)
        }
    }

    fn game_state(&self) -> (String, Tone) {
        if self.game_path.trim().is_empty() {
            ("NO FOLDER".into(), Tone::Muted)
        } else if self.game_valid {
            ("READY".into(), Tone::Good)
        } else if self.input_exists() {
            ("INSTALLER".into(), Tone::Info)
        } else {
            ("NOT FOUND".into(), Tone::Bad)
        }
    }

    fn version_state(&self) -> (String, Tone) {
        if self.repo.is_none() {
            return ("SETUP UNAVAILABLE".into(), Tone::Muted);
        }
        if !self.game_valid {
            return if self.input_exists() {
                ("SELECT FOLDER".into(), Tone::Muted)
            } else {
                ("WAITING".into(), Tone::Muted)
            };
        }
        match self.check {
            CheckState::Unknown => ("NOT CHECKED".into(), Tone::Muted),
            CheckState::Running => ("CHECKING".into(), Tone::Warn),
            CheckState::Ok => ("SUPPORTED".into(), Tone::Good),
            CheckState::Failed => ("MISMATCH".into(), Tone::Bad),
        }
    }

    fn build_state(&self) -> (String, Tone) {
        if self.s4play.is_some() {
            ("READY".into(), Tone::Good)
        } else if self.repo.is_some() {
            ("NOT BUILT".into(), Tone::Warn)
        } else {
            ("UNAVAILABLE".into(), Tone::Muted)
        }
    }

    fn input_hint(&self) -> String {
        if self.game_path.trim().is_empty() {
            "No folder selected.".into()
        } else if self.game_valid {
            "Folder recognised.".into()
        } else if self.input_exists() {
            "Installer selected; setup can unpack it.".into()
        } else {
            "Path not found.".into()
        }
    }

    fn version_hint(&self) -> String {
        if self.repo.is_none() {
            return "Repository not found; an installed s4play can still be launched.".into();
        }
        if !self.game_valid {
            return "Choose a game folder first.".into();
        }
        match self.check {
            CheckState::Unknown => "Not checked yet.".into(),
            CheckState::Running => "Hashing the game files…".into(),
            CheckState::Ok => "Executables match GOG 2.50.1516.".into(),
            CheckState::Failed => "The hashes differ; tick Force below to build anyway.".into(),
        }
    }

    fn build_hint(&self) -> String {
        if self.s4play.is_some() {
            "s4play is built.".into()
        } else if self.repo.is_none() {
            "No repository: setup is unavailable.".into()
        } else {
            "Setup checks, lifts and builds; the chronicle shows the work.".into()
        }
    }

    fn next_hint(&self) -> String {
        match self.gate() {
            Gate::Browse => "Choose the folder that contains S4.exe.".into(),
            Gate::Check => "The gate opens once the supported GOG build is verified.".into(),
            Gate::Setup => {
                "Setup translates the game and builds s4play; this can take minutes.".into()
            }
            Gate::Launch => "Press the seal to start s4play with the chosen picture.".into(),
            Gate::Stop => "The current operation is running; Stop ends its process group.".into(),
        }
    }

    fn picture_panel(&self) -> Element<'_, Message> {
        let resolution = pick_list(&self.presets[..], Some(self.preset), Message::Preset)
            .style(theme::pick_list_style)
            .padding(6)
            .width(Length::Fill);
        let scaling = pick_list(&SCALES[..], Some(self.scale), Message::Scale)
            .style(theme::pick_list_style)
            .padding(6)
            .width(Length::Fill);

        let mut fields = column![
            row![
                text("Resolution")
                    .font(theme::ui())
                    .size(12)
                    .width(Length::Fixed(92.0))
                    .style(ink(theme::MUTED)),
                resolution,
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                text("Scaling")
                    .font(theme::ui())
                    .size(12)
                    .width(Length::Fixed(92.0))
                    .style(ink(theme::MUTED)),
                scaling,
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(6);
        if self.preset == Preset::Custom {
            fields = fields.push(
                row![
                    text("Size")
                        .font(theme::ui())
                        .size(12)
                        .width(Length::Fixed(92.0))
                        .style(ink(theme::MUTED)),
                    text_input("1920", &self.width)
                        .on_input(Message::Width)
                        .on_submit(Message::Noop)
                        .padding(6)
                        .style(theme::text_input_style)
                        .width(Length::Fixed(88.0)),
                    text("×")
                        .font(theme::ui())
                        .size(13)
                        .style(ink(theme::MUTED)),
                    text_input("1080", &self.height)
                        .on_input(Message::Height)
                        .on_submit(Message::Noop)
                        .padding(6)
                        .style(theme::text_input_style)
                        .width(Length::Fixed(88.0)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }
        let (hint, tone) = self.size_text();
        container(
            column![
                engraved("PICTURE", 12.0),
                fields,
                text(hint).font(theme::ui()).size(11).style(tint(tone)),
            ]
            .spacing(8),
        )
        .padding(14)
        .style(theme::tablet)
        .into()
    }

    fn chronicle(&self) -> Element<'_, Message> {
        let mut lines = column![].spacing(1).width(Length::Fill);
        if self.log.is_empty() {
            lines = lines.push(
                text("The chronicle begins when setup or the game runs.")
                    .font(theme::ui())
                    .size(11)
                    .style(ink(theme::MUTED)),
            );
        } else {
            for line in &self.log {
                lines = lines.push(
                    text(line)
                        .font(Font::MONOSPACE)
                        .size(11)
                        .style(ink(Color {
                            a: 0.86,
                            ..theme::CREAM
                        }))
                        .width(Length::Fill)
                        .wrapping(text::Wrapping::Word),
                );
            }
        }

        container(
            column![
                row![
                    engraved("CHRONICLE", 13.0),
                    space::horizontal(),
                    secondary("Stop", self.job.is_some().then_some(Message::Stop)),
                ]
                .align_y(Alignment::Center),
                scrollable(lines)
                    .style(theme::scrollable_style)
                    .height(Length::Fill)
                    .width(Length::Fill),
            ]
            .spacing(8),
        )
        .padding(12)
        .style(theme::iron_panel)
        .width(Length::Fixed(330.0))
        .height(Length::Fill)
        .into()
    }

    fn seal(&self) -> Element<'_, Message> {
        let gate = self.gate();
        let (label, sub) = (gate.label(), gate.sub());
        let color = if gate == Gate::Stop {
            theme::CREAM
        } else {
            theme::BASALT
        };
        let words = container(
            column![
                text(label)
                    .font(theme::display())
                    .size(18)
                    .style(ink(color))
                    .width(Length::Fill)
                    .align_x(Alignment::Center),
                text(sub)
                    .font(theme::ui())
                    .size(10)
                    .style(ink(color))
                    .width(Length::Fill)
                    .align_x(Alignment::Center),
            ]
            .spacing(2)
            .align_x(Alignment::Center),
        )
        .width(196)
        .height(196)
        .center_x(Length::Fill)
        .center_y(Length::Fill);

        let hit = button(text("").font(theme::ui()).size(1))
            .width(196)
            .height(196)
            .padding(0)
            .style(theme::seal_hit)
            .on_press(gate.message());
        let hit = container(hit)
            .width(196)
            .height(196)
            .center_x(Length::Fill)
            .center_y(Length::Fill);

        container(stack![
            seal::view(self.gems(), gate == Gate::Stop),
            hit,
            words
        ])
        .width(Length::Fill)
        .center_x(Length::Fill)
        .into()
    }

    fn gems(&self) -> [Color; 3] {
        [
            gem(self.game_state().1),
            gem(self.version_state().1),
            gem(self.build_state().1),
        ]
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

fn is_activation(key: &iced::keyboard::Key, repeat: bool) -> bool {
    !repeat
        && matches!(
            key,
            iced::keyboard::Key::Named(
                iced::keyboard::key::Named::Enter | iced::keyboard::key::Named::Space
            )
        )
}

fn tint(tone: Tone) -> impl Fn(&Theme) -> text::Style {
    move |_| text::Style {
        color: Some(tone.color()),
    }
}

fn engraved<'a>(label: &'a str, size: f32) -> Element<'a, Message> {
    let shadow = container(
        text(label)
            .font(theme::display())
            .size(size)
            .style(ink(Color {
                a: 0.85,
                ..theme::IRON
            })),
    )
    .padding(Padding {
        top: 1.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    });
    stack![
        shadow,
        text(label)
            .font(theme::display())
            .size(size)
            .style(ink(theme::GOLD_LIGHT))
    ]
    .into()
}

fn ink(color: Color) -> impl Fn(&Theme) -> text::Style {
    move |_| text::Style { color: Some(color) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gate {
    Browse,
    Check,
    Setup,
    Launch,
    Stop,
}

impl Gate {
    fn label(self) -> &'static str {
        match self {
            Self::Browse => "CHOOSE",
            Self::Check => "CHECK",
            Self::Setup => "SET UP",
            Self::Launch => "ENTER",
            Self::Stop => "STOP",
        }
    }

    fn sub(self) -> &'static str {
        match self {
            Self::Browse => "GAME FOLDER",
            Self::Check => "VERSION",
            Self::Setup => "BUILD",
            Self::Launch => "THE GAME",
            Self::Stop => "RUNNING",
        }
    }

    fn message(self) -> Message {
        match self {
            Self::Browse => Message::Browse,
            Self::Check => Message::Check,
            Self::Setup => Message::Setup,
            Self::Launch => Message::Launch,
            Self::Stop => Message::Stop,
        }
    }
}

fn secondary<'a>(label: &'a str, message: Option<Message>) -> button::Button<'a, Message> {
    let button = button(text(label).font(theme::ui()).size(13))
        .padding([6, 12])
        .style(theme::secondary_button);
    match message {
        Some(message) => button.on_press(message),
        None => button,
    }
}

fn step<'a>(
    numeral: &'a str,
    title: &'a str,
    state: (String, Tone),
    body: Element<'a, Message>,
) -> Element<'a, Message> {
    let (label, tone) = state;
    column![
        row![
            text(numeral)
                .font(theme::display())
                .size(13)
                .style(ink(theme::GOLD))
                .width(22),
            text(title)
                .font(theme::ui())
                .size(15)
                .style(ink(theme::CREAM)),
            space::horizontal(),
            chip(label, tone),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![iced::widget::Space::new().width(22), body].spacing(8),
    ]
    .spacing(6)
    .into()
}

fn chip<'a>(label: String, tone: Tone) -> Element<'a, Message> {
    container(
        text(label)
            .font(theme::ui())
            .size(11)
            .style(ink(theme::CREAM)),
    )
    .padding([1, 6])
    .style(theme::chip(tone.color()))
    .into()
}

fn gem(tone: Tone) -> Color {
    if tone == Tone::Muted {
        theme::GOLD_DARK
    } else {
        tone.color()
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

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;

    #[test]
    fn enter_and_space_activate_the_seal() {
        assert!(is_activation(&Key::Named(Named::Enter), false));
        assert!(is_activation(&Key::Named(Named::Space), false));
        assert!(!is_activation(&Key::Named(Named::Enter), true));
        assert!(!is_activation(&Key::Character("x".into()), false));
    }
}
