use super::*;
use keyboard::key::Named;
use std::sync::Mutex;

pub const TABS: [&str; 10] = [
    "CHAT",
    "MODULES",
    "DASHBOARD",
    "TASK MANAGER",
    "Apps",
    "NOTES",
    "GALLERY",
    "TERMINAL",
    "PHONE",
    "SETTINGS",
];
pub const MIN: Size = Size::new(400., 620.);
pub const MINI: Size = Size::new(368., 64.);
pub const THEMES: [(&str, Color, Color); 3] = [
    (
        "JARVIS Matrix",
        Color::from_rgb8(16, 185, 129),
        Color::from_rgb8(5, 5, 5),
    ),
    (
        "Sarvam AI",
        Color::from_rgb8(230, 126, 34),
        Color::from_rgb8(10, 10, 15),
    ),
    (
        "Midnight Frost",
        Color::from_rgb8(226, 232, 240),
        Color::BLACK,
    ),
];

#[derive(Clone, Debug)]
pub enum Action {
    Window(window::Event),
    Overlay,
    Fullscreen,
    Pin,
    Theme,
    Dialog,
    Dismiss,
    Step(bool),
    Activate,
    Help,
    Sample,
}

#[derive(Default)]
pub struct State {
    pub enabled: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub pinned: bool,
    pub dialog: bool,
    pub help: bool,
    pub choice: usize,
    pub theme: usize,
    pub scale: f32,
    pub ui_scale: f32,

    pub trace: bool,
    pub frames: u64,
    pub restore: Option<Bounds>,
}

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub position: Option<Point>,
    pub size: Size,
    pub maximized: bool,
}
pub static SAVED: Mutex<Option<Bounds>> = Mutex::new(None);

impl Bounds {
    pub fn parse(s: &str) -> Option<Self> {
        let values = s
            .split_whitespace()
            .map(str::parse::<f32>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let [x, y, w, h, max] = values[..] else {
            return None;
        };
        if !values.iter().all(|v| v.is_finite()) || w > 32768. || h > 32768. {
            return None;
        }
        let size = Size::new(w.round().max(MIN.width), h.round().max(MIN.height));
        let point = Point::new(x.round(), y.round());
        #[cfg(windows)]
        let position = native::visible(point, size).then_some(point);
        #[cfg(not(windows))]
        let position = Some(point);
        Some(Self {
            position,
            size,
            maximized: max == 1.,
        })
    }
}

pub fn state_path() -> Option<std::path::PathBuf> {
    if recovery::isolated()
        || env::var_os("PROBE_OUT").is_some()
        || env::var_os("SHELL_EPHEMERAL").is_some()
    {
        return None;
    }
    env::var_os("LOCALAPPDATA").map(|root| {
        std::path::PathBuf::from(root)
            .join("JarvisRustPreview")
            .join("shell.bounds")
    })
}

pub fn save() -> std::io::Result<()> {
    let Some(path) = state_path() else {
        return Ok(());
    };
    let Some(Bounds {
        position: Some(p),
        size,
        maximized,
    }) = *SAVED.lock().unwrap()
    else {
        return Ok(());
    };
    std::fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(
        &tmp,
        format!(
            "{} {} {} {} {}",
            p.x,
            p.y,
            size.width,
            size.height,
            u8::from(maximized)
        ),
    )?;
    std::fs::rename(tmp, path)
}

impl State {
    pub fn modal(&self) -> bool {
        self.dialog || self.help
    }
    pub fn shortcut(&self, key: &Named, mods: keyboard::Modifiers, mini: bool) -> Option<Action> {
        use self::Action::*;
        if self.trace && *key == Named::F8 {
            return Some(Sample);
        }
        if self.modal() {
            return Some(match key {
                Named::Escape | Named::F1 => Dismiss,
                Named::Tab | Named::ArrowRight | Named::ArrowLeft if self.dialog => {
                    Step(mods.shift() || *key == Named::ArrowLeft)
                }
                Named::Enter | Named::Space => Activate,
                _ => return None,
            });
        }
        match key {
            Named::F10 => Some(Overlay),
            Named::F6 if !mini => Some(Step(mods.shift())),
            Named::Escape if mini => Some(Overlay),
            Named::F12 if !mini => Some(Pin),
            _ if mini => None,
            Named::F11 => Some(Fullscreen),
            Named::Escape if self.fullscreen => Some(Fullscreen),
            Named::F1 => Some(Help),
            Named::F2 => Some(Dialog),
            Named::F3 => Some(Theme),
            Named::Tab if mods.control() => Some(Step(mods.shift())),
            Named::ArrowRight | Named::ArrowLeft if mods.alt() => {
                Some(Step(*key == Named::ArrowLeft))
            }
            _ => None,
        }
    }
}

impl App {
    pub fn shell_action(&mut self, action: Action) -> Task<Msg> {
        use self::Action::*;
        match action {
            Sample => println!(
                "frames {}",
                self.shell.frames
                    + scene::BACKDROP_UPLOADS.load(std::sync::atomic::Ordering::Relaxed)
            ),
            Window(event) => {
                let state = &mut self.shell;
                match event {
                    window::Event::Opened { position, size } => {
                        self.width = size.width;
                        if state.restore.is_none() {
                            state.restore = Some(Bounds {
                                position,
                                size,
                                maximized: false,
                            })
                        }
                        #[cfg(windows)]
                        return win(|id| {
                            Task::batch([
                                window::run(id, native::watch).map(Msg::Native),
                                window::scale_factor(id).map(|scale| {
                                    Msg::Shell(Action::Window(window::Event::Rescaled(scale)))
                                }),
                            ])
                        });
                    }
                    window::Event::Moved(p)
                        if !self.overlay
                            && !state.fullscreen
                            && !state.maximized
                            && p.x > -30000.
                            && p.y > -30000. =>
                    {
                        if let Some(b) = &mut state.restore {
                            b.position = Some(p)
                        }
                    }
                    window::Event::Rescaled(scale) => state.scale = scale,
                    window::Event::Resized(size) => {
                        #[cfg(windows)]
                        let size = native::normal_client_size(state.ui_scale).unwrap_or(size);
                        self.width = size.width;
                        if !self.overlay
                            && !state.fullscreen
                            && size.width >= MIN.width
                            && size.height >= MIN.height
                        {
                            return win(move |id| {
                                window::is_maximized(id).map(move |max| Msg::Bounds(size, max))
                            });
                        }
                    }
                    window::Event::CloseRequested => return iced::exit(),
                    _ => {}
                }
            }

            Overlay => {
                if self.shell.fullscreen {
                    return Task::none();
                }
                self.modules.stop();
                self.overlay = !self.overlay;
                let mini = self.overlay;
                #[cfg(windows)]
                native::chrome(mini, false);
                let bounds = self.shell.restore.unwrap_or(Bounds {
                    position: None,
                    size: Size::new(900., 670.),
                    maximized: false,
                });
                let level = if mini || self.shell.pinned {
                    window::Level::AlwaysOnTop
                } else {
                    window::Level::Normal
                };
                return win(move |id| {
                    let mut task = window::set_min_size(id, Some(if mini { MINI } else { MIN }))
                        .chain(window::maximize(id, false))
                        .chain(window::resize(id, if mini { MINI } else { bounds.size }))
                        .chain(window::set_level(id, level));
                    if !mini {
                        if let Some(p) = bounds.position {
                            task = task.chain(window::move_to(id, p))
                        }
                        if bounds.maximized {
                            task = task.chain(window::maximize(id, true))
                        }
                    }
                    task
                });
            }
            Fullscreen => {
                self.shell.fullscreen = !self.shell.fullscreen;
                #[cfg(windows)]
                native::chrome(false, self.shell.fullscreen);
                let mode = if self.shell.fullscreen {
                    window::Mode::Fullscreen
                } else {
                    window::Mode::Windowed
                };
                return win(move |id| window::set_mode(id, mode));
            }
            Pin => {
                self.shell.pinned = !self.shell.pinned;
                let level = if self.shell.pinned {
                    window::Level::AlwaysOnTop
                } else {
                    window::Level::Normal
                };
                return win(move |id| window::set_level(id, level));
            }
            Theme => {
                self.util.prefs.custom = false;
                self.shell.theme = (self.shell.theme + 1) % THEMES.len();
            }
            Dialog => {
                self.shell.dialog = true;
                self.shell.choice = 0;
            }
            Help => self.shell.help = true,
            Dismiss | Activate => {
                self.shell.dialog = false;
                self.shell.help = false;
            }
            Step(back) => {
                if self.shell.dialog {
                    self.shell.choice = 1 - self.shell.choice
                } else {
                    let i = TABS.iter().position(|p| *p == self.page).unwrap_or(2);
                    for n in 1..=10 {
                        let page = TABS[(i + if back { 10 - n } else { n }) % 10];
                        if self.util.prefs.visible(page) {
                            return self.update(Msg::Page(page));
                        }
                    }
                }
            }
        }
        #[cfg(windows)]
        native::chrome(self.overlay, self.shell.modal() || self.shell.fullscreen);
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_bounds() {
        assert!(Bounds::parse("0 NaN 500 700 0").is_none());
        assert!(Bounds::parse("0 0 500 700").is_none());
        assert_eq!(Bounds::parse("0 0 10 10 0").unwrap().size, MIN);
    }
    #[test]
    fn navigation_and_modal_are_scoped() {
        let (mut app, _) = App::new(false, 900.);
        app.shell.enabled = true;
        app.page = "CHAT";
        let _ = app.shell_action(Action::Step(true));
        assert_eq!(app.page, "SETTINGS");
        let _ = app.shell_action(Action::Dialog);
        let _ = app.shell_action(Action::Step(false));
        assert_eq!(app.shell.choice, 1);
        assert_eq!(app.page, "SETTINGS");
        let _ = app.shell_action(Action::Activate);
        assert!(!app.shell.modal());
    }
}
