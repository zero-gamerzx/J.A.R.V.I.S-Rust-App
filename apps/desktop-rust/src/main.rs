mod beat;
mod hud;
mod local_model;
mod matrix;
mod module_data;
mod modules;
#[cfg(windows)]
mod native;
mod network;
mod panel_rules;
mod panels;
mod recovery;
mod scene;
mod shell;
mod speech;
mod ui;
mod utilities_view;
mod utility;
mod utility_rules;
mod workspace;
use iced::{
    Border, Color, Element, Fill, Font, Point, Size, Subscription, Task, Theme, keyboard, mouse,
    widget::*, window,
};
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
    time::Instant,
};
#[derive(Clone, Debug)]
enum Msg {
    Module(modules::Action),
    Panels(panels::Action),
    Chat(workspace::Action),
    Utility(utility::Action),
    Orbit(bool),
    Motion(Point),
    Widget(usize),
    Shell(shell::Action),
    Bounds(Size, bool),
    Frame(Instant, Option<std::sync::Arc<()>>),
    Native(Result<(), String>),
    Size(Size),
    Page(&'static str),
    OpenSpeech,
    Input(String),
    Edit(text_editor::Action),
    Submit,
    Mode(&'static str),
    Focus,
    Drag,
    Max,
    Min,
    Close,
    Capture(window::Screenshot),
    Pose(f32, window::Screenshot),
    Key(keyboard::Event),
    Pan(Point),
    Grab(bool),
    Zoom(mouse::ScrollDelta),
    Adapter(String),
}
// Bounded diagnostic recording. Only enabled with PROBE_OUT and --record-hud.
#[derive(Default)]
struct Sequence {
    start: Option<Instant>,
    next: f32,
    pending: bool,
    frames: Vec<(f32, window::Screenshot)>,
}
struct App {
    modules: modules::State,
    panels: panels::State,
    chat: workspace::State,
    util: utility::State,
    matrix: Option<matrix::Run>,
    sequence: Option<Sequence>,
    hud: hud::Hud,
    shell: shell::State,
    start: Instant,
    local_time: String,
    t: f32,
    width: f32,
    page: &'static str,
    editor: text_editor::Content,
    input: String,
    history: Vec<String>,
    model: String,
    reason: String,
    custom_colors: Option<(u32, u32)>,
    mode: &'static str,
    focus: bool,
    overlay: bool,
    flash: bool,
    pan: Point,
    grab: bool,
    last: Option<Point>,
    zoom: f32,
    out: Option<String>,
    paced: bool,
    duration: f32,
    capture_started: Option<Instant>,
}
// The probe owns one window. Record redraw notifications independently of
// the animation clock so pacing cannot inflate the measured redraw rate.
static BACKDROP_FRAMES: std::sync::Mutex<Vec<f32>> = std::sync::Mutex::new(Vec::new());
static REDRAWS: std::sync::Mutex<Vec<Instant>> = std::sync::Mutex::new(Vec::new());
static DELAYS: std::sync::Mutex<Vec<(&'static str, Instant, f64)>> =
    std::sync::Mutex::new(Vec::new());

fn record_delay(stage: &'static str, start: Instant, end: Instant) {
    let ms = end.saturating_duration_since(start).as_secs_f64() * 1000.;
    if ms > 20. {
        DELAYS.lock().unwrap().push((stage, end, ms));
    }
}
// Only timed probes construct these guards. Include early-return paths.
struct ProbeSpan(&'static str, Instant);
impl Drop for ProbeSpan {
    fn drop(&mut self) {
        let end = Instant::now();
        let ms = end.duration_since(self.1).as_secs_f64() * 1000.;
        if ms >= 4.
            || matches!(
                self.0,
                "chat_sample" | "terminal_burst" | "route" | "terminal_grid"
            )
        {
            DELAYS.lock().unwrap().push((self.0, end, ms));
        }
    }
}
fn clock(state: &App) -> Subscription<Msg> {
    let measure = state.out.is_some();
    let paced = state.paced && cfg!(windows);
    let frames = window::frames()
        .with((measure, paced))
        .filter_map(|((measure, paced), now)| {
            if measure {
                REDRAWS.lock().unwrap().push(now);
            }
            (!paced).then_some(Msg::Frame(now, None))
        });
    #[cfg(windows)]
    if paced {
        // A timed probe still needs a model tick when its capture is due.
        let deadline = state.out.as_ref().and_then(|_| {
            state
                .start
                .checked_add(std::time::Duration::try_from_secs_f32(3. + state.duration).ok()?)
        });
        let ticks = Subscription::run_with((state.backdrop_only(), deadline), native::ticks)
            .map(|(time, permit)| Msg::Frame(time, Some(permit)));
        return if measure {
            Subscription::batch([frames, ticks])
        } else {
            ticks
        };
    }
    frames
}
fn resolve_shell_mode(explicit_shell: bool, overlay: bool, has_probe_out: bool) -> bool {
    explicit_shell || (!overlay && !has_probe_out)
}

fn main() -> iced::Result {
    match recovery::start() {
        Ok(true) => return Ok(()),
        Ok(false) => {}
        Err(e) => {
            eprintln!("Profile operation failed: {e}");
            std::process::exit(2)
        }
    }

    if env::var_os("PROBE_OUT").is_some() {
        // Reserve once, outside the measurement window. Keep full redraw resolution.
        let seconds = env::var("PROBE_SECONDS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(15);
        BACKDROP_FRAMES
            .lock()
            .unwrap()
            .reserve((seconds.min(3600) + 4) * 120);
        REDRAWS
            .lock()
            .unwrap()
            .reserve((seconds.min(3600) + 4) * 120);
    }
    let explicit_shell = env::args().any(|s| s == "--shell");
    let overlay = !explicit_shell && env::args().any(|s| s == "--overlay");
    let has_probe = env::var_os("PROBE_OUT").is_some() || env::var_os("PROBE_PACED").is_some();
    let shell_mode = resolve_shell_mode(explicit_shell, overlay, has_probe);
    let zoom = if shell_mode && env::var_os("PROBE_OUT").is_some() {
        env::var("SHELL_SCALE")
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
            .filter(|v| (1.0..=2.0).contains(v))
            .unwrap_or(1.)
    } else {
        1.
    };
    let saved = if shell_mode {
        shell::state_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| shell::Bounds::parse(&s))
            .or_else(recovery::bounds)
    } else {
        None
    };
    let size = if overlay {
        (360., 300.)
    } else if env::args().any(|s| s == "--fixture-size") {
        (1280., 800.)
    } else if env::args().any(|s| s == "--minimum") {
        (400., 620.)
    } else if env::args().any(|s| s == "--compact") {
        (900., 670.)
    } else if env::args().any(|s| s == "--wide") {
        (1920., 1032.)
    } else if explicit_shell {
        (900., 670.)
    } else {
        (1280., 800.)
    };
    let size = saved.map(|b| b.size).unwrap_or(Size::from(size));
    let result = iced::application(
        move || {
            let (mut app, task) = App::new(overlay, size.width);
            if shell_mode {
                app.shell.enabled = true;
                app.util.load();
                if app.out.is_some() && env::var_os("SCREEN_MATRIX").is_some() {
                    // The frozen matrix has no animation clock. Apply its pose once.
                    if app.hud.pose.is_some() {
                        app.hud.step(0., 0.);
                    }
                    app.matrix = Some(Default::default())
                }
                recovery::restore(&mut app);
                if app.out.is_some()
                    && let Ok(v) = env::var("MODULE_INDEX")
                {
                    app.page = "MODULES";
                    app.modules.page = v.parse::<usize>().unwrap_or_default().min(3);
                    if env::var_os("MODULE_NOTES").is_some() {
                        let _ = app.modules.update(modules::Action::Notes);
                    }
                }
                if app.out.is_some()
                    && let Ok(fixture) = env::var("PANEL_SAMPLE")
                {
                    use panels::Action::*;
                    app.page = "TERMINAL";
                    let actions = match fixture.as_str() {
                        "files" => {
                            app.page = "CHAT";
                            app.chat.mode = 1;
                            vec![Project, File(0), File(2), Burst]
                        }
                        "feed" => {
                            app.page = "CHAT";
                            app.chat.mode = 2;
                            vec![Events, Event(1)]
                        }
                        "menu" => vec![Menu],
                        "burst" => vec![Burst],
                        _ => vec![],
                    };
                    for a in actions {
                        let _ = app.panels.update(a);
                    }
                }
                if app.out.is_some()
                    && let Ok(mode) = env::var("WORKSPACE_MODE")
                {
                    app.page = "CHAT";
                    app.chat.mode = mode.parse::<usize>().unwrap_or_default().min(2);
                    if env::var_os("CHAT_SAMPLE").is_some() {
                        let _ = app.chat.update(workspace::Action::Sample);
                    }
                }
                app.shell.theme = app.util.prefs.theme;
                if app.out.is_some()
                    && let Ok(p) = env::var("UTILITY_PAGE")
                    && let Some(&page) = shell::TABS.iter().find(|&&v| v == p && utility::page(v))
                {
                    app.page = page;
                    let idx = env::var("UTILITY_INDEX")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(0);
                    app.util.samples = env::var_os("UTILITY_SAMPLES").is_some();
                    match page {
                        "TASK MANAGER" => app.util.task = idx.min(5),
                        "SETTINGS" => app.util.section = idx.min(7),
                        "PHONE" => app.util.phone = idx == 1,
                        "NOTES" => app.util.editing = idx == 1,
                        "GALLERY" if idx > 0 && app.util.samples => {
                            app.util.picture = Some((idx - 1).min(2))
                        }
                        _ => {}
                    }
                }
                app.focus = app.out.is_some() && env::args().any(|s| s == "--focus");
                app.shell.scale = 1.;
                app.shell.ui_scale = zoom;

                app.shell.trace = env::var_os("SHELL_TRACE").is_some();
                app.shell.restore = saved;
                app.shell.maximized = saved.is_some_and(|b| b.maximized);
                app.paced = cfg!(windows);
            }
            let task = if app.matrix.is_some() {
                Task::batch([task, matrix::capture_after(2000)])
            } else {
                task
            };
            (app, task)
        },
        App::update,
        App::view,
    )
    .title(App::title)
    .scale_factor(move |_| zoom)
    .window(window::Settings {
        size,
        min_size: shell_mode.then_some(shell::MIN),
        position: saved
            .and_then(|b| b.position)
            .map(window::Position::Specific)
            .unwrap_or(window::Position::Centered),
        maximized: saved.is_some_and(|b| b.maximized),
        decorations: false,
        // The Electron shell composites the translucent mini panel over its
        // own dark page. Only the standalone overlay probe needs desktop alpha.
        transparent: overlay,
        ..Default::default()
    })
    .theme(|_: &App| Theme::Dark)
    .style(move |app, _| iced::theme::Style {
        background_color: if app.overlay && app.shell.enabled {
            Color::from_rgb8(5, 5, 5)
        } else if app.overlay {
            Color::TRANSPARENT
        } else {
            Color::BLACK
        },
        text_color: Color::WHITE,
    })
    .default_font(Font::with_name("Segoe UI"))
    .subscription(|app| {
        let windows = if app.shell.enabled {
            window::events().filter_map(|(_, event)| match event {
                window::Event::Opened { .. }
                | window::Event::Moved(_)
                | window::Event::Resized(_)
                | window::Event::Rescaled(_) => Some(Msg::Shell(shell::Action::Window(event))),
                _ => None,
            })
        } else {
            window::resize_events().map(|(_, s)| Msg::Size(s))
        };
        let animate = !app.shell.enabled
            || app.out.is_some()
            || (!app.overlay
                && !app.shell.modal()
                && (app.page == "DASHBOARD"
                    || matches!(app.page, "MODULES" | "CHAT" | "TERMINAL")
                    || utility::page(app.page)));
        Subscription::batch([
            if animate && app.matrix.is_none() {
                clock(app)
            } else {
                Subscription::none()
            },
            windows,
            keyboard::listen().map(Msg::Key),
            // A focused text input consumes Escape to clear focus. Dismiss the
            // utility editor on that same keystroke without duplicating ignored events.
            if app.shell.enabled
                && (matches!(app.page, "MODULES" | "CHAT" | "TERMINAL") || utility::page(app.page))
                && !app.overlay
                && !app.shell.modal()
            {
                iced::event::listen_with(|event, status, _| {
                    use keyboard::key::Named;
                    match (event, status) {
                        (
                            iced::Event::Keyboard(
                                k @ keyboard::Event::KeyPressed {
                                    key:
                                        keyboard::Key::Named(
                                            Named::Escape | Named::F4 | Named::F6 | Named::F7,
                                        ),
                                    ..
                                },
                            ),
                            iced::event::Status::Captured,
                        ) => Some(Msg::Key(k)),
                        _ => None,
                    }
                })
            } else {
                Subscription::none()
            },
        ])
    })
    .run();
    if shell_mode
        && result.is_ok()
        && let Err(error) = shell::save()
    {
        eprintln!("Could not save shell bounds: {error}")
    }
    if shell_mode
        && result.is_ok()
        && let Err(e) = utility::persist()
    {
        eprintln!("Could not save preview preferences: {e}")
    }
    if result.is_ok()
        && let Err(e) = recovery::finish()
    {
        eprintln!("Profile save failed: {e}");
        std::process::exit(3)
    }
    result
}
fn save_frame(path: &str, s: &window::Screenshot) {
    let file = File::create(path).expect("capture");
    let mut encoder = png::Encoder::new(BufWriter::new(file), s.size.width, s.size.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&s.rgba)
        .unwrap();
}
fn win(f: impl Fn(window::Id) -> Task<Msg> + Send + 'static) -> Task<Msg> {
    window::latest().and_then(f)
}
impl Drop for App {
    fn drop(&mut self) {
        if self.shell.enabled {
            recovery::queue(self);
            self.util.queue_save(self.shell.theme);
            *shell::SAVED.lock().unwrap() = self.shell.restore;
        }
    }
}
impl App {
    // On these routes only the shader needs an animation-frame clock.
    // Keep screenshots, the dashboard and interactive HUD on full updates.
    fn backdrop_only(&self) -> bool {
        self.paced
            && self.shell.enabled
            && !self.overlay
            && !self.shell.modal()
            && self.page != "DASHBOARD"
            && self.hud.widget == 0
            && self.hud.layer == 0
            && self.hud.pose.is_none()
            && self.sequence.is_none()
            && self.matrix.is_none()
            && self.capture_started.is_none()
    }

    fn title(&self) -> String {
        if self.shell.enabled {
            let view = if self.overlay {
                "Overlay"
            } else if self.shell.help {
                "Keyboard help"
            } else if self.shell.dialog {
                ["CAMERA FEED", "SCREEN SHARE"][self.shell.choice]
            } else {
                self.page
            };
            return format!(
                "JARVIS Desktop | {view} | {} | {}% | F1 help | {} | Widget {}{}",
                self.palette().0,
                (self.shell.scale * 100.).round(),
                hud::STATES[self.hud.state],
                self.hud.widget,
                if view == "MODULES" {
                    self.modules.status()
                } else if view == "CHAT" {
                    self.chat.status() + &self.panels.status()
                } else if view == "TERMINAL" {
                    self.panels.status()
                } else {
                    self.util.status(view)
                }
            );
        }
        let status = match self.page {
            _ if self.overlay => "Overlay".to_owned(),
            "HELP" => "Keyboard help".to_owned(),
            "DASHBOARD" => format!(
                "DASHBOARD | {} | Focus {} | Local messages {}",
                self.mode,
                if self.focus { "on" } else { "off" },
                self.history.len()
            ),
            page => page.to_owned(),
        };
        format!("JARVIS Rust GPU probe | {status} | F1 help")
    }
    fn new(overlay: bool, width: f32) -> (Self, Task<Msg>) {
        let page = match env::var("PROBE_PAGE").as_deref() {
            Ok("terminal") => "TERMINAL",
            Ok("map") => "MAP",
            Ok("type") => "TYPE",
            _ => "DASHBOARD",
        };
        (
            Self {
                matrix: None,
                sequence: (env::var_os("PROBE_OUT").is_some()
                    && env::args().any(|s| s == "--record-hud"))
                .then(Sequence::default),
                modules: Default::default(),
                panels: Default::default(),
                chat: Default::default(),
                util: utility::State::default(),
                hud: hud::Hud::new(),
                shell: shell::State::default(),
                start: Instant::now(),
                local_time: local_time(),
                t: 0.,
                width,
                page,
                editor: text_editor::Content::new(),
                input: String::new(),
                history: vec![],
                model: "Gemini 2.5 Pro".into(),
                reason: "Medium".into(),
                custom_colors: None,
                mode: "ADAPTIVE",
                focus: false,
                overlay,
                flash: false,
                pan: Point::ORIGIN,
                grab: false,
                last: None,
                zoom: 1.,
                out: env::var("PROBE_OUT").ok(),
                paced: env::var("PROBE_PACED").as_deref() == Ok("1"),
                duration: env::var("PROBE_SECONDS")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(15.),
                capture_started: None,
            },
            iced::system::information()
                .map(|i| Msg::Adapter(format!("{} / {}", i.graphics_backend, i.graphics_adapter))),
        )
    }
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        let _span = self.out.as_ref().map(|_| {
            ProbeSpan(
                match &msg {
                    Msg::Chat(workspace::Action::Sample) => "chat_sample",
                    Msg::Panels(panels::Action::Burst) => "terminal_burst",
                    Msg::Chat(_) => "chat_update",
                    Msg::Page(_) => "route",
                    Msg::Frame(..) => "frame_update",
                    _ => "update",
                },
                Instant::now(),
            )
        });
        #[cfg(windows)]
        let previous_page = self.page;
        if self.shell.enabled
            && let Msg::Key(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                modifiers,
                repeat,
                ..
            }) = &msg
        {
            use keyboard::key::Named;
            if !self.overlay
                && !self.shell.modal()
                && self.page == "MODULES"
                && let Some(a) = self.modules.shortcut(*key)
            {
                if *repeat {
                    return Task::none();
                }
                return self.modules.update(a);
            }
            if !self.overlay
                && !self.shell.modal()
                && matches!(self.page, "CHAT" | "TERMINAL")
                && let Some(a) = self.panels.shortcut(
                    *key,
                    self.page == "TERMINAL",
                    if self.page == "CHAT" {
                        self.chat.side()
                    } else {
                        None
                    },
                )
            {
                return self.update(Msg::Panels(a));
            }
            if !self.overlay
                && !self.shell.modal()
                && self.page == "CHAT"
                && let Some(a) = self.chat.shortcut(*key)
            {
                return self.update(Msg::Chat(a));
            }
            if !self.overlay && !self.shell.modal() && utility::page(self.page) {
                match key {
                    Named::PageDown | Named::PageUp => {
                        return operation::scroll_by(
                            "utility-scroll",
                            operation::AbsoluteOffset {
                                x: 0.,
                                y: if *key == Named::PageDown { 320. } else { -320. },
                            },
                        );
                    }
                    Named::F5 => {
                        self.util.leave();
                        return self.update(Msg::Page("DASHBOARD"));
                    }
                    Named::F9 if matches!(self.page, "Apps" | "TASK MANAGER") => {
                        return operation::focus("search");
                    }
                    _ => {}
                }
            }
            if !self.overlay && !self.shell.modal() && self.page == "DASHBOARD" {
                if self.focus && *key == Named::Escape && self.hud.widget == 0 {
                    self.focus = false;
                    return Task::none();
                }
                if self.hud.widget > 0 && !matches!(key, Named::F7) {
                    if !*repeat {
                        self.hud.widget = match (self.hud.widget, key) {
                            (_, Named::Escape) => 0,
                            (3, Named::Enter) => 7,
                            (7, Named::Enter) => 3,
                            (6, Named::Enter) => 9,
                            (9, Named::Enter) => 6,
                            (i, _) => i,
                        };
                    }
                    return Task::none();
                }
                if matches!(key, Named::F4 | Named::F7) {
                    if !*repeat {
                        if *key == Named::F4 {
                            self.hud.cycle(modifiers.shift())
                        } else {
                            self.hud.widget =
                                (self.hud.widget + if modifiers.shift() { 9 } else { 1 }) % 10;
                        }
                    }
                    return Task::none();
                }
            }
            if !self.overlay
                && !self.shell.modal()
                && let Some(a) = self.util.shortcut(self.page, *key, modifiers.shift())
            {
                if *repeat {
                    return Task::none();
                }
                return self.utility_action(a);
            }
            if let Some(action) = self.shell.shortcut(key, *modifiers, self.overlay) {
                if *repeat {
                    return Task::none();
                }
                return self.shell_action(action);
            }
            if self.overlay
                || self.shell.modal()
                || matches!(key, keyboard::key::Named::F4 | keyboard::key::Named::F8)
            {
                return Task::none();
            }
        }
        match msg {
            Msg::Module(a) => return self.modules.update(a),
            Msg::Panels(a) => return self.panels.update(a),
            Msg::Chat(a) => {
                if matches!(
                    a,
                    workspace::Action::Mode(_)
                        | workspace::Action::Panel(_)
                        | workspace::Action::Focus
                ) {
                    self.panels.blur()
                }
                return self.chat.update(a);
            }
            Msg::Utility(a) => return self.utility_action(a),
            Msg::Widget(i) => self.hud.widget = i,
            Msg::Orbit(on) => {
                self.hud.dragging = on;
                self.hud.last = None;
            }
            Msg::Motion(p) => self.hud.drag(p),
            Msg::Shell(action) => return self.shell_action(action),
            Msg::Bounds(size, max) => {
                if !self.overlay && !self.shell.fullscreen {
                    self.shell.maximized = max;
                    if let Some(b) = &mut self.shell.restore {
                        b.maximized = max;
                        if !max {
                            #[cfg(windows)]
                            let size =
                                native::normal_client_size(self.shell.ui_scale).unwrap_or(size);
                            b.size = size
                        }
                    }
                }
            }
            Msg::Native(result) => {
                if let Err(e) = result {
                    eprintln!("Native field failed: {e}")
                }
            }
            Msg::Adapter(name) => {
                println!("{name}");
                if let Some(base) = &self.out {
                    std::fs::write(format!("{base}.adapter"), name).expect("adapter log");
                }
            }
            Msg::Frame(tick, _permit) => {
                self.shell.frames += 1;
                let received = Instant::now();
                // Skip stale animation poses after a blocked event loop.
                let now = if received.saturating_duration_since(tick).as_millis() > 20 {
                    received
                } else {
                    tick
                };
                let previous = self.t;
                self.t = now.saturating_duration_since(self.start).as_secs_f32();
                if self.width > 1450. && self.matrix.is_none() && self.t.trunc() != previous.trunc()
                {
                    self.local_time = local_time();
                }
                self.hud.step(self.t - previous, self.t);
                if let Some(seq) = &mut self.sequence {
                    if self.t < 3. {
                        return Task::none();
                    }
                    let elapsed = now
                        .saturating_duration_since(*seq.start.get_or_insert(now))
                        .as_secs_f32();
                    // Interrupt the first pulse before it decays, then let the second settle.
                    if (self.hud.state == 0 && elapsed >= 0.20)
                        || (self.hud.state == 1 && elapsed >= 0.425)
                    {
                        self.hud.cycle(false);
                    }
                    if seq.pending {
                        return Task::none();
                    }
                    if elapsed >= 1.5 || seq.frames.len() >= 30 {
                        let base = self.out.as_ref().expect("diagnostic path");
                        let mut samples = BufWriter::new(
                            File::create(format!("{base}.csv")).expect("timestamps"),
                        );
                        writeln!(samples, "index,request_s").unwrap();
                        for (i, (t, s)) in seq.frames.iter().enumerate() {
                            writeln!(samples, "{i},{t}").unwrap();
                            save_frame(&format!("{base}-{i:02}.png"), s);
                        }
                        return iced::exit();
                    }
                    if elapsed >= seq.next {
                        seq.pending = true;
                        seq.next = elapsed + 0.045;
                        return win(move |id| {
                            window::screenshot(id).map(move |s| Msg::Pose(elapsed, s))
                        });
                    }
                    return Task::none();
                }
                if let Some(base) = &self.out {
                    record_delay("tick_to_update", tick, received);
                    if !self.shell.enabled && self.overlay && self.t > 1.0 && self.width < 400. {
                        return win(|id| window::resize(id, Size::new(420., 350.)));
                    }
                    if self.capture_started.is_none() && self.t >= 3. + self.duration {
                        self.capture_started = Some(now);
                        let mut backdrop = BufWriter::new(
                            File::create(format!("{base}-backdrop.csv")).expect("backdrop trace"),
                        );
                        writeln!(backdrop, "shader_time_ms").unwrap();
                        for time in BACKDROP_FRAMES.lock().unwrap().iter() {
                            writeln!(backdrop, "{:.4}", time * 1000.).unwrap();
                        }
                        let mut delays = BufWriter::new(
                            File::create(format!("{base}-delays.csv")).expect("delay trace"),
                        );
                        writeln!(delays, "stage,end_ms,duration_ms").unwrap();
                        for (stage, end, duration) in DELAYS.lock().unwrap().iter() {
                            let t = end.saturating_duration_since(self.start).as_secs_f64() * 1000.;
                            writeln!(delays, "{stage},{t:.4},{duration:.4}").unwrap();
                        }
                        let mut file =
                            BufWriter::new(File::create(format!("{base}.csv")).expect("trace"));
                        writeln!(file, "redraw_ms").unwrap();
                        for frame in REDRAWS.lock().unwrap().iter() {
                            let t =
                                frame.saturating_duration_since(self.start).as_secs_f64() * 1000.;
                            if t < 3000. {
                                continue;
                            }
                            writeln!(file, "{t:.4}").unwrap();
                        }
                    }
                    if let Some(started) = self.capture_started {
                        self.t = 5.;
                        // Let the fixed pose reach the renderer before requesting a screenshot.
                        if now.saturating_duration_since(started).as_millis() >= 100 {
                            self.capture_started = Some(now);
                            return win(|id| window::screenshot(id).map(Msg::Capture));
                        }
                    }
                }
            }
            Msg::Pose(t, s) => {
                if let Some(seq) = &mut self.sequence {
                    seq.pending = false;
                    seq.frames.push((t, s));
                }
            }
            Msg::Capture(s) => {
                if self.matrix.is_some() {
                    return self.next_screen(&s);
                }
                if self.page == "TYPE" {
                    println!(
                        "Input matches: {}. Editor matches: {}",
                        self.input == "abc",
                        self.editor.text().trim() == "def"
                    );
                }
                save_frame(&format!("{}.png", self.out.as_ref().unwrap()), &s);
                return iced::exit();
            }
            Msg::Size(size) => self.width = size.width,
            Msg::Focus if self.overlay => {
                return win(|id| window::resize(id, Size::new(420., 350.)));
            }
            Msg::Focus => self.focus = !self.focus,
            Msg::Drag => return win(window::drag),
            Msg::Max => return win(window::toggle_maximize),
            Msg::Min => {
                self.modules.stop();
                return win(|id| window::minimize(id, true));
            }
            Msg::Close => return iced::exit(),
            Msg::Mode(m) => self.mode = m,
            Msg::OpenSpeech => {
                self.modules.page = 1;
                return self.update(Msg::Page("MODULES"));
            }
            Msg::Page(page) => {
                if page != "MODULES" {
                    self.modules.stop();
                }
                if self.backdrop_only() {
                    // Resume the dashboard on the same clock as the last shader repaint.
                    self.t = self.start.elapsed().as_secs_f32();
                }
                self.util.leave();
                self.focus = false;
                self.panels.blur();
                self.page = page;
                let restore = if page == "CHAT" {
                    self.chat.restore()
                } else {
                    Task::none()
                };
                if self.shell.enabled
                    && self.width <= 1450.
                    && let Some(index) = shell::TABS.iter().position(|p| *p == page)
                {
                    return restore.chain(operation::snap_to(
                        "shell-tabs",
                        scrollable::RelativeOffset {
                            x: index as f32 / 9.,
                            y: 0.,
                        },
                    ));
                }
                return restore;
            }
            Msg::Edit(action) => self.editor.perform(action),
            Msg::Input(value) => self.input = value,
            Msg::Submit => {
                if !self.input.trim().is_empty() {
                    self.history.push(std::mem::take(&mut self.input));
                }
            }
            Msg::Grab(on) => {
                self.grab = on;
                self.last = None;
            }
            Msg::Pan(p) => {
                if self.grab {
                    if let Some(old) = self.last {
                        self.pan += p - old;
                    }
                    self.last = Some(p);
                }
            }
            Msg::Zoom(
                mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. },
            ) => self.zoom = (self.zoom * 1.2_f32.powf(y.signum())).clamp(0.25, 8.),
            Msg::Key(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                modifiers,
                ..
            }) => match key {
                #[cfg(windows)]
                keyboard::key::Named::F1 if !self.overlay => self.page = "HELP",
                keyboard::key::Named::F5 if !self.overlay => {
                    self.page = "DASHBOARD";
                    self.focus = !self.focus;
                }
                keyboard::key::Named::F6 if !self.overlay => {
                    self.page = "DASHBOARD";
                    self.mode = match self.mode {
                        "ADAPTIVE" => "LOCAL",
                        "LOCAL" => "CLOUD",
                        _ => "ADAPTIVE",
                    };
                }
                keyboard::key::Named::F7 if !self.overlay => {
                    self.focus = false;
                    self.page = "TERMINAL";
                }
                keyboard::key::Named::F9
                    if self.page == "DASHBOARD" && !self.overlay && self.width >= 1024. =>
                {
                    self.focus = false;
                    return operation::focus("transcript");
                }
                keyboard::key::Named::F8 => self.flash = !self.flash,
                keyboard::key::Named::F2 => self.page = "MAP",
                #[cfg(windows)]
                keyboard::key::Named::F4 if !self.overlay => self.page = "NATIVE",
                keyboard::key::Named::F3 => self.page = "TYPE",
                keyboard::key::Named::Escape if self.overlay => return iced::exit(),
                keyboard::key::Named::Escape => {
                    self.util.leave();
                    self.focus = false;
                    self.page = "DASHBOARD";
                }
                keyboard::key::Named::Tab => {
                    return if modifiers.shift() {
                        operation::focus_previous()
                    } else {
                        operation::focus_next()
                    };
                }
                _ => {}
            },
            Msg::Key(_) => {}
        }
        #[cfg(windows)]
        if previous_page != self.page
            && [previous_page, self.page]
                .iter()
                .any(|p| matches!(*p, "NATIVE" | "HELP"))
        {
            let page = self.page;
            return win(move |id| {
                window::run(id, move |w| native::fields(w, page)).map(Msg::Native)
            });
        }
        Task::none()
    }
}

fn local_time() -> String {
    #[cfg(windows)]
    {
        let mut buffer = [0u16; 80];
        // SAFETY: null locale, time and pattern request the local defaults.
        // The output count is the capacity in UTF-16 units, including the terminator.
        let n = unsafe {
            windows_sys::Win32::Globalization::GetTimeFormatEx(
                std::ptr::null(),
                0,
                std::ptr::null(),
                std::ptr::null(),
                buffer.as_mut_ptr(),
                buffer.len() as i32,
            )
        };
        if n > 1 {
            return String::from_utf16_lossy(&buffer[..n as usize - 1]);
        }
    }
    "LOCAL".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backdrop_only_preserves_interactive_hud_and_capture_paths() {
        let (mut app, _) = App::new(false, 1280.);
        app.paced = true;
        app.page = "CHAT";
        assert!(!app.backdrop_only());
        app.shell.enabled = true;
        assert!(app.backdrop_only());
        app.page = "DASHBOARD";
        assert!(!app.backdrop_only());
        app.page = "MODULES";
        assert!(app.backdrop_only());
        app.overlay = true;
        assert!(!app.backdrop_only());
        app.overlay = false;
        app.hud.widget = 1;
        assert!(!app.backdrop_only());
        app.hud.widget = 0;
        app.hud.pose = Some(1.);
        assert!(!app.backdrop_only());
        app.hud.pose = None;
        app.capture_started = Some(Instant::now());
        assert!(!app.backdrop_only());
        app.shell.enabled = false;
    }

    #[test]
    fn accessible_title_reports_state_without_user_text() {
        let (mut app, _) = App::new(false, 1280.);
        let _ = app.update(Msg::Page("DASHBOARD"));
        let _ = app.update(Msg::Mode("CLOUD"));
        let _ = app.update(Msg::Focus);
        let _ = app.update(Msg::Input("private example".into()));
        let _ = app.update(Msg::Submit);
        let title = app.title();
        assert!(title.contains("CLOUD | Focus on | Local messages 1"));
        assert!(!title.contains("private example"));
    }

    #[test]
    fn map_drag_requires_press_and_zoom_is_bounded() {
        let (mut app, _) = App::new(false, 1280.);
        let _ = app.update(Msg::Pan(Point::new(10., 10.)));
        assert_eq!(app.pan, Point::ORIGIN);
        let _ = app.update(Msg::Grab(true));
        let _ = app.update(Msg::Pan(Point::new(1., 2.)));
        let _ = app.update(Msg::Pan(Point::new(4., 8.)));
        let _ = app.update(Msg::Grab(false));
        let _ = app.update(Msg::Pan(Point::new(90., 90.)));
        assert_eq!(app.pan, Point::new(3., 6.));
        for (y, limit) in [(1., 8.), (-1., 0.25)] {
            for _ in 0..40 {
                let _ = app.update(Msg::Zoom(mouse::ScrollDelta::Lines { x: 0., y }));
            }
            assert_eq!(app.zoom, limit);
        }
    }

    #[test]
    fn preview_is_local_and_preserves_unicode() {
        let (mut app, _) = App::new(false, 1280.);
        for line in ["   ", "বাংলা · 日本語", "second"] {
            let _ = app.update(Msg::Input(line.into()));
            let _ = app.update(Msg::Submit);
        }
        assert_eq!(app.history, ["বাংলা · 日本語", "second"]);
        assert!(app.input.is_empty());
    }

    #[test]
    fn switching_views_exits_focus() {
        let (mut app, _) = App::new(false, 900.);
        let _ = app.update(Msg::Focus);
        assert!(app.focus);
        let _ = app.update(Msg::Page("TYPE"));
        assert!(!app.focus);
        assert_eq!(app.page, "TYPE");
    }

    #[test]
    fn direct_launch_enables_shell_mode() {
        assert!(resolve_shell_mode(false, false, false));
        assert!(resolve_shell_mode(true, false, false));
        assert!(resolve_shell_mode(true, false, true));
        assert!(!resolve_shell_mode(false, true, false));
        assert!(!resolve_shell_mode(false, false, true));
    }

    #[test]
    fn dashboard_mic_opens_speech_to_text_in_shell_mode() {
        let (mut app, _) = App::new(false, 1280.);
        app.shell.enabled = true;
        app.modules.page = 0;
        let _ = app.update(Msg::OpenSpeech);
        assert_eq!(app.page, "MODULES");
        assert_eq!(app.modules.page, 1);
    }
}
