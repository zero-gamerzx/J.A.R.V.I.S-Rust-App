use super::beat::beat as heartbeat;
use iced::Point;
pub const STATES: [&str; 11] = [
    "IDLE",
    "LISTENING",
    "THINKING",
    "SPEAKING",
    "WEB_SEARCH",
    "DEEP_RESEARCH",
    "CODING",
    "VISION_SCAN",
    "MEMORY_SYNC",
    "EXECUTING_TOOL",
    "ALERT",
];
const COLORS: [u32; 11] = [
    0x67e8f9, 0x00f0ff, 0xfbbf24, 0xe0f2fe, 0x38bdf8, 0x818cf8, 0x4ade80, 0xf472b6, 0x2dd4bf,
    0xc084fc, 0xfb7185,
];
const SPEED: [f32; 11] = [0.25, 0.6, 2.4, 0.9, 1.15, 1.5, 0.7, 0.4, 1.3, 2.8, 2.2];
const ALPHA: [f32; 11] = [
    0.22, 0.5, 0.65, 0.55, 0.62, 0.55, 0.48, 0.38, 0.52, 0.65, 0.45,
];

fn normalize(raw: &str) -> Option<usize> {
    let key = raw.trim().to_uppercase();
    match key.as_str() {
        "LISTEN" | "HEARING" | "HEAR" | "WAKE" | "WAKE_WORD" | "WAKE_WORD_DETECTED" => Some(1),
        "THINK" | "PROCESSING" | "REASONING" | "REASON" | "TRANSCRIBING" | "TRANSCRIBE"
        | "COMPRESSING" | "COMPRESS" => Some(2),
        "SPEAK" | "TALKING" | "TALK" => Some(3),
        "SEARCH" | "WEB" | "BROWSE" => Some(4),
        "RESEARCH" | "DEEP" => Some(5),
        "CODE" | "CODING_TOOL" => Some(6),
        "VISION" | "SCAN" | "CAMERA" => Some(7),
        "MEMORY" | "SYNC" | "RECALL" => Some(8),
        "TOOL" | "EXECUTE" | "EXECUTING" => Some(9),
        "ERROR" | "WARN" | "WARNING" | "CRITICAL" => Some(10),
        "STANDBY" | "DEFAULT" => Some(0),
        _ => STATES.iter().position(|&s| s == key),
    }
}

fn detail(raw: &str) -> Option<usize> {
    if let Some(state) = normalize(raw) {
        return Some(state);
    }
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    let mut item = &value;
    loop {
        if let Some(name) = item.as_str() {
            return normalize(name);
        }
        item = [
            "state",
            "voiceState",
            "status",
            "value",
            "name",
            "mode",
            "payload",
            "detail",
        ]
        .iter()
        .find_map(|&key| item.get(key).filter(|v| !v.is_null()))?;
    }
}
fn classify(tool: &str) -> usize {
    let tool = tool.trim().to_lowercase();
    if let Some(i) = STATES.iter().position(|s| s.eq_ignore_ascii_case(&tool)) {
        return i;
    }
    for (i, pattern) in [
        (
            5,
            r"^(gpt_researcher|delegate_task|deep_investigate|data_analyzer)|(?:^|[^a-z0-9])(deep_research|researcher?|delegate_task|delegate|investigate|investigation|analyzer?|analysis)(?:[^a-z0-9]|$)",
        ),
        (
            7,
            r"^(camera|mediapipe|deepface|vision|agent_s3|windows_mcp_snapshot|lidar)|(?:^|[^a-z0-9])(camera|mediapipe|deepface|vision|lidar|face_mesh|depth_scan)(?:[^a-z0-9]|$)",
        ),
        (
            8,
            r"^(memory|state_db|session|sqlite|savecorememory|retrievecorememory|savecore|retrievecore|vector_store)|(?:^|[^a-z0-9])(memory|state_db|sqlite|savecore|retrievecore|recall|checkpoint|vector_store|vectordb)(?:[^a-z0-9]|$)",
        ),
        (
            4,
            r"^(crawl4ai|browser_use|/search|google|web_scrape)|(?:^|[^a-z0-9])(search|browse|browser|crawl|crawler|scrape|scraper|google|web)(?:[^a-z0-9]|$)",
        ),
        (
            6,
            r"^(markitdown|code_|terminal_|shell_|bash_|file_edit)|(?:^|[^a-z0-9])(markitdown|code|coding|terminal|bash|shell|editor|edit|interpreter|exec_py)(?:[^a-z0-9]|$)",
        ),
    ] {
        if regex::Regex::new(pattern)
            .expect("static tool expression")
            .is_match(&tool)
        {
            return i;
        }
    }
    9
}
fn resolve(explicit: &str, tool: &str, voice: &str, flags: &str) -> usize {
    if let Some(s) = detail(explicit) {
        return s;
    }
    let realtime = detail(voice).unwrap_or(0);
    let flag = |name| flags.split(',').any(|s| s.trim() == name);
    if flag("error") || realtime == 10 {
        return 10;
    }
    let active = (!tool.trim().is_empty()).then(|| classify(tool));
    if flag("video") || realtime == 7 || active == Some(7) {
        return 7;
    }
    if flag("speaking") || realtime == 3 {
        return 3;
    }
    if let Some(s) = active {
        return s;
    }
    if realtime >= 4 {
        return realtime;
    }
    if flag("thinking") || realtime == 2 {
        return 2;
    }
    if flag("listening") || realtime == 1 {
        return 1;
    }
    0
}
fn audio(state: usize, t: f32, level: f32) -> [f32; 3] {
    let v = if level.is_finite() {
        level.clamp(0., 1.)
    } else {
        0.
    };
    let [b, m, h] = [v * 0.95, v * 0.85, v * 0.75];
    let avg = (b + m + h) / 3.;
    match state {
        3 if avg < 0.03 => {
            let syllable = ((t * 7.2).sin() * 0.65 + (t * 11.7).sin() * 0.35)
                .max(0.)
                .powf(1.4);
            let c = 0.45 + 0.55 * (t * 2.1 + 0.5).sin().max(0.);
            [
                0.22 + syllable * c * 0.65,
                0.18 + (t * 9.5).sin().abs() * c * 0.58,
                0.14 + (t * 14.3).cos().abs() * c * 0.52,
            ]
        }
        1 if avg < 0.02 => {
            let p = ((t * 3.8).sin() * 0.5 + (t * 6.3).sin() * 0.3).max(0.);
            [0.1 + p * 0.32, 0.08 + p * 0.28, 0.05 + p * 0.2]
        }
        1 => [(b * 2.2).min(1.), (m * 2.2).min(1.), (h * 2.).min(1.)],
        _ => [b, m, h],
    }
}

pub struct Hud {
    pub state: usize,
    pub widget: usize,
    pub layer: u8,
    weights: [f32; 11],
    bands: [f32; 3],
    age: f32,
    spin: f32,
    rotation: [f32; 3],
    pub dragging: bool,
    pub last: Option<Point>,
    target: Point,
    orbit: Point,
    pub pose: Option<f32>,
    level: f32,
}
impl Hud {
    pub fn new() -> Self {
        let get = |k| std::env::var(k).unwrap_or_default();
        let state = resolve(
            &get("HUD_STATE"),
            &get("HUD_TOOL"),
            &get("HUD_VOICE"),
            &get("HUD_FLAGS"),
        );
        let mut weights = [0.; 11];
        weights[state] = 1.;
        Self {
            state,
            widget: get("HUD_WIDGET").parse::<usize>().unwrap_or(0).min(9),
            layer: get("HUD_LAYER").parse().unwrap_or(0),
            weights,
            bands: [0.; 3],
            age: 1.,
            spin: 0.,
            rotation: [0.; 3],
            dragging: false,
            last: None,
            target: Point::ORIGIN,
            orbit: Point::ORIGIN,
            pose: get("HUD_POSE")
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite()),
            level: get("HUD_AUDIO").parse().unwrap_or(0.),
        }
    }
    pub fn cycle(&mut self, reverse: bool) {
        self.state = (self.state + if reverse { 10 } else { 1 }) % 11;
        self.age = 0.;
    }
    pub fn drag(&mut self, p: Point) {
        if self.dragging
            && let Some(prev) = self.last.replace(p)
        {
            self.target.x = (self.target.x + (p.y - prev.y) * 0.008).clamp(-1.05, 1.05);
            self.target.y += (p.x - prev.x) * 0.008;
        }
    }
    pub fn step(&mut self, dt: f32, t: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.05)
        } else {
            0.
        };
        self.age += dt;
        self.orbit = self.orbit + (self.target - self.orbit) * 0.15;
        for (i, w) in self.weights.iter_mut().enumerate() {
            *w += (f32::from(i == self.state) - *w) * (1. - (-6.2 * dt).exp());
        }
        self.spin += dt * self.dot(SPEED);
        let (step, blend) = if let Some(pose) = self.pose {
            self.rotation = [0.; 3];
            (pose, 1.)
        } else {
            (dt, 1. - (-6.2 * dt).exp())
        };
        let t = self.pose.unwrap_or(t);
        let bass = if self.pose.is_some() {
            audio(self.state, t, self.level)[0]
        } else {
            self.bands[0]
        };
        let [x, y, z] = &mut self.rotation;
        let (speed, pitch, roll) = match self.state {
            1 | 7 => (0.18, Some(0.08), Some(0.)),
            4 => (0.38, Some(0.18), Some(-0.38)),
            8 => (0.32, Some(0.58), Some((t * 0.6).sin() * 0.12)),
            6 => (0.34, Some(0.42), Some(0.18)),
            2 => {
                *x += step * 0.32;
                *z += step * 0.24;
                (0.72, None, None)
            }
            3 => {
                *z += step * 0.08;
                (0.28 + bass * 0.65, Some((t * 1.8).sin() * 0.15), None)
            }
            9 => {
                *z += step * 0.45;
                (0.95, None, None)
            }
            10 => (0.55, Some((t * 9.).sin() * 0.06), None),
            _ => {
                *z += step * 0.04;
                (0.15, Some((t * 0.4).sin() * 0.08), None)
            }
        };
        *y += speed * step;
        if let Some(v) = pitch {
            *x += (v - *x) * blend;
        }
        if let Some(v) = roll {
            *z += (v - *z) * blend;
        }
        for (x, y) in self.bands.iter_mut().zip(audio(self.state, t, self.level)) {
            *x += (y - *x) * (1. - (-14. * dt).exp());
        }
    }
    fn dot(&self, a: [f32; 11]) -> f32 {
        self.weights.iter().zip(a).map(|(x, y)| x * y).sum()
    }
    pub fn params(&self, t: f32) -> [f32; 28] {
        let mut data = [0.; 28];
        data[..11].copy_from_slice(&self.weights);
        let beat = heartbeat(t as f64) as f32;
        data[11] = beat;
        for (i, shift) in [16, 8, 0].into_iter().enumerate() {
            data[12 + i] = self.dot(COLORS.map(|c| ((c >> shift) & 255u32) as f32 / 255.));
        }
        data[15] = self.dot(ALPHA) + self.weights[10] * beat * 0.45;
        let bands = if self.pose.is_some() {
            audio(self.state, t, self.level)
        } else {
            self.bands
        };
        data[16..19].copy_from_slice(&bands);
        data[19] = if self.pose.is_some() {
            t * self.dot(SPEED)
        } else {
            self.spin
        };
        data[24..27].copy_from_slice(&self.rotation);
        data[20..24].copy_from_slice(&[
            self.orbit.x,
            self.orbit.y,
            (self.age / 0.45).min(1.),
            self.layer as f32,
        ]);
        data
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priorities() {
        // JavaScript's non-Unicode word class only includes ASCII letters, numbers and underscore.
        assert_eq!(classify("ésearch"), 4);
        assert_eq!(classify("xsearch"), 9);
        assert_eq!(
            resolve(
                r#"{"detail":{"state":"think"}}"#,
                "camera",
                "alert",
                "error"
            ),
            2
        );
        assert_eq!(resolve("", "camera", "speaking", "error"), 10);
        assert_eq!(resolve("", "camera", "speaking", ""), 7);
        for (tool, i) in [
            ("gpt_researcher", 5),
            ("web_search", 4),
            ("terminal_exec", 6),
            ("sqlite_read", 8),
            ("other", 9),
        ] {
            assert_eq!(resolve("", tool, "listening", "thinking"), i);
        }
        for bits in 0..8 {
            let flags = ["listening", "thinking", "speaking"]
                .iter()
                .enumerate()
                .filter_map(|(i, &name)| (bits & (1 << i) != 0).then_some(name))
                .collect::<Vec<_>>()
                .join(",");
            assert_eq!(
                resolve("", "", "", &flags),
                if bits >= 4 {
                    3
                } else if bits >= 2 {
                    2
                } else {
                    bits
                }
            );
        }
    }
    #[test]
    fn lifecycle() {
        let mut h = Hud::new();
        for i in 0..100 {
            h.cycle(i % 3 == 0);
            assert_eq!(h.params(0.)[22], 0.);
            for _ in 0..120 {
                h.step(0.016, 1.);
                assert!((h.weights.iter().sum::<f32>() - 1.).abs() < 0.00001);
            }
            assert!(h.weights[h.state] > 0.999);
            assert_eq!(h.params(0.)[22], 1.);
            assert!((h.dot(SPEED) - SPEED[h.state]).abs() < 0.001);
            assert!((h.dot(ALPHA) - ALPHA[h.state]).abs() < 0.001);
        }
    }
    #[test]
    fn bounds() {
        let mut h = Hud::new();
        h.cycle(false);
        for dt in [f32::NAN, -2., f32::INFINITY] {
            h.step(dt, 0.);
        }
        assert_eq!(h.weights[0], 1.);
        h.step(1., 0.);
        assert!((h.weights[0] - (-0.31f32).exp()).abs() < 0.0001);
        h.dragging = true;
        h.drag(Point::ORIGIN);
        h.drag(Point::new(0., 999.));
        for _ in 0..60 {
            h.step(0.016, 1.);
        }
        assert!((h.orbit.x - 1.05).abs() < 0.001);
    }
    #[test]
    fn decay_and_retrigger() {
        let mut h = Hud::new();
        h.level = 1.;
        h.step(0.01, 0.01);
        assert!((h.bands[0] - 0.95 * (1. - (-0.14f32).exp())).abs() < 0.00001);
        h.cycle(false);
        for _ in 0..5 {
            h.step(0.045, 1.);
        }
        assert!((h.params(1.)[22] - 0.5).abs() < 0.00001);
        h.cycle(false);
        assert_eq!(h.params(1.)[22], 0.);
        for _ in 0..10 {
            h.step(0.05, 1.);
        }
        assert_eq!(h.params(1.)[22], 1.);
    }
    #[test]
    fn bands_and_pulse() {
        assert_eq!(audio(0, 0., 2.), [0.95, 0.85, 0.75]);
        for l in [-1., f32::NAN] {
            assert_eq!(audio(0, 0., l), [0.; 3]);
        }
        assert!(audio(1, 0., 0.)[0] > 0.);
        assert!(audio(3, 0., 0.)[0] > 0.);
        assert!(audio(1, 0., 0.2)[0] > 0.4);
        assert!(heartbeat(0.12 / 1.18) > 0.99);
        assert!(heartbeat(0.3 / 1.18) > 0.67);
        for (i, name) in STATES.iter().enumerate() {
            assert_eq!(normalize(name), Some(i));
        }
        assert_eq!(normalize(" wake_word "), Some(1));
    }
}
