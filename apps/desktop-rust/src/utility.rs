use super::utility_rules as rules;
use super::*;
use keyboard::key::Named;
use serde::{Deserialize, Serialize};

pub const TASKS: [&str; 6] = [
    "Processes",
    "Performance",
    "Startup Apps",
    "Users",
    "Details",
    "Services",
];
pub const SECTIONS: [&str; 8] = [
    "General",
    "Appearance",
    "AI Parameters",
    "Behaviors",
    "API Keys",
    "Permissions",
    "Security",
    "About",
];
pub const ADB_COMMAND: &str = "adb tcpip 5555";
pub const VOICES: [&str; 5] = ["Charon", "Fenrir", "Puck", "Kore", "Aoede"];
// Keep legacy indices stable when adding Electron swatches.
pub const SWATCHES: [usize; 8] = [0, 2, 1, 8, 9, 5, 10, 11];
pub const SECONDARY: [u32; 3] = [0x06b6d4, 0x3498db, 0x64748b];
pub const COLORS: [u32; 13] = [
    0x10b981, 0x06b6d4, 0x38bdf8, 0xa78bfa, 0xf87171, 0xf59e0b, 0xf472b6, 0xe2e8f0, 0xa855f7,
    0xef4444, 0xec4899, 0xffffff, 0xe67e22,
];
pub const BACKS: [u32; 6] = [0x050505, 0x0a0a0f, 0x000000, 0x101e30, 0x030712, 0x0c0a09];
pub const GALLERY: [&str; 3] = ["Dawn over the ridge", "Blue hour", "Wormhole • offline QR"];
pub fn page(p: &str) -> bool {
    matches!(
        p,
        "SETTINGS" | "NOTES" | "GALLERY" | "Apps" | "TASK MANAGER" | "PHONE"
    )
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Prefs {
    pub theme: usize,
    pub custom: bool,
    pub accent: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary: Option<u32>,
    pub background: usize,
    pub glass: u8,
    pub hidden: [bool; 6],
    pub designation: String,
    pub voice: usize,
    pub temperature: u8,
    pub tokens: u16,
    pub sounds: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default)]
    pub storage_path: String,
}
const DEFAULT_GLASS: u8 = 40;

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: 0,
            custom: false,
            accent: 0,
            secondary: None,
            background: 0,
            glass: DEFAULT_GLASS,
            hidden: [false; 6],
            designation: String::new(),
            voice: 0,
            temperature: 70,
            tokens: 2048,
            sounds: true,
            auto_start: false,
            storage_path: String::new(),
        }
    }
}
impl Prefs {
    pub fn visible(&self, tab: &str) -> bool {
        !shell::TABS[3..9]
            .iter()
            .position(|&x| x == tab)
            .is_some_and(|i| self.hidden[i])
    }
    pub fn parse(data: &str) -> Option<Self> {
        let p: Self = serde_json::from_str(data).ok()?;
        (p.theme < 3
            && p.accent < COLORS.len()
            && p.secondary.is_none_or(|v| v <= 0xffffff)
            && p.background < BACKS.len()
            && p.voice < VOICES.len()
            && (30..=95).contains(&p.glass)
            && p.temperature <= 200
            && (256..=8192).contains(&p.tokens))
        .then_some(p)
    }
}
fn prefs_path() -> Option<std::path::PathBuf> {
    Some(shell::state_path()?.with_file_name("utility-v1.json"))
}
static PENDING: std::sync::Mutex<Option<Prefs>> = std::sync::Mutex::new(None);
pub fn persist() -> std::io::Result<()> {
    let (Some(path), Some(p)) = (prefs_path(), PENDING.lock().unwrap().take()) else {
        return Ok(());
    };
    std::fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec_pretty(&p)?)?;
    std::fs::rename(tmp, path)
}
#[derive(Default)]
pub struct State {
    pub prefs: Prefs,
    initial: Option<Prefs>,
    pub samples: bool,
    pub task: usize,
    pub section: usize,
    pub search: String,
    pub app_search: String,
    pub notes: Vec<(String, String)>,
    pub selected: Option<usize>,
    pub editing: bool,
    pub title: String,
    pub body: text_editor::Content,
    pub picture: Option<usize>,
    pub phone: bool,
    pub address: String,
    pub port: String,
    pub persona: text_editor::Content,
    pub notice: &'static str,
    pub pin: String,
    pub keys: [String; 9],
    pub female: bool,
}
#[derive(Clone, Debug)]
pub enum Action {
    Section(usize),
    Task(usize),
    Samples,
    Search(String),
    AppSearch(String),
    New,
    Edit,
    Select(usize),
    Save,
    Cancel,
    Delete,
    Title(String),
    Body(text_editor::Action),
    Picture(usize),
    Phone,
    Address(String),
    Port(String),
    CopyCommand,
    Notice(&'static str),
    Persona(text_editor::Action),
    Name(String),
    Gender(bool),
    Voice(usize),
    Tab(usize),
    Preset(usize),
    Accent(usize),
    Secondary(usize),
    Background(usize),
    Glass(u8),
    Temperature(u8),
    Tokens(u16),
    Sounds(bool),
    AutoStart(bool),
    Pin(String),
    Token(usize, String),
}
impl State {
    pub fn load(&mut self) {
        if let Some(path) = prefs_path() {
            match std::fs::read_to_string(path) {
                Ok(raw) => {
                    if let Some(p) = Prefs::parse(&raw) {
                        self.prefs = p
                    } else {
                        self.notice = "Unreadable preferences • saving disabled";
                        return;
                    }
                }
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    self.notice = "Preferences unavailable • saving disabled";
                    return;
                }
                _ => {}
            }
            self.initial = Some(self.prefs.clone());
        }
        self.female = self.prefs.voice >= 3;
        self.port = "5555".into();
    }
    pub fn queue_save(&mut self, theme: usize) {
        self.prefs.theme = theme;
        if self.initial.as_ref().is_some_and(|p| p != &self.prefs) {
            *PENDING.lock().unwrap() = Some(self.prefs.clone());
        }
    }
    pub fn leave(&mut self) {
        self.pin.clear();
        self.keys.iter_mut().for_each(String::clear);
        self.notice = "";
        self.picture = None;
    }
    pub fn status(&self, p: &str) -> String {
        let label = match p {
            "TASK MANAGER" => TASKS[self.task].to_owned(),
            "SETTINGS" => format!(
                "{} | hidden {}",
                SECTIONS[self.section],
                self.prefs.hidden.iter().filter(|v| **v).count()
            ),
            "NOTES" => format!(
                "{} | {} notes",
                if self.editing {
                    "Editor"
                } else if self.selected.is_some() {
                    "Selected"
                } else {
                    "Library"
                },
                self.notes.len()
            ),
            "GALLERY" => self
                .picture
                .map_or_else(|| "Vault".into(), |i| format!("Image {}", i + 1)),
            "PHONE" => if self.phone {
                "Device Uplink"
            } else {
                "Archive"
            }
            .into(),
            "Apps" => format!("{} found", self.apps().len()),
            _ => return String::new(),
        };
        format!(
            " | {label} | {}",
            if self.samples { "Samples" } else { "Offline" }
        )
    }
    pub fn apps(&self) -> Vec<String> {
        if !self.samples {
            return vec![];
        }
        (1..=48)
            .map(|i| {
                format!(
                    "{} {i:02}",
                    ["Studio", "Calendar", "Browser", "Archive"][i % 4]
                )
            })
            .filter(|x| rules::contains(x, &self.app_search))
            .collect()
    }
    pub fn shortcut(&self, p: &str, key: Named, back: bool) -> Option<Action> {
        use self::Action::*;
        let next = |i: usize, n: usize| (i + if back { n - 1 } else { 1 }) % n;
        Some(match (p, key) {
            ("SETTINGS", Named::F4) => Section(next(self.section, 8)),
            ("SETTINGS", Named::F7) if self.section == 1 => {
                let pos = SWATCHES
                    .iter()
                    .position(|&i| i == self.prefs.accent)
                    .unwrap_or(0);
                Accent(SWATCHES[next(pos, SWATCHES.len())])
            }
            ("SETTINGS", Named::F7) if self.section == 0 => Tab(0),
            ("TASK MANAGER", Named::F4) => Task(next(self.task, 6)),
            ("TASK MANAGER" | "Apps" | "GALLERY", Named::F7) => Samples,
            ("PHONE", Named::F4) => Phone,
            ("PHONE", Named::Escape) if self.phone => Phone,
            ("NOTES", Named::F4) if !self.editing => New,
            ("NOTES", Named::F7) if self.editing => Save,
            ("NOTES", Named::Escape) if self.editing || self.selected.is_some() => Cancel,
            ("NOTES", Named::Enter) if !self.editing && self.selected.is_some() => Edit,
            ("NOTES", Named::ArrowDown | Named::ArrowUp)
                if !self.editing && !self.notes.is_empty() =>
            {
                Select(match self.selected {
                    None => 0,
                    Some(i) => {
                        (i + if key == Named::ArrowUp {
                            self.notes.len() - 1
                        } else {
                            1
                        }) % self.notes.len()
                    }
                })
            }
            ("GALLERY", Named::Escape) if self.picture.is_some() => Cancel,
            ("GALLERY", Named::ArrowRight | Named::ArrowLeft | Named::Enter) if self.samples => {
                Picture(
                    self.picture
                        .map_or(0, |i| (i + if key == Named::ArrowLeft { 2 } else { 1 }) % 3),
                )
            }
            _ => return None,
        })
    }
}
impl App {
    pub fn secondary(&self) -> u32 {
        let preset = SECONDARY[self.shell.theme];
        if self.util.prefs.custom {
            self.util.prefs.secondary.unwrap_or(preset)
        } else {
            preset
        }
    }
    pub fn palette(&self) -> (&'static str, Color, Color) {
        let p = &self.util.prefs;
        if p.custom {
            (
                "Custom",
                color(self.custom_colors.map_or(COLORS[p.accent], |v| v.0)),
                color(self.custom_colors.map_or(BACKS[p.background], |v| v.1)),
            )
        } else {
            shell::THEMES[self.shell.theme]
        }
    }
    pub fn utility_action(&mut self, a: Action) -> iced::Task<Msg> {
        use self::Action::*;
        let s = &mut self.util;
        if !s.prefs.custom && matches!(a, Accent(_) | Secondary(_) | Background(_)) {
            let theme = self.shell.theme;
            s.prefs.accent = [0, 12, 7][theme];
            s.prefs.background = theme;
            s.prefs.secondary = Some(SECONDARY[theme]);
            self.custom_colors = None;
            s.prefs.custom = true;
        }
        s.notice = "";
        match a {
            Section(i) => {
                s.leave();
                s.section = i;
                return operation::snap_to("utility-scroll", scrollable::RelativeOffset::START)
                    .chain(operation::snap_to(
                        "settings-strip",
                        scrollable::RelativeOffset {
                            x: i as f32 / (SECTIONS.len() - 1) as f32,
                            y: 0.,
                        },
                    ));
            }
            Task(i) => {
                s.task = i;
                s.search.clear();
                return operation::snap_to("utility-scroll", scrollable::RelativeOffset::START);
            }
            Samples => {
                s.samples = !s.samples;
                s.picture = None;
                s.app_search.clear();
                s.search.clear();
            }
            Search(v) => s.search = v,
            AppSearch(v) => s.app_search = v,
            New | Edit => {
                if matches!(a, New) {
                    s.selected = None;
                }
                let (t, b) = s.selected.map(|i| s.notes[i].clone()).unwrap_or_default();
                s.title = t;
                s.body = text_editor::Content::with_text(&b);
                s.editing = true;
                return operation::focus("note-title");
            }
            Select(i) => {
                s.selected = Some(i);
                s.editing = false
            }
            Title(v) => s.title = v,
            Body(edit) => s.body.perform(edit),
            Save => {
                let b = s.body.text();
                if !rules::valid(&s.title, &b) {
                    s.notice = "Enter a title and content";
                    return iced::Task::none();
                }
                if let Some(i) = s.selected {
                    s.notes.remove(i);
                }
                s.notes.insert(0, (std::mem::take(&mut s.title), b));
                s.selected = Some(0);
                s.editing = false;
            }
            Delete => {
                if let Some(i) = s.selected.take() {
                    s.notes.remove(i);
                    s.editing = false;
                }
            }
            Cancel => {
                s.picture = None;
                if s.editing {
                    s.editing = false
                } else {
                    s.selected = None
                }
            }
            Picture(i) => s.picture = Some(i),
            Phone => {
                s.phone = !s.phone;
                if s.phone {
                    return operation::focus("phone-ip");
                }
            }
            Address(v) => s.address = v,
            Port(v) => s.port = v.chars().filter(char::is_ascii_digit).take(5).collect(),
            CopyCommand => return iced::clipboard::write(ADB_COMMAND.to_owned()),
            Notice(v) => s.notice = v,
            Persona(edit) => {
                let old = s.persona.text();
                s.persona.perform(edit);
                if rules::count(&s.persona.text()) > 150 {
                    s.persona = text_editor::Content::with_text(&old);
                    s.notice = "150 word limit"
                }
            }
            Name(v) => s.prefs.designation = v,
            Gender(v) => s.female = v,
            Voice(i) => s.prefs.voice = i,
            Tab(i) => s.prefs.hidden[i] ^= true,
            Preset(i) => {
                self.shell.theme = i;
                s.prefs.custom = false;
                s.prefs.secondary = None;
                s.prefs.glass = DEFAULT_GLASS;
            }
            Secondary(i) => s.prefs.secondary = Some(COLORS[i]),
            Accent(i) => {
                s.prefs.accent = i;
                if let Some(v) = &mut self.custom_colors {
                    v.0 = COLORS[i]
                }
            }
            Background(i) => {
                s.prefs.background = i;
                if let Some(v) = &mut self.custom_colors {
                    v.1 = BACKS[i]
                }
            }
            Glass(v) => s.prefs.glass = v,
            Temperature(v) => s.prefs.temperature = v,
            Tokens(v) => s.prefs.tokens = v,
            AutoStart(v) => s.prefs.auto_start = v,
            Sounds(v) => s.prefs.sounds = v,
            Pin(v) => s.pin = v.chars().filter(char::is_ascii_digit).take(4).collect(),
            Token(i, v) => s.keys[i] = v,
        }
        iced::Task::none()
    }
}
pub fn color(c: u32) -> Color {
    Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        let (mut app, _) = App::new(false, 900.);
        app.shell.enabled = true;
        app
    }
    #[test]
    fn secondary_preserves_preset_and_legacy_colors() {
        let mut a = app();
        let legacy = serde_json::to_value(&a.util.prefs).unwrap();
        assert!(legacy.get("secondary").is_none());
        assert!(Prefs::parse(&legacy.to_string()).is_some());
        for i in 0..3 {
            let _ = a.utility_action(Action::Preset(i));
            let (_, fg, bg) = a.palette();
            let _ = a.utility_action(Action::Secondary(2));
            assert_eq!(a.palette(), ("Custom", fg, bg));
            assert_eq!(a.secondary(), COLORS[2]);
            let saved = serde_json::to_string(&a.util.prefs).unwrap();
            assert_eq!(Prefs::parse(&saved), Some(a.util.prefs.clone()));
        }
        let mut invalid = legacy;
        invalid["secondary"] = serde_json::json!(0x1000000);
        assert!(Prefs::parse(&invalid.to_string()).is_none());
    }

    #[test]
    fn preferences_validate_and_exclude_session_fields() {
        let mut a = app();
        for action in [
            Action::Name("Demo".into()),
            Action::Pin("1234".into()),
            Action::Token(8, "unpersisted".into()),
            Action::Accent(4),
            Action::Tab(0),
        ] {
            let _ = a.utility_action(action);
        }
        let data = serde_json::to_string(&a.util.prefs).unwrap();
        assert!(!data.contains("1234") && !data.contains("unpersisted"));
        assert_eq!(Prefs::parse(&data), Some(a.util.prefs.clone()));
        assert!(Prefs::parse("{}").is_none());
        a.util.prefs.accent = 99;
        assert!(Prefs::parse(&serde_json::to_string(&a.util.prefs).unwrap()).is_none());
    }
    #[test]
    fn notes_reject_blank_edit_in_place_and_cancel() {
        let mut a = app();
        let _ = a.utility_action(Action::New);
        let _ = a.utility_action(Action::Save);
        assert!(a.util.editing);
        let _ = a.utility_action(Action::Title("বাংলা".into()));
        a.util.body = text_editor::Content::with_text("第一行\nsecond");
        let _ = a.utility_action(Action::Save);
        assert_eq!(a.util.notes.len(), 1);
        let _ = a.utility_action(Action::Edit);
        let _ = a.utility_action(Action::Title("discard".into()));
        let _ = a.utility_action(Action::Cancel);
        assert_eq!(a.util.notes[0].0, "বাংলা");
        let _ = a.utility_action(Action::Edit);
        let _ = a.utility_action(Action::Title("keep".into()));
        let _ = a.utility_action(Action::Save);
        assert_eq!(a.util.notes.len(), 1);
        assert_eq!(a.util.notes[0].0, "keep");
        assert!(a.util.notes[0].1.starts_with("第一行"));
        let _ = a.utility_action(Action::Delete);
        assert!(a.util.notes.is_empty());
    }
    #[test]
    fn navigation_skips_hidden_and_preserves_settings() {
        let mut a = app();
        a.util.prefs.hidden = [true; 6];
        let _ = a.shell_action(shell::Action::Step(false));
        assert_eq!(a.page, "SETTINGS");
        let _ = a.shell_action(shell::Action::Step(true));
        assert_eq!(a.page, "DASHBOARD");
    }
    #[test]
    fn samples_and_keyboard() {
        let mut a = app();
        assert!(a.util.apps().is_empty());
        let _ = a.utility_action(Action::Samples);
        assert_eq!(a.util.apps().len(), 48);
        let _ = a.utility_action(Action::AppSearch("STUDIO".into()));
        assert_eq!(a.util.apps().len(), 12);
        for key in [Named::Enter, Named::ArrowLeft] {
            let _ = a.utility_action(a.util.shortcut("GALLERY", key, false).unwrap());
        }
        assert_eq!(a.util.picture, Some(2));
        let _ = a.utility_action(Action::Cancel);
        assert_eq!(a.util.picture, None);
        assert_eq!(rules::count(&"word ".repeat(150)), 150);
        assert_eq!(rules::count("a\u{feff}b\u{85}c"), 2);
    }
}
