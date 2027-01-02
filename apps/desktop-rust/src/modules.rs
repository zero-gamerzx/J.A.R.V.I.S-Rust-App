use self::Action as A;
use super::*;
use Msg::Module as send;
use iced::widget::{column, row};
use module_data::*;
use text_editor::Content;
use utilities_view::{caption, editor_style, nav_icon, panel, title};
use utility_rules::{count, doc_match, js_chars};

const NAMES: [&str; 4] = [
    "Text-to-Speech",
    "Speech-to-Text",
    "Translator",
    "Digital Documentation",
];
const TITLES: [&str; 4] = [
    "Text-to-Speech Engine",
    "Speech-to-Text Transcription Engine",
    "Universal AI Translator",
    "Digital Technical Documentation",
];
const DESCRIPTIONS: [&str; 4] = [
    "Vocal Synthesis Engine",
    "Microphone Dictation Stream",
    "Multi-Language AI Matrix",
    "System Manuals & Scratchpad",
];
#[derive(Debug, Clone)]
pub enum Action {
    Page(usize),
    Edit(text_editor::Action),
    Clear,
    Copy,
    Preset(usize),
    Choice(usize, &'static str),
    Adjust(usize, u8),
    Continuous,
    Swap,
    Notes,
    Search(String),
    Doc(usize),
    Focus,
    Speak(bool),
    Listen,
    Pause,
    Stop,
    Audio(u64, speech::Event),
    Translate,
    Translated(u64, local_model::Reply),
    Download,
    MicHelp,
    Cancel,
    Scroll(bool),
}
pub struct State {
    pub page: usize,
    speech: Content,
    source: Content,
    output: String,
    notes: Content,
    choices: [&'static str; 4],
    levels: [u8; 3],
    continuous: bool,
    editing: bool,
    doc: usize,
    query: String,
    notice: &'static str,
    preset: usize,
    translation: Option<u64>,
    transcript: String,
    session: Option<speech::Session>,
    serial: u64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            page: 0,
            speech: Content::with_text(DEFAULTS[0]),
            source: Content::with_text(DEFAULTS[1]),
            output: DEFAULTS[2].into(),
            notes: Content::with_text(DEFAULTS[3]),
            choices: [VOICE_LABELS[0], DIALECTS[0], LANGS[0], LANGS[1]],
            levels: [10, 10, 20],
            continuous: true,
            editing: false,
            doc: 0,
            query: String::new(),
            notice: "",
            preset: 0,
            translation: None,
            transcript: String::new(),
            serial: 0,
            session: None,
        }
    }
}
impl State {
    fn matches(&self, i: usize) -> bool {
        let (t, s, b) = DOCS[i];
        doc_match(t, s, b, &self.query)
    }
    fn copy_text(&self) -> String {
        match self.page {
            0 => self.speech.text(),
            1 => self.transcript.clone(),
            2 => self.output.clone(),
            3 if self.editing => self.notes.text(),
            3 => DOCS[self.doc].2.to_owned(),
            _ => String::new(),
        }
    }
    pub fn status(&self) -> String {
        let detail = match self.page {
            0 => format!("{} chars", js_chars(&self.speech.text())),
            1 => format!("continuous {}", self.continuous),
            2 => format!(
                "{} to {} | {} chars | {}",
                self.choices[2],
                self.choices[3],
                js_chars(&self.source.text()),
                if self.translation.is_some() {
                    "Translating locally".into()
                } else {
                    format!("Output {} chars", js_chars(&self.output))
                }
            ),
            _ => format!(
                "{} results | section {} | editing {}",
                (0..4).filter(|i| self.matches(*i)).count(),
                self.doc + 1,
                self.editing
            ),
        };
        format!(" | {} | {} | {}", NAMES[self.page], detail, self.notice)
    }
    pub fn shortcut(&self, k: keyboard::key::Named) -> Option<A> {
        use keyboard::key::Named::*;
        Some(match k {
            PageDown | PageUp => A::Scroll(k == PageDown),
            F4 => A::Page((self.page + 1) % 4),
            F7 => match self.page {
                0 => A::Preset(self.preset),
                1 => A::Continuous,
                2 => A::Swap,
                _ => A::Notes,
            },
            F9 if self.page != 1 => A::Focus,
            F5 if self.page == 3 => A::Doc((self.doc + 1) % 4),
            F5 if self.session.is_some() => A::Stop,
            F5 if self.page == 0 => A::Speak(false),
            F5 if self.page == 2 => A::Translate,
            F5 => A::MicHelp,
            Escape if self.session.is_some() => A::Stop,
            Escape if self.editing || !self.notice.is_empty() || !self.query.is_empty() => {
                A::Cancel
            }
            _ => return None,
        })
    }
    pub fn stop(&mut self) {
        self.session = None;
        self.notice = "";
    }
    fn audio(&mut self, listen: bool, output: bool) -> Task<Msg> {
        if self.session.is_some() {
            return Task::none();
        }
        let text = if listen {
            String::new()
        } else if self.page == 0 {
            self.speech.text()
        } else if output {
            self.output.clone()
        } else {
            self.source.text()
        };
        if !listen && text.trim().is_empty() {
            self.notice = "Enter text first";
            return Task::none();
        }
        let [rate, pitch, volume] = self.levels;
        let voice = if self.page == 0 {
            self.choices[0].split(" - ").next().unwrap_or("")
        } else {
            ""
        };
        let language = if self.page == 2 {
            let codes = [
                "en", "es", "fr", "de", "it", "pt", "ru", "ja", "zh", "hi", "ar", "ko",
            ];
            LANGS
                .iter()
                .position(|v| *v == self.choices[if output { 3 } else { 2 }])
                .map(|i| codes[i])
        } else {
            None
        };
        let dialect = self.choices[1]
            .rsplit_once('(')
            .map(|(_, s)| s.trim_end_matches(')'));
        let request = serde_json::json!({"mode":if listen {"listen"} else {"speak"},"voice":voice,"language":language,"text":text,
            "rate":i32::from(rate)-10,"pitch":format!("{:+}",(i32::from(pitch)-10)*5),"volume":volume*5,"dialect":dialect,"continuous":self.continuous});
        self.serial = self.serial.wrapping_add(1);
        let id = self.serial;
        let (session, events) = speech::start(id, request);
        self.session = Some(session);
        self.notice = "Starting Windows speech…";
        Task::run(events, move |event| send(A::Audio(id, event)))
    }
    pub fn update(&mut self, a: A) -> Task<Msg> {
        if let A::Audio(id, _) = &a
            && self.session.as_ref().map(|s| s.id) != Some(*id)
        {
            return Task::none();
        }
        if matches!(a,A::Translated(id,_) if self.translation!=Some(id)) {
            return Task::none();
        }
        if self.page == 2 && matches!(&a,A::Edit(e) if e.is_edit())
            || matches!(a, A::Swap | A::Choice(2..=3, _) | A::Page(_))
            || self.page == 2 && matches!(a, A::Clear | A::Preset(_))
        {
            self.translation = None
        }
        self.notice = "";
        match a {
            A::Translate => {
                if self.translation.is_some() {
                    return Task::none();
                }
                let text = self.source.text();
                if self.choices[2] == self.choices[3] {
                    self.output = text;
                    return Task::none();
                }
                if text.trim().is_empty() {
                    self.notice = "Enter text first";
                    return Task::none();
                }
                self.serial = self.serial.wrapping_add(1);
                let id = self.serial;
                self.translation = Some(id);
                self.output.clear();
                let system = format!(
                    "Translate {} into {}. Output the translation only.",
                    self.choices[2], self.choices[3]
                );
                return local_model::ask(system, text, move |result| {
                    send(A::Translated(id, result))
                });
            }
            A::Translated(_, result) => {
                self.translation = None;
                match result {
                    Ok(text) => {
                        self.output = text;
                        self.notice = "Translation ready";
                    }
                    Err(reason) => self.notice = reason,
                }
            }
            A::Download => {
                self.notice = if speech::download(&self.copy_text(), self.page == 3).is_ok() {
                    "Saved to Downloads"
                } else {
                    "Cannot save to Downloads"
                };
            }
            A::Scroll(down) => {
                return operation::scroll_by(
                    "modules-scroll",
                    operation::AbsoluteOffset {
                        x: 0.,
                        y: if down { 300. } else { -300. },
                    },
                );
            }
            A::Listen if self.page == 1 => return self.audio(true, false),
            A::Listen => (),
            A::Speak(output) => return self.audio(false, output),
            A::Stop => self.stop(),
            A::Pause => {
                if let Some(s) = &mut self.session {
                    s.toggle();
                    self.notice = if s.paused { "Paused" } else { "Speaking" };
                }
            }
            A::Audio(_, event) => match event {
                speech::Event::Ready => {
                    self.notice = if self.page == 1 {
                        "Listening"
                    } else {
                        "Speaking"
                    }
                }
                speech::Event::Text(line) => {
                    if !self.transcript.is_empty() {
                        self.transcript.push(' ')
                    }
                    self.transcript.push_str(&line);
                    self.notice = "Listening";
                }
                speech::Event::Done(msg) => {
                    self.stop();
                    self.notice = msg;
                }
            },
            A::Page(i) => {
                self.stop();
                self.page = i;
                self.editing = false;
                self.query.clear();
                return operation::snap_to("modules-scroll", scrollable::RelativeOffset::START)
                    .chain(operation::snap_to(
                        "modules-strip",
                        scrollable::RelativeOffset {
                            x: i as f32 / (NAMES.len() - 1) as f32,
                            y: 0.,
                        },
                    ))
                    .chain(operation::focus("modules-nav"));
            }
            A::Edit(e) => match self.page {
                0 => self.speech.perform(e),
                2 => self.source.perform(e),
                3 if self.editing => self.notes.perform(e),
                _ => {}
            },
            A::Clear => {
                if self.page == 0 {
                    self.speech = Content::new()
                } else if self.page == 1 {
                    self.transcript.clear();
                } else if self.page == 2 {
                    self.source = Content::new()
                }
            }
            A::Copy => {
                let s = self.copy_text();
                if !s.is_empty() {
                    self.notice = "Copy requested";
                    return iced::clipboard::write(s);
                }
            }
            A::Preset(i) => {
                if self.page == 0 {
                    self.speech = Content::with_text(QUICK_PROMPTS[i])
                } else if self.page == 2 {
                    self.source = Content::with_text(PHRASES[i])
                }
                self.preset = (i + 1) % 4
            }
            A::Choice(i, s) => self.choices[i] = s,
            A::Adjust(i, v) => self.levels[i] = v,
            A::Continuous => self.continuous = !self.continuous,
            A::Swap => {
                self.choices.swap(2, 3);
                let old = self.source.text();
                self.source = Content::with_text(&self.output);
                self.output = old
            }
            A::Search(q) => self.query = q,
            A::Doc(i) => {
                self.editing = false;
                self.doc = i;
                return operation::snap_to("module-reader", scrollable::RelativeOffset::START);
            }
            A::Notes => {
                self.editing = !self.editing;
                if self.editing {
                    return operation::focus("module-input");
                }
            }
            A::Focus => return operation::focus("module-input"),
            A::MicHelp => self.notice = "Select Start listening to use your microphone",
            A::Cancel => {
                self.editing = false;
                self.query.clear();
                return operation::focus("modules-nav");
            }
        }
        Task::none()
    }
}
type View<'a> = Element<'a, Msg>;
fn control<'a>(s: impl Into<String>, a: Option<A>, active: bool, c: Color) -> Button<'a, Msg> {
    let primary = active && matches!(a, Some(A::Translate | A::Speak(_) | A::Listen));
    button(text(s.into()).size(13))
        .padding([10, 12])
        .on_press_maybe(a.map(send))
        .style(move |_, status| {
            let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(
                    if primary {
                        if hover {
                            Color::from_rgb8(78, 225, 184)
                        } else {
                            c
                        }
                    } else if active {
                        c.scale_alpha(if hover { 0.4 } else { 0.22 })
                    } else {
                        Color::BLACK.scale_alpha(if hover { 0.55 } else { 0.32 })
                    }
                    .into(),
                ),
                text_color: if primary {
                    Color::BLACK
                } else if matches!(status, button::Status::Disabled) {
                    Color::from_rgb8(142, 150, 156)
                } else {
                    Color::WHITE
                },
                border: Border {
                    radius: 10.into(),
                    width: 1.,
                    color: if active || hover {
                        c.scale_alpha(0.7)
                    } else {
                        Color::WHITE.scale_alpha(0.09)
                    },
                },
                ..Default::default()
            }
        })
}
fn chooser(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let mut style = pick_list::default(theme, status);
    style.background = Color::from_rgba(0.06, 0.065, 0.08, 0.9).into();
    style.border.radius = 8.into();
    style
}
fn pick<'a>(i: usize, options: &'static [&'static str], value: &'static str) -> View<'a> {
    pick_list(options, Some(value), move |v| send(A::Choice(i, v)))
        .style(chooser)
        .text_size(12)
        .width(Fill)
        .padding(9)
        .into()
}
fn pair<'a>(compact: bool, left: View<'a>, right: View<'a>, ratio: (u16, u16)) -> View<'a> {
    if compact {
        column![left, right].spacing(16).into()
    } else {
        row![
            container(left).width(iced::Length::FillPortion(ratio.0)),
            container(right).width(iced::Length::FillPortion(ratio.1))
        ]
        .spacing(22)
        .into()
    }
}
fn editor<'a>(content: &'a Content, h: f32, hint: &'a str) -> View<'a> {
    text_editor(content)
        .id("module-input")
        .placeholder(hint)
        .style(editor_style)
        .padding(12)
        .size(13)
        .height(h)
        .on_action(|e| send(A::Edit(e)))
        .into()
}
impl State {
    fn presets(&self, compact: bool, c: Color) -> View<'_> {
        let mut list = column![caption(if self.page == 0 {
            "QUICK VOICE PRESETS"
        } else {
            "QUICK TRANSLATION SAMPLES"
        })]
        .spacing(10);
        let preset = |i: usize| -> View<'_> {
            if self.page == 0 {
                return control(QUICK_PROMPTS[i], Some(A::Preset(i)), false, c)
                    .padding([8, 12])
                    .width(Fill)
                    .into();
            }
            button(
                column![
                    caption(LABELS[i].to_uppercase()).size(10),
                    text(PHRASES[i]).size(12).line_height(1.4)
                ]
                .spacing(6),
            )
            .width(Fill)
            .padding(12)
            .on_press(send(A::Preset(i)))
            .style(move |_, status| button::Style {
                background: Some(
                    Color::BLACK
                        .scale_alpha(if matches!(status, button::Status::Hovered) {
                            0.48
                        } else {
                            0.32
                        })
                        .into(),
                ),
                text_color: Color::from_rgb8(228, 228, 231),
                border: Border {
                    radius: 12.into(),
                    width: 1.,
                    color: Color::WHITE.scale_alpha(0.08),
                },
                ..Default::default()
            })
            .into()
        };
        if !compact && self.page == 2 {
            return list
                .push(row![preset(0), preset(1), preset(2), preset(3)].spacing(12))
                .into();
        }
        for i in [0, 2] {
            list = list.push(pair(compact, preset(i), preset(i + 1), (1, 1)))
        }
        list.into()
    }
    fn speech_view(&self, compact: bool, c: Color) -> View<'_> {
        let t = self.speech.text();
        let count = caption(format!("{} chars · {} words", js_chars(&t), count(&t))).size(10);
        let controls = row![
            count,
            control("Copy", (!t.is_empty()).then_some(A::Copy), false, c),
            control("Clear", Some(A::Clear), false, c)
        ]
        .spacing(6)
        .align_y(iced::Center);
        let label = caption("INPUT TEXT BUFFER");
        let header: View = if compact {
            column![label, controls.wrap()].spacing(6).into()
        } else {
            row![label, space::horizontal(), controls]
                .align_y(iced::Center)
                .into()
        };
        let left = panel(
            column![
                header,
                rule::horizontal(1),
                text_editor(&self.speech)
                    .id("module-input")
                    .placeholder("Enter text to synthesize into spoken audio...")
                    .style(move |theme, status| text_editor::Style {
                        background: Color::TRANSPARENT.into(),
                        border: Border {
                            color: c.scale_alpha(0.6),
                            width: if matches!(status, text_editor::Status::Focused { .. }) {
                                1.
                            } else {
                                0.
                            },
                            ..Default::default()
                        },
                        ..editor_style(theme, status)
                    })
                    .padding(4)
                    .size(14)
                    .height(150)
                    .on_action(|e| send(A::Edit(e))),
                rule::horizontal(1),
                row![
                    control(
                        "SPEAK",
                        self.session.is_none().then_some(A::Speak(false)),
                        true,
                        c
                    ),
                    control(
                        if self.session.as_ref().is_some_and(|s| s.paused) {
                            "RESUME"
                        } else {
                            "PAUSE"
                        },
                        self.session.as_ref().map(|_| A::Pause),
                        false,
                        c
                    ),
                    control("STOP", self.session.as_ref().map(|_| A::Stop), false, c)
                ]
                .spacing(10)
            ]
            .spacing(12),
            0.45,
        )
        .padding(if compact { 16 } else { 22 });
        let mut params = column![
            caption("VOICE PARAMETERS"),
            caption("Installed speech synthesizer"),
            pick(0, &VOICE_LABELS, self.choices[0])
        ]
        .spacing(16);
        for (i, name) in ["Speech rate", "Voice pitch", "Volume output"]
            .iter()
            .enumerate()
        {
            let v = self.levels[i];
            let label = if i == 2 {
                format!("{}%", v * 5)
            } else {
                format!("{:.1}", v as f32 / 10.)
            };
            params = params
                .push(row![
                    title(*name, Color::WHITE).size(13),
                    space::horizontal(),
                    caption(label).color(c)
                ])
                .push(
                    slider([5..=20, 5..=18, 0..=20][i].clone(), v, move |v| {
                        send(A::Adjust(i, v))
                    })
                    .style(move |theme, status| {
                        let mut style = slider::default(theme, status);
                        style.rail.backgrounds.0 = c.into();
                        style.handle.background = c.into();
                        style
                    }),
                );
            if i < 2 {
                let (low, mid, high) = if i == 0 {
                    ("0.5x (Slow)", "1.0x (Normal)", "2.0x (Fast)")
                } else {
                    ("Deep", "Neutral", "High")
                };
                params = params.push(row![
                    caption(low).size(9),
                    space::horizontal(),
                    caption(mid).size(9),
                    space::horizontal(),
                    caption(high).size(9)
                ]);
            }
        }
        let settings = panel(params.spacing(13), 0.5).padding(20);
        let presets = self.presets(compact, c);
        if compact {
            return column![left, settings, presets].spacing(20).into();
        }
        pair(
            false,
            column![left, presets].spacing(24).into(),
            settings.into(),
            (2, 1),
        )
    }
    fn listen_view(&self, compact: bool, c: Color) -> View<'_> {
        let tools = row![
            control(
                "Copy",
                (!self.transcript.is_empty()).then_some(A::Copy),
                false,
                c
            ),
            control(
                "Download",
                (!self.transcript.is_empty()).then_some(A::Download),
                false,
                c
            ),
            control(
                "Clear",
                (!self.transcript.is_empty()).then_some(A::Clear),
                false,
                c
            )
        ]
        .spacing(6);
        let title = caption("LIVE TRANSCRIPTION STREAM");
        let head: View = if compact {
            column![title, tools.wrap()].spacing(6).into()
        } else {
            row![title, space::horizontal(), tools]
                .align_y(iced::Center)
                .into()
        };
        let left = panel(
            column![
                head,
                rule::horizontal(1),
                container(scrollable(
                    text(if self.transcript.is_empty() {
                        if self.session.is_some() {
                            "Waiting for speech…"
                        } else {
                            "Microphone idle · No transcript"
                        }
                    } else {
                        &self.transcript
                    })
                    .shaping(text::Shaping::Advanced)
                ))
                .center_x(Fill)
                .center_y(218)
                .style(|_| container::background(Color::BLACK.scale_alpha(0.36))),
                row![
                    if self.session.is_some() {
                        control("Stop listening", Some(A::Stop), true, c)
                    } else {
                        control("Start listening", Some(A::Listen), true, c)
                    },
                    space::horizontal(),
                    caption(format!(
                        "{} WORDS · {} CHARS",
                        count(&self.transcript),
                        js_chars(&self.transcript)
                    ))
                ]
                .align_y(iced::Center),
            ]
            .spacing(13),
            0.43,
        );
        let settings = panel(
            column![
                caption("RECOGNITION SETTINGS"),
                caption("Spoken language dialect"),
                pick(1, &DIALECTS, self.choices[1]),
                toggler(self.continuous)
                    .label("Continuous dictation")
                    .text_size(13)
                    .on_toggle(|_| send(A::Continuous))
                    .style(move |theme, status| {
                        let mut style = toggler::default(theme, status);
                        if self.continuous {
                            style.background = c.into()
                        }
                        style
                    }),
                caption("MICROPHONE STATUS"),
                container(caption(if self.session.is_some() {
                    "Listening · Windows Speech"
                } else {
                    "Microphone idle"
                }))
                .center_x(Fill)
                .center_y(118)
                .style(|_| container::background(Color::BLACK.scale_alpha(0.42)))
            ]
            .spacing(16),
            0.52,
        );
        pair(compact, left.into(), settings.into(), (2, 1))
    }
    fn translator(&self, compact: bool, c: Color) -> View<'_> {
        let actions =
            |label: String, action: A, name: &'static str, enabled: bool, color: Color| {
                let controls = row![
                    if self.session.is_some() {
                        control("Stop", Some(A::Stop), false, c)
                    } else {
                        control("Speak", Some(A::Speak(matches!(action, A::Copy))), false, c)
                    },
                    control(name, enabled.then_some(action), false, c)
                ]
                .spacing(4);
                let header = caption(label.to_uppercase()).color(color);
                let layout: View = if compact {
                    column![header, controls].spacing(4).into()
                } else {
                    row![header.width(Fill), controls]
                        .align_y(iced::Center)
                        .into()
                };
                layout
            };
        let source = panel(
            column![
                actions(
                    format!("Source ({})", self.choices[2]),
                    A::Clear,
                    "Clear",
                    true,
                    Color::WHITE
                ),
                rule::horizontal(1),
                text_editor(&self.source)
                    .id("module-input")
                    .placeholder("Enter text to translate...")
                    .style(|t, status| text_editor::Style {
                        background: Color::TRANSPARENT.into(),
                        border: Border {
                            width: if matches!(status, text_editor::Status::Focused { .. }) {
                                1.
                            } else {
                                0.
                            },
                            color: Color::from_rgb8(16, 185, 129),
                            ..Default::default()
                        },
                        ..editor_style(t, status)
                    })
                    .padding(2)
                    .size(14)
                    .height(136)
                    .on_action(|e| send(A::Edit(e))),
                rule::horizontal(1),
                row![
                    caption(format!("{} characters", js_chars(&self.source.text())))
                        .size(10)
                        .width(Fill),
                    control(
                        if self.translation.is_some() {
                            "Translating…"
                        } else {
                            "Translate"
                        },
                        self.translation.is_none().then_some(A::Translate),
                        true,
                        c
                    )
                ]
                .align_y(iced::Center)
            ]
            .spacing(9),
            0.42,
        )
        .padding(20);
        let result = panel(
            column![
                actions(
                    format!("Translation ({})", self.choices[3]),
                    A::Copy,
                    "Copy",
                    !self.output.is_empty(),
                    c
                ),
                rule::horizontal(1),
                scrollable(
                    text(&self.output)
                        .size(14)
                        .line_height(1.625)
                        .shaping(text::Shaping::Advanced)
                )
                .height(157),
                rule::horizontal(1),
                row![
                    caption(format!("{} characters", js_chars(&self.output)))
                        .size(10)
                        .width(Fill),
                    caption("LOCAL · QWEN3").size(10).color(c)
                ]
            ]
            .spacing(9),
            0.25,
        )
        .padding(20)
        .style(move |_| {
            container::Style::default()
                .background(Color::BLACK.scale_alpha(0.24))
                .border(Border {
                    radius: 16.into(),
                    width: 1.,
                    color: c.scale_alpha(0.25),
                })
        });
        column![
            pair(compact, source.into(), result.into(), (1, 1)),
            self.presets(compact, c)
        ]
        .spacing(24)
        .into()
    }
    fn module_tools(&self, c: Color) -> View<'_> {
        if self.page == 2 {
            return row![
                pick(2, &LANGS, self.choices[2]),
                control("Swap", Some(A::Swap), true, c),
                pick(3, &LANGS, self.choices[3])
            ]
            .spacing(6)
            .into();
        }
        let search = text_input("Search documentation...", &self.query)
            .style(move |theme, status| text_input::Style {
                background: Color::BLACK.scale_alpha(0.5).into(),
                border: Border {
                    radius: 12.into(),
                    width: 1.,
                    color: if matches!(status, text_input::Status::Focused { .. }) {
                        c
                    } else {
                        Color::WHITE.scale_alpha(0.12)
                    },
                },
                ..text_input::default(theme, status)
            })
            .size(12)
            .padding(8)
            .on_input(|q| send(A::Search(q)));
        let search = if self.editing {
            search
        } else {
            search.id("module-input")
        };
        row![
            search,
            control(
                if self.editing { "Done" } else { "Scratchpad" },
                Some(A::Notes),
                self.editing,
                c
            )
        ]
        .align_y(iced::Center)
        .spacing(10)
        .into()
    }
    fn docs(&self, compact: bool, c: Color) -> View<'_> {
        const DOC_ICONS: [&[u8]; 4] = [
            include_bytes!("../icons/CodeBoxLine.svg"),
            include_bytes!("../icons/VoiceprintLine.svg"),
            include_bytes!("../icons/ShieldCheckLine.svg"),
            include_bytes!("../icons/TerminalBoxLine.svg"),
        ];
        let mut items = column![caption("DOCUMENTATION MODULES").size(11)].spacing(12);
        for (i, (name, summary, _)) in DOCS.iter().enumerate() {
            if self.matches(i) {
                items = items.push(
                    button(
                        column![
                            row![
                                nav_icon(
                                    DOC_ICONS[i],
                                    16.,
                                    if self.doc == i && !self.editing {
                                        c
                                    } else {
                                        Color::from_rgb8(161, 161, 170)
                                    }
                                ),
                                title(*name, Color::WHITE).size(12)
                            ]
                            .spacing(8)
                            .align_y(iced::Center),
                            text(*summary)
                                .size(11)
                                .line_height(1.55)
                                .color(Color::from_rgb8(180, 180, 189))
                        ]
                        .spacing(7),
                    )
                    .width(Fill)
                    .padding(16)
                    .on_press(send(A::Doc(i)))
                    .style(move |_, status| {
                        let selected = !self.editing && self.doc == i;
                        let hover = matches!(status, button::Status::Hovered);
                        button::Style {
                            background: Some(
                                if selected {
                                    c.scale_alpha(0.12)
                                } else {
                                    Color::BLACK.scale_alpha(if hover { 0.22 } else { 0.36 })
                                }
                                .into(),
                            ),
                            border: Border {
                                width: if selected { 2. } else { 1. },
                                radius: 14.into(),
                                color: if selected {
                                    c
                                } else {
                                    Color::WHITE.scale_alpha(0.08)
                                },
                            },
                            ..Default::default()
                        }
                    }),
                )
            }
        }
        if !(0..4).any(|i| self.matches(i)) {
            items = items.push(caption("No matching documents"))
        }
        let (name, _, body) = DOCS[self.doc];
        let content: View = if self.editing {
            editor(
                &self.notes,
                390.,
                "Write custom system notes or documentation here...",
            )
        } else {
            scrollable(
                container(
                    text(body)
                        .width(Fill)
                        .size(12)
                        .line_height(1.625)
                        .color(Color::from_rgb8(212, 212, 216))
                        .shaping(text::Shaping::Advanced),
                )
                .width(Fill)
                .padding(iced::Padding::from(0).right(16)),
            )
            .width(Fill)
            .height(350)
            .id("module-reader")
            .into()
        };
        let label = caption(if self.editing {
            "SCRATCHPAD · SESSION ONLY".into()
        } else {
            name.to_uppercase()
        });
        let tools = row![
            control("Copy", Some(A::Copy), false, c),
            control("Download", Some(A::Download), false, c)
        ]
        .spacing(6);
        let top: View = if compact {
            column![label, tools].spacing(6).into()
        } else {
            row![
                nav_icon(include_bytes!("../icons/FileTextLine.svg"), 16., c),
                label.width(Fill),
                tools
            ]
            .spacing(8)
            .align_y(iced::Center)
            .into()
        };
        let reader = panel(
            column![
                top,
                rule::horizontal(1),
                content,
                rule::horizontal(1),
                caption("JARVIS SYSTEM DOCUMENTATION v4.1").size(10)
            ]
            .spacing(12),
            0.45,
        )
        .padding(if compact { 16 } else { 24 });
        pair(compact, items.into(), reader.into(), (1, 2))
    }
    pub fn view(&self, w: f32, c: Color) -> View<'_> {
        let compact = w < 980.;
        let mut nav = column![
            row![
                container(nav_icon(include_bytes!("../icons/CpuLine.svg"), 26., c))
                    .center(50)
                    .style(move |_| container::Style::default()
                        .background(c.scale_alpha(0.12))
                        .border(Border {
                            radius: 12.into(),
                            width: 1.,
                            color: c.scale_alpha(0.25)
                        })),
                column![
                    title("Neural\nModules", Color::WHITE),
                    caption("●  SUBSYSTEM READY").size(10)
                ]
                .spacing(6)
            ]
            .align_y(iced::Center)
            .spacing(14),
            space::vertical().height(if compact { 4 } else { 28 })
        ]
        .spacing(10);
        let mut strip = row![].spacing(8);
        const ICONS: [&[u8]; NAMES.len()] = [
            include_bytes!("../icons/VolumeUpLine.svg"),
            include_bytes!("../icons/MicLine.svg"),
            include_bytes!("../icons/Translate2.svg"),
            include_bytes!("../icons/BookOpenLine.svg"),
        ];
        static HANDLES: std::sync::LazyLock<[svg::Handle; NAMES.len()]> =
            std::sync::LazyLock::new(|| ICONS.map(svg::Handle::from_memory));
        let module_icon = |i: usize, size: f32, tint| {
            svg(HANDLES[i].clone())
                .width(size)
                .height(size)
                .style(move |_, _| svg::Style { color: Some(tint) })
        };
        for (i, name) in NAMES.iter().enumerate() {
            let active = self.page == i;
            let icon = container(module_icon(
                i,
                20.,
                if active {
                    c
                } else {
                    Color::from_rgb8(161, 161, 170)
                },
            ))
            .padding(9)
            .style(move |_| {
                container::Style::default()
                    .background(if active {
                        c.scale_alpha(0.2)
                    } else {
                        Color::WHITE.scale_alpha(0.04)
                    })
                    .border(Border {
                        width: 1.,
                        radius: 10.into(),
                        color: if active {
                            c.scale_alpha(0.4)
                        } else {
                            Color::WHITE.scale_alpha(0.08)
                        },
                    })
            });
            let labels = column![
                text(*name).size(12).color(Color::WHITE).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::MONOSPACE
                }),
                caption(DESCRIPTIONS[i]).size(10)
            ]
            .spacing(4);
            let item = button(row![icon, labels].align_y(iced::Center).spacing(12))
                .on_press(send(A::Page(i)))
                .padding(14)
                .style(move |_, status| button::Style {
                    background: Some(
                        if active {
                            c.scale_alpha(0.12)
                        } else if matches!(status, button::Status::Hovered) {
                            Color::WHITE.scale_alpha(0.05)
                        } else {
                            Color::BLACK.scale_alpha(0.30)
                        }
                        .into(),
                    ),
                    border: Border {
                        radius: 12.into(),
                        width: 1.,
                        color: if active {
                            c.scale_alpha(0.35)
                        } else {
                            Color::TRANSPARENT
                        },
                    },
                    ..Default::default()
                });
            if compact {
                strip = strip.push(item.width(218));
            } else {
                nav = nav.push(item.width(Fill));
            }
        }
        let body = match self.page {
            0 => self.speech_view(compact, c),
            1 => self.listen_view(compact, c),
            2 => self.translator(compact, c),
            _ => self.docs(compact, c),
        };
        let description = [
            "Convert custom text and commands into natural synthesized vocal output.",
            "Real-time vocal microphone input converted into continuous textual transcripts.",
            "Real-time multi-language neural translation and dual-channel speech pronunciation.",
            "System architectural manuals, voice command specifications, and local markdown reference.",
        ][self.page];
        let heading = row![
            module_icon(self.page, 24., c),
            title(TITLES[self.page], Color::WHITE).size(20)
        ]
        .align_y(iced::Center)
        .spacing(10);
        let heading = if !compact && self.page < 2 {
            heading.push(space::horizontal()).push(
                container(
                    caption(if self.session.is_some() {
                        "●  ACTIVE"
                    } else if self.page == 1 {
                        "●  MIC IDLE"
                    } else {
                        "●  LOCAL SPEECH"
                    })
                    .size(11)
                    .color(c),
                )
                .padding([5, 14])
                .style(move |_| {
                    container::Style::default()
                        .background(c.scale_alpha(0.10))
                        .border(Border {
                            radius: 10.into(),
                            width: 1.,
                            color: c.scale_alpha(0.28),
                        })
                }),
            )
        } else {
            heading
        };
        let header = column![heading, caption(description)]
            .push((!self.notice.is_empty()).then(|| caption(self.notice).color(c)))
            .spacing(5);
        let main = if self.page >= 2 {
            let tools = self.module_tools(c);
            if w >= 1280. {
                let controls = container(tools).width(if self.page == 2 { 418 } else { 336 });
                column![
                    row![header.width(Fill), controls]
                        .align_y(iced::Center)
                        .spacing(26),
                    rule::horizontal(1),
                    body
                ]
                .spacing(19)
            } else {
                column![header, tools, body].spacing(16)
            }
        } else {
            if compact {
                column![header, body].spacing(16)
            } else {
                column![header, rule::horizontal(1), body].spacing(20)
            }
        };
        let all = if compact {
            let tabs = scrollable(container(strip).padding(iced::Padding::from(0).bottom(14)))
                .id("modules-strip")
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(5).scroller_width(5),
                ))
                .width(Fill);
            column![nav, rule::horizontal(1), tabs, main]
                .spacing(24)
                .into()
        } else {
            row![
                nav.width(if w < 1250. { 210 } else { 264 }),
                main.width(Fill)
            ]
            .spacing(48)
            .into()
        };
        let all: View = all;
        container(
            scrollable(
                container(container(all).width(Fill).max_width(1260))
                    .center_x(Fill)
                    .padding(if compact { 24 } else { 40 }),
            )
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(6)
                    .scroller_width(6)
                    .margin(2),
            ))
            .style(ui::scrollbar_style)
            .id("modules-scroll")
            .height(Fill),
        )
        .style(|_| container::background(Color::BLACK.scale_alpha(0.065)))
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn apply(s: &mut State, actions: impl IntoIterator<Item = A>) {
        for a in actions {
            let _ = s.update(a);
        }
    }
    #[test]
    fn discarded_results_cannot_overwrite_new_text() {
        let mut s = State {
            page: 2,
            translation: Some(1),
            ..State::default()
        };
        apply(&mut s, [A::Preset(1), A::Translated(1, Ok("stale".into()))]);
        assert_eq!(s.output, DEFAULTS[2]);
        s.translation = Some(2);
        apply(&mut s, [A::Translated(2, Ok("Buenos días".into()))]);
        assert_eq!(s.output, "Buenos días");
        apply(
            &mut s,
            [
                A::Page(1),
                A::Audio(99, speech::Event::Text("stale".into())),
            ],
        );
        assert!(s.transcript.is_empty());
    }
    #[test]
    fn speech_presets_counts_and_offline_controls() {
        let mut s = State::default();
        assert_eq!(js_chars(&s.speech.text()), 112);
        assert_eq!(count(&s.speech.text()), 16);
        for (i, prompt) in QUICK_PROMPTS.iter().enumerate() {
            apply(&mut s, [A::Preset(i)]);
            assert_eq!(s.copy_text(), *prompt)
        }
        apply(
            &mut s,
            [
                A::Choice(0, VOICE_LABELS[4]),
                A::Adjust(0, 20),
                A::Adjust(1, 5),
                A::Adjust(2, 0),
                A::Clear,
                A::Speak(false),
            ],
        );
        assert_eq!(s.levels, [20, 5, 0]);
        assert!(s.copy_text().is_empty());
        assert!(!s.notice.is_empty());
        apply(
            &mut s,
            [
                A::Page(1),
                A::Choice(1, DIALECTS[2]),
                A::Continuous,
                A::MicHelp,
                A::Cancel,
            ],
        );
        assert_eq!(s.choices[1], DIALECTS[2]);
        assert!(!s.continuous);
        assert!(s.copy_text().is_empty());
        assert!(s.notice.is_empty());
    }
    #[test]
    fn language_swap_includes_both_buffers() {
        let mut s = State::default();
        apply(&mut s, [A::Page(2), A::Choice(2, LANGS[8]), A::Preset(3)]);
        assert_eq!(s.output, DEFAULTS[2]);
        apply(&mut s, [A::Swap]);
        assert_eq!(s.choices[3], LANGS[8]);
        assert_eq!(s.source.text(), DEFAULTS[2]);
        assert_eq!(s.output, PHRASES[3]);
        apply(&mut s, [A::Swap, A::Clear]);
        assert_eq!(s.choices[2], LANGS[8]);
        assert!(s.source.text().is_empty());
        assert_eq!(s.output, DEFAULTS[2]);
    }
    #[test]
    fn manual_search_and_scratchpad_are_independent() {
        let mut s = State::default();
        apply(&mut s, [A::Page(3), A::Search("CTRL + SHIFT + S".into())]);
        assert!(s.matches(3));
        assert!(!s.matches(0));
        assert!(!s.status().contains("CTRL"));
        apply(
            &mut s,
            [
                A::Doc(3),
                A::Notes,
                A::Edit(text_editor::Action::Edit(text_editor::Edit::Insert('界'))),
            ],
        );
        let note = s.copy_text();
        assert!(note.contains('界'));
        assert!(!s.status().contains('界'));
        apply(&mut s, [A::Cancel]);
        assert_eq!(s.copy_text(), DOCS[3].2);
        assert!(s.query.is_empty());
        apply(&mut s, [A::Page(0), A::Page(3), A::Notes]);
        assert_eq!(s.copy_text(), note);
        assert!(!State::default().notes.text().contains('界'));
    }
}
