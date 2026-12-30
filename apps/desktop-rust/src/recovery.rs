use super::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use utility::{BACKS, COLORS, Prefs, VOICES};

const SETTINGS: &str = "jarvis-settings-storage";
const WORKSPACE: &str = "jarvis-workspace-storage";
const IP: &str = "jarvis_adb_ip";
const USER: &str = "jarvis_user_name";
const PORT: &str = "jarvis_adb_port";
const MODES: [&str; 3] = ["chat", "code", "cowork"];
const COMPUTE: [&str; 3] = ["local", "cloud", "adaptive"];
const THEMES: [&str; 4] = ["emerald", "sarvam-ai", "midnight-frost", "custom"];
const PANELS: [&str; 3] = [
    "isFileExplorerOpen",
    "isTerminalOpen",
    "isActivityPanelOpen",
];
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct CopyData {
    version: u32,
    storage: BTreeMap<String, String>,
    #[serde(
        default,
        rename = "windowState",
        skip_serializing_if = "Option::is_none"
    )]
    window: Option<Geometry>,
    #[serde(default)]
    native: Option<Prefs>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Geometry {
    x: Option<f64>,
    y: Option<f64>,
    width: f64,
    height: f64,
    #[serde(default)]
    is_maximized: bool,
}
fn dimension(value: f64, min: f64) -> f64 {
    if value.is_nan() {
        value
    } else {
        value.round().max(min)
    }
}
impl Geometry {
    fn bounds(&self) -> io::Result<shell::Bounds> {
        check(
            self.width.is_finite()
                && self.height.is_finite()
                && self.width <= 32768.
                && self.height <= 32768.,
        )?;
        let size = Size::new(
            dimension(self.width, 400.) as f32,
            dimension(self.height, 620.) as f32,
        );
        let position = self.x.zip(self.y).and_then(|(x, y)| {
            if !x.is_finite() || !y.is_finite() || x.abs() > 1e7 || y.abs() > 1e7 {
                return None;
            }
            let p = Point::new((x + 0.5).floor() as f32, (y + 0.5).floor() as f32);
            #[cfg(windows)]
            if !native::visible(p, size) {
                return None;
            }
            Some(p)
        });
        Ok(shell::Bounds {
            position,
            size,
            maximized: self.is_maximized,
        })
    }
}
pub fn bounds() -> Option<shell::Bounds> {
    SESSION.get()?.profile.data.window.as_ref()?.bounds().ok()
}
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid or unsupported profile")
}
fn check(ok: bool) -> io::Result<()> {
    if ok { Ok(()) } else { Err(invalid()) }
}
fn index(values: &[&str], s: &str) -> io::Result<usize> {
    values.iter().position(|x| *x == s).ok_or_else(invalid)
}
fn record(data: &CopyData, key: &str) -> io::Result<Value> {
    let Some(raw) = data.storage.get(key) else {
        return Ok(json!({"state":{},"version":0}));
    };
    let v: Value = serde_json::from_str(raw).map_err(|_| invalid())?;
    check(v["version"] == 0 && v["state"].is_object())?;
    Ok(v)
}
fn string<'a>(obj: &'a Value, key: &str, default: &'a str) -> io::Result<&'a str> {
    obj.get(key)
        .map_or(Ok(default), |s| s.as_str().ok_or_else(invalid))
}
fn flag(obj: &Value, key: &str, default: bool) -> io::Result<bool> {
    obj.get(key)
        .map_or(Ok(default), |v| v.as_bool().ok_or_else(invalid))
}
fn color(s: &str) -> io::Result<u32> {
    check(s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit()))?;
    u32::from_str_radix(&s[1..], 16).map_err(|_| invalid())
}
#[derive(Clone)]
struct Profile {
    data: CopyData,
    prefs: Prefs,
    mode: usize,
    hidden: [bool; 3],
    compute: usize,
    ip: String,
    port: String,
    model: String,
    reason: String,
    custom: Option<(u32, u32)>,
}
impl Profile {
    fn parse(data: CopyData) -> io::Result<Self> {
        check(
            data.version == 1
                && data
                    .storage
                    .keys()
                    .all(|s| [SETTINGS, WORKSPACE, IP, PORT, USER].contains(&s.as_str())),
        )?;
        if let Some(w) = &data.window {
            w.bounds()?;
        }
        let settings = record(&data, SETTINGS)?;
        let s = &settings["state"];
        let workspace = record(&data, WORKSPACE)?;
        let w = &workspace["state"];
        let mut p = data.native.clone().unwrap_or_default();
        if let Some(name) = data.storage.get(USER) {
            p.designation.clone_from(name)
        }
        check(Prefs::parse(&serde_json::to_string(&p)?).is_some())?;
        if let Some(list) = s.get("hiddenTabs") {
            let names = list.as_array().ok_or_else(invalid)?;
            check(names.iter().all(Value::is_string))?;
            for (i, name) in shell::TABS[3..9].iter().enumerate() {
                p.hidden[i] = names.iter().any(|v| v.as_str() == Some(*name))
            }
        }
        p.sounds = flag(s, "uiSoundEffects", true)?;
        p.voice = index(&VOICES, string(s, "voice", "Charon")?)?;
        if let Some(v) = s.get("temperature") {
            let x = v.as_f64().ok_or_else(invalid)?;
            check((0.0..=2.0).contains(&x))?;
            p.temperature = (x * 100.).round() as u8;
        }
        if let Some(v) = s.get("maxTokens") {
            let x = v.as_u64().ok_or_else(invalid)?;
            check((256..=8192).contains(&x))?;
            p.tokens = x as u16
        }
        let mut custom = None;
        if let Some(t) = s.get("theme") {
            check(t.is_object())?;
            let preset = index(&THEMES, string(t, "preset", "emerald")?)?;
            p.custom = preset == 3;
            if !p.custom {
                p.theme = preset
            }
            for k in [
                "secondaryColor",
                "surfaceColor",
                "borderAccent",
                "glowColor",
                "glowIntensity",
                "uiDensity",
                "fontFamily",
            ] {
                string(t, k, "")?;
            }
            flag(t, "particlesEnabled", true)?;
            flag(t, "hologramGrid", true)?;
            if let Some(v) = t.get("glassBlur") {
                check(v.as_f64().is_some_and(|v| (4.0..=32.0).contains(&v)))?;
            }
            let fg = color(string(t, "primaryColor", "#10b981")?)?;
            let bg = color(string(t, "bgColor", "#050505")?)?;
            if p.custom {
                if let Some(hex) = t.get("secondaryColor").and_then(Value::as_str)
                    && let Ok(rgb) = color(hex)
                {
                    p.secondary = Some(rgb);
                }
                custom = Some((fg, bg));
                p.accent = COLORS.iter().position(|v| *v == fg).unwrap_or(0);
                p.background = BACKS.iter().position(|v| *v == bg).unwrap_or(0)
            }
        }
        p.auto_start = flag(s, "autoStart", false)?;
        p.storage_path = string(s, "storagePath", "")?.to_owned();
        for key in ["alwaysOnTop", "thinkingEnabled"] {
            flag(s, key, false)?;
        }
        string(s, "localEndpoint", "")?;
        let model = string(s, "model", "Gemini 2.5 Pro")?.to_owned();
        let reason = string(s, "reasoningEffort", "medium")?.to_owned();
        index(&["none", "low", "medium", "high"], &reason)?;
        let compute = index(&COMPUTE, string(s, "computeMode", "adaptive")?)?;
        let mode = index(&MODES, string(w, "activeMode", "chat")?)?;
        check(w["projectPath"].is_null() || w["projectPath"].is_string())?;
        let mut hidden = [false; 3];
        for (i, key) in PANELS.iter().enumerate() {
            hidden[i] = !flag(w, key, true)?;
        }
        let ip = data.storage.get(IP).cloned().unwrap_or_default();
        let port = data
            .storage
            .get(PORT)
            .cloned()
            .unwrap_or_else(|| "5555".into());
        Ok(Self {
            data,
            prefs: p,
            mode,
            hidden,
            compute,
            ip,
            port,
            model,
            reason,
            custom,
        })
    }
    fn apply(&self, app: &mut App) {
        app.util.prefs = self.prefs.clone();
        app.util.female = self.prefs.voice >= 3;
        app.util.address.clone_from(&self.ip);
        app.util.port.clone_from(&self.port);
        app.chat.mode = self.mode;
        app.chat.hidden = self.hidden;
        app.mode = ["LOCAL", "CLOUD", "ADAPTIVE"][self.compute];
        app.model.clone_from(&self.model);
        app.reason.clone_from(&self.reason);
        app.custom_colors = self.custom;
    }
    fn merge(&self, app: &App) -> io::Result<CopyData> {
        let mut result = self.data.clone();
        if let Some(b) = app.shell.restore
            && let Some(pt) = b.position
        {
            result.window = Some(Geometry {
                x: Some(pt.x.into()),
                y: Some(pt.y.into()),
                width: b.size.width.into(),
                height: b.size.height.into(),
                is_maximized: b.maximized,
            });
        }
        let mut settings = record(&result, SETTINGS)?;
        let mut workspace = record(&result, WORKSPACE)?;
        let s = &mut settings["state"];
        let w = &mut workspace["state"];
        let mut p = app.util.prefs.clone();
        p.theme = app.shell.theme;
        let old = &self.prefs;
        if p.hidden != old.hidden {
            let mut list = s["hiddenTabs"].as_array().cloned().unwrap_or_default();
            for (i, name) in shell::TABS[3..9].iter().enumerate() {
                if p.hidden[i] != old.hidden[i] {
                    list.retain(|v| v != name);
                    if p.hidden[i] {
                        list.push(json!(name))
                    }
                }
            }
            s["hiddenTabs"] = json!(list);
        }
        if p.voice != old.voice {
            s["voice"] = json!(VOICES[p.voice])
        }
        if p.auto_start != old.auto_start {
            s["autoStart"] = json!(p.auto_start);
        }
        if p.sounds != old.sounds {
            s["uiSoundEffects"] = json!(p.sounds)
        }
        if p.tokens != old.tokens {
            s["maxTokens"] = json!(p.tokens)
        }
        if p.temperature != old.temperature {
            s["temperature"] = json!(f64::from(p.temperature) / 100.)
        }
        if p.theme != old.theme
            || p.custom != old.custom
            || p.secondary != old.secondary
            || p.accent != old.accent
            || p.background != old.background
        {
            let t = &mut s["theme"];
            if p.custom {
                t["preset"] = json!("custom");
                let (fg, bg) = app
                    .custom_colors
                    .unwrap_or((COLORS[p.accent], BACKS[p.background]));
                t["primaryColor"] = json!(format!("#{fg:06x}"));
                t["bgColor"] = json!(format!("#{bg:06x}"));
                if p.secondary != old.secondary || !old.custom {
                    t["secondaryColor"] = json!(format!("#{:06x}", app.secondary()));
                }
            } else {
                for (k, v) in serde_json::from_str::<Value>(include_str!("presets.json"))?
                    [THEMES[p.theme]]
                    .as_object()
                    .ok_or_else(invalid)?
                {
                    t[k] = v.clone()
                }
            }
        }
        if p.designation != old.designation {
            result.storage.insert(USER.into(), p.designation.clone());
        }
        if p != *old {
            result.native = Some(p)
        }
        if app.mode.to_ascii_lowercase() != COMPUTE[self.compute] {
            s["computeMode"] = json!(app.mode.to_ascii_lowercase())
        }
        if app.chat.mode != self.mode {
            w["activeMode"] = json!(MODES[app.chat.mode])
        }
        for (i, k) in PANELS.iter().enumerate() {
            if app.chat.hidden[i] != self.hidden[i] {
                w[*k] = json!(!app.chat.hidden[i])
            }
        }
        for (k, rec) in [(SETTINGS, settings), (WORKSPACE, workspace)] {
            if rec != record(&self.data, k)? {
                result
                    .storage
                    .insert(k.into(), serde_json::to_string(&rec)?);
            }
        }
        for (k, old, val) in [
            (IP, &self.ip, &app.util.address),
            (PORT, &self.port, &app.util.port),
        ] {
            if old != val {
                result.storage.insert(k.into(), val.clone());
            }
        }
        Ok(result)
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    profile_version: u32,
    copy: CopyData,
}
struct Session {
    path: PathBuf,
    initial: Vec<u8>,
    profile: Profile,
    pending: Mutex<Option<io::Result<CopyData>>>,
}
static SESSION: std::sync::OnceLock<Session> = std::sync::OnceLock::new();
fn read(path: &Path) -> io::Result<Vec<u8>> {
    use io::Read;
    let mut bytes = vec![];
    File::open(path)?.take(4_194_305).read_to_end(&mut bytes)?;
    check(bytes.len() <= 4_194_304)?;
    Ok(bytes)
}
fn save(path: &Path, bytes: &[u8], original: Option<&[u8]>) -> io::Result<()> {
    check(bytes.len() <= 4_194_304)?;
    let mut suffix = path.as_os_str().to_owned();
    suffix.push(".staging");
    let tmp = PathBuf::from(suffix);
    check(tmp != path)?;
    let mut file = File::create_new(&tmp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        if let Some(expected) = original {
            check(read(path)? == expected)?;
            std::fs::rename(&tmp, path)
        } else {
            std::fs::hard_link(&tmp, path)
        }
    })();
    if original.is_none() || result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}
fn load(path: &Path) -> io::Result<Session> {
    let initial = read(path)?;
    let wrapped: Envelope = serde_json::from_slice(&initial).map_err(|_| invalid())?;
    check(wrapped.profile_version == 1)?;
    Ok(Session {
        path: path.to_owned(),
        initial,
        profile: Profile::parse(wrapped.copy)?,
        pending: Mutex::new(None),
    })
}
fn encode(copy: CopyData) -> io::Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(&Envelope {
        profile_version: 1,
        copy,
    })?)
}
fn import(source: &Path, path: &Path) -> io::Result<()> {
    let copy: CopyData = serde_json::from_slice(&read(source)?).map_err(|_| invalid())?;
    let profile = Profile::parse(copy)?;
    if path.try_exists()? {
        return check(load(path)?.profile.data == profile.data);
    }
    save(path, &encode(profile.data)?, None)
}
pub fn start() -> io::Result<bool> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let get = |name: &str| -> io::Result<Option<PathBuf>> {
        let mut indexes = args.iter().enumerate().filter(|(_, v)| *v == name);
        let Some((i, _)) = indexes.next() else {
            return Ok(None);
        };
        check(indexes.next().is_none())?;
        let value = args.get(i + 1).ok_or_else(invalid)?;
        check(!value.is_empty() && !value.to_string_lossy().starts_with("--"))?;
        Ok(Some(value.into()))
    };
    let source = get("--import-copy")?;
    let export = get("--export-copy")?;
    let Some(path) = get("--profile")? else {
        check(source.is_none() && export.is_none())?;
        return Ok(false);
    };
    check(source.is_none() || export.is_none())?;
    if let Some(source) = source {
        import(&source, &path)?;
        return Ok(true);
    }
    let session = load(&path)?;
    if let Some(dest) = export {
        save(
            &dest,
            &serde_json::to_vec_pretty(&session.profile.data)?,
            None,
        )?;
        return Ok(true);
    }
    check(args.iter().any(|a| a == "--shell") && env::var_os("PROBE_OUT").is_none())?;
    SESSION.set(session).map_err(|_| invalid())?;
    Ok(false)
}
pub fn isolated() -> bool {
    SESSION.get().is_some()
}
pub fn restore(app: &mut App) {
    if let Some(s) = SESSION.get() {
        s.profile.apply(app)
    }
}
pub fn queue(app: &App) {
    if let Some(s) = SESSION.get() {
        *s.pending.lock().unwrap() = Some(s.profile.merge(app))
    }
}
pub fn finish() -> io::Result<()> {
    if let Some(s) = SESSION.get()
        && let Some(result) = s.pending.lock().unwrap().take()
    {
        let copy = result?;
        if copy != s.profile.data {
            Profile::parse(copy.clone())?;
            save(&s.path, &encode(copy)?, Some(&s.initial))?
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn populated() -> CopyData {
        let mut storage = BTreeMap::new();
        storage.insert(SETTINGS.into(),json!({"version":0,"state":{"temperature":1.75,"model":"test model","hiddenTabs":["Apps","future"],"theme":{"preset":"custom","primaryColor":"#deadde","bgColor":"#012345","futureTheme":34},"localEndpoint":"https://example.invalid","autoStart":true,"reasoningEffort":"high","maxTokens":4096,"voice":"Kore","computeMode":"cloud","uiSoundEffects":false,"future":42}}).to_string());
        storage.insert(WORKSPACE.into(),json!({"version":0,"state":{"activeMode":"code","projectPath":"X:/fixture/你好","isFileExplorerOpen":false,"isTerminalOpen":true,"isActivityPanelOpen":false}}).to_string());
        storage.insert(USER.into(), "Ada".into());
        storage.insert(IP.into(), "192.0.2.3".into());
        storage.insert(PORT.into(), "5557".into());
        CopyData {
            version: 1,
            storage,
            native: None,
            window: None,
        }
    }
    #[test]
    fn behavior_preferences_roundtrip_without_modifying_windows() {
        let profile = Profile::parse(populated()).unwrap();
        let (mut app, _) = App::new(false, 900.);
        profile.apply(&mut app);
        assert!(app.util.prefs.auto_start);
        let _ = app.utility_action(utility::Action::AutoStart(false));
        let imported = Profile::parse(profile.merge(&app).unwrap()).unwrap();
        assert!(!imported.prefs.auto_start);
    }
    #[test]
    fn secondary_roundtrip_preserves_imported_colors() {
        let profile = Profile::parse(populated()).unwrap();
        let (mut app, _) = App::new(false, 900.);
        profile.apply(&mut app);
        let _ = app.utility_action(crate::utility::Action::Secondary(9));
        let saved = profile.merge(&app).unwrap();
        let next = Profile::parse(saved).unwrap();
        assert_eq!(next.custom, Some((0xdeadde, 0x012345)));
        assert_eq!(next.prefs.secondary, Some(0xef4444));
    }
    #[test]
    fn roundtrip_and_changes() {
        let original = populated();
        let profile = Profile::parse(original.clone()).unwrap();
        let (mut app, _) = App::new(false, 900.);
        profile.apply(&mut app);
        assert!(profile.merge(&app).unwrap() == original);
        assert_eq!(app.mode, "CLOUD");
        assert_eq!(app.chat.hidden, [true, false, true]);
        assert_eq!(app.chat.mode, 1);
        assert_eq!(app.util.address, "192.0.2.3");
        assert_eq!(app.util.port, "5557");
        assert_eq!(app.model, "test model");
        assert_eq!(app.reason, "high");
        assert_eq!(app.util.prefs.designation, "Ada");
        assert_eq!(app.custom_colors, Some((0xdeadde, 0x012345)));
        assert_eq!(app.util.prefs.temperature, 175);
        assert_eq!(app.util.prefs.tokens, 4096);
        assert!(!app.util.prefs.sounds);
        app.mode = "LOCAL";
        app.chat.hidden[2] = false;
        app.chat.mode = 2;
        app.util.prefs.designation = "Grace".into();
        app.util.port = "6000".into();
        app.util.prefs.hidden[1] = false;
        app.util.prefs.hidden[0] = true;
        app.util.prefs.temperature = 10;
        app.util.prefs.tokens = 8192;
        app.util.prefs.voice = 1;
        app.util.prefs.custom = false;
        app.shell.theme = 1;
        app.util.prefs.sounds = true;
        let snapshot = profile.merge(&app).unwrap();
        let s = record(&snapshot, SETTINGS).unwrap();
        assert_eq!(s["state"]["future"], 42);
        assert_eq!(s["state"]["theme"]["futureTheme"], 34);
        assert_eq!(s["state"]["theme"]["preset"], "sarvam-ai");
        assert_eq!(s["state"]["theme"]["primaryColor"], "#e67e22");
        assert_eq!(s["state"]["hiddenTabs"], json!(["future", "TASK MANAGER"]));
        assert_eq!(s["state"]["computeMode"], "local");
        assert_eq!(s["state"]["autoStart"], true);
        assert_eq!(
            record(&snapshot, WORKSPACE).unwrap()["state"]["projectPath"],
            "X:/fixture/你好"
        );
        let next = Profile::parse(snapshot).unwrap();
        assert_eq!(next.mode, 2);
        assert_eq!(next.hidden, [true, false, false]);
        assert_eq!(next.prefs.theme, 1);
        assert_eq!(next.prefs.temperature, 10);
        assert_eq!(next.prefs.voice, 1);
        assert_eq!(next.prefs.tokens, 8192);
        assert_eq!(next.port, "6000");
        assert_eq!(next.prefs.designation, "Grace");
        assert!(next.prefs.sounds);
    }
    #[test]
    fn malformed_data_is_rejected_before_use() {
        for v in [
            json!({"version":1,"state":{}}),
            json!({"version":0,"state":null}),
            json!({"version":0,"state":{"temperature":-1}}),
            json!({"version":0,"state":{"hiddenTabs":[null]}}),
            json!({"version":0,"state":{"theme":{"primaryColor":"invalid"}}}),
            json!({"version":0,"state":{"maxTokens":9000}}),
        ] {
            let mut d = populated();
            d.storage.insert(SETTINGS.into(), v.to_string());
            assert!(Profile::parse(d).is_err())
        }
        for v in [
            json!({"activeMode":"new"}),
            json!({"projectPath":3}),
            json!({"isTerminalOpen":"yes"}),
        ] {
            let mut d = populated();
            d.storage
                .insert(WORKSPACE.into(), json!({"version":0,"state":v}).to_string());
            assert!(Profile::parse(d).is_err())
        }
        let mut d = populated();
        d.storage.insert("other".into(), "x".into());
        assert!(Profile::parse(d).is_err());
    }
    #[test]
    fn failed_and_repeated_imports_preserve_files() {
        let root = env::temp_dir().join(format!(
            "jarvis-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let input = root.join("in.json");
        let output = root.join("profile.json");
        let raw = serde_json::to_vec(&populated()).unwrap();
        std::fs::write(&input, &raw).unwrap();
        import(&input, &output).unwrap();
        let original = read(&output).unwrap();
        import(&input, &output).unwrap();
        assert_eq!(read(&input).unwrap(), raw);
        assert_eq!(read(&output).unwrap(), original);
        assert!(save(&output, b"overwritten", None).is_err());
        assert!(save(&output, b"overwritten", Some(b"stale")).is_err());
        std::fs::write(&input, b"{").unwrap();
        assert!(import(&input, &output).is_err());
        assert_eq!(read(&output).unwrap(), original);
        std::fs::remove_file(input).unwrap();
        std::fs::remove_file(output).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn window_geometry() {
        let bounds = Geometry {
            x: Some(-999999.),
            y: Some(-999999.),
            width: 395.,
            height: 680.5,
            is_maximized: true,
        }
        .bounds()
        .unwrap();
        assert_eq!(bounds.size, Size::new(400., 681.));
        assert!(bounds.maximized);
        #[cfg(windows)]
        assert!(bounds.position.is_none());
    }
}
