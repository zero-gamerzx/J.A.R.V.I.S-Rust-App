use self::Action as A;
use super::*;
use Msg::Chat as send;
use iced::widget::{column, row};
const MODES: [&str; 3] = ["Normal Chat", "Code Workspace", "Cowork"];
const PAGE: usize = 20;
#[derive(Clone, Debug)]
pub enum Action {
    Mode(usize),
    Panel(usize),
    Sample,
    New,
    Query(String),
    Draft(String),
    Scroll(f32),
    Jump(f32),
    Page(bool),
    Focus,
    Select(usize),
    Edit(text_editor::Action),
    Back,
    Submit,
    IgnoreLink,
    Answer(usize, u64, String, local_model::Reply),
}
struct Message {
    source: String,
    folded: String,
    body: std::cell::OnceCell<Vec<markdown::Item>>,
}
fn sample_message(i: usize) -> Message {
    Message::new(format!(
        "### Sample {i} · 你好 🚀\n**Offline** history · café\n\n- Review the draft\n- Check `status`\n\n```rust\nlet index = {i};\n```"
    ))
}
impl Message {
    fn new(source: String) -> Self {
        Self {
            folded: source.to_lowercase(),
            source,
            body: Default::default(),
        }
    }
    fn body(&self) -> &[markdown::Item] {
        self.body
            .get_or_init(|| markdown::parse(&self.source).collect())
    }
}
#[derive(Default)]
struct Chat {
    messages: Vec<Message>,
    filtered: Vec<usize>,
    query: String,
    draft: String,
    page: usize,
    y: f32,
    selection: Option<text_editor::Content>,
    pending: bool,
    last_turn: Option<String>,
    generation: u64,
    error: Option<&'static str>,
}
impl Chat {
    fn filter(&mut self) {
        self.filtered.clear();
        if utility_rules::count(&self.query) == 0 {
            self.filtered.extend(0..self.messages.len());
        } else {
            let query = self.query.to_lowercase();
            self.filtered.extend(
                self.messages
                    .iter()
                    .enumerate()
                    .filter_map(|(i, m)| m.folded.contains(&query).then_some(i)),
            );
        }
        self.page = 0;
        self.y = 0.;
        self.selection = None;
    }
    fn last(&self) -> usize {
        self.filtered.len().saturating_sub(1) / PAGE
    }
}
#[derive(Default)]
pub struct State {
    pub mode: usize,
    pub hidden: [bool; 3],
    chats: [Chat; 3],
}
impl State {
    pub fn status(&self) -> String {
        let c = &self.chats[self.mode];
        format!(
            " | {} | {} results | page {} | scroll {:.0}% | hidden {:?} | draft {} | source {}",
            MODES[self.mode],
            c.filtered.len(),
            c.page + 1,
            c.y * 100.,
            self.hidden,
            c.draft.chars().count(),
            c.selection.is_some()
        )
    }
    pub fn shortcut(&self, key: keyboard::key::Named) -> Option<A> {
        use keyboard::key::Named::*;
        Some(match key {
            F4 => A::Mode((self.mode + 1) % 3),
            F7 => A::Sample,
            Home | End if self.chats[self.mode].selection.is_none() => {
                A::Jump(if key == Home { 0. } else { 1. })
            }
            F5 => A::Select(
                *self.chats[self.mode]
                    .filtered
                    .get(self.chats[self.mode].page * PAGE)?,
            ),
            F9 => A::Focus,
            F3 if self.mode != 0 => A::Panel(if self.mode == 1 { 0 } else { 2 }),
            F8 if self.mode == 1 => A::Panel(1),
            Escape if self.chats[self.mode].selection.is_some() => A::Back,
            PageUp | PageDown if self.chats[self.mode].selection.is_none() => {
                A::Page(key == PageDown)
            }
            _ => return None,
        })
    }
    pub fn update(&mut self, a: A) -> Task<Msg> {
        let c = &mut self.chats[self.mode];
        match a {
            A::Mode(i) => self.mode = i,
            A::Panel(i) => self.hidden[i] = !self.hidden[i],
            A::Sample => {
                if c.messages.is_empty() {
                    c.messages = (1..=1000).map(sample_message).collect();
                }
                c.query.clear();
                c.filter()
            }
            A::New => {
                c.draft.clear();
                c.messages.clear();
                c.query.clear();
                c.filter();
                c.pending = false;
                c.last_turn = None;
                c.generation = c.generation.wrapping_add(1);
                c.error = None;
            }
            A::Query(q) => {
                c.query = q;
                c.filter()
            }
            A::Draft(s) => {
                c.draft = s;
                c.error = None;
                return Task::none();
            }
            A::Jump(y) => c.y = y,
            A::Scroll(y) => {
                if y.is_finite() {
                    c.y = y.clamp(0., 1.)
                }
                return Task::none();
            }
            A::Page(next) => {
                c.page = if next {
                    (c.page + 1).min(c.last())
                } else {
                    c.page.saturating_sub(1)
                };
                c.y = 0.;
            }
            A::Focus => return operation::focus("composer"),
            A::Select(i) => {
                c.selection = Some(text_editor::Content::with_text(&c.messages[i].source));
                return Task::none();
            }
            A::Edit(action) => {
                if !action.is_edit()
                    && let Some(e) = &mut c.selection
                {
                    e.perform(action)
                }
                return Task::none();
            }
            A::Back => c.selection = None,
            A::IgnoreLink => return Task::none(),
            A::Submit => {
                if c.pending || c.draft.trim().is_empty() {
                    return Task::none();
                }
                c.pending = true;
                c.error = None;
                let mode = self.mode;
                c.generation = c.generation.wrapping_add(1);
                let id = c.generation;
                let draft = c.draft.clone();
                let system = format!(
                    "You are JARVIS in {}. Answer concisely. You have no access to tools or system state.",
                    MODES[mode]
                );
                let prompt = match &c.last_turn {
                    Some(previous) if previous.chars().count() + draft.chars().count() <= 2900 => {
                        format!("{previous}\nNew question: {draft}")
                    }
                    _ => draft.clone(),
                };
                return local_model::ask(system, prompt, move |result| {
                    send(A::Answer(mode, id, draft.clone(), result))
                });
            }
            A::Answer(mode, id, draft, result) => {
                let chat = &mut self.chats[mode];
                if !chat.pending || chat.generation != id {
                    return Task::none();
                }
                chat.pending = false;
                match result {
                    Ok(reply) => {
                        chat.last_turn = Some(format!(
                            "Previous question: {draft}\nPrevious response: {reply}"
                        ));
                        if chat.draft == draft {
                            chat.draft.clear()
                        }
                        chat.messages
                            .push(Message::new(format!("**You**\n\n{draft}")));
                        chat.messages
                            .push(Message::new(format!("**JARVIS**\n\n{reply}")));
                        chat.query.clear();
                        chat.filter();
                        chat.page = chat.last();
                        chat.y = 1.;
                    }
                    Err(reason) => chat.error = Some(reason),
                }
                if mode != self.mode {
                    return Task::none();
                }
            }
        }
        self.restore()
    }
    pub fn restore(&self) -> Task<Msg> {
        operation::snap_to(
            "chat-scroll",
            scrollable::RelativeOffset {
                x: 0.,
                y: self.chats[self.mode].y,
            },
        )
    }
}
type View<'a> = Element<'a, Msg>;
fn field(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    text_input::Style {
        background: Color::from_rgba(0.095, 0.095, 0.115, 0.88).into(),
        border: Border {
            radius: 8.into(),
            width: if focused { 2. } else { 1. },
            color: if focused {
                Color::from_rgb8(52, 211, 153)
            } else {
                Color::WHITE.scale_alpha(0.12)
            },
        },
        ..text_input::default(theme, status)
    }
}
fn panel(alpha: f32) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.04, 0.04, 0.05, alpha).into()),
        border: Border {
            color: Color::WHITE.scale_alpha(0.055),
            width: 1.,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn label<'a>(s: impl Into<String>) -> Text<'a> {
    text(s.into())
        .size(12)
        .color(Color::from_rgb8(192, 198, 204))
}
fn key<'a>(s: &'static str, a: A, active: bool, color: Color) -> Button<'a, Msg> {
    button(text(s).size(12))
        .on_press(send(a))
        .padding([7, 10])
        .style(move |_, status| {
            let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(
                    if active {
                        color.scale_alpha(0.14)
                    } else {
                        Color::WHITE.scale_alpha(if hover { 0.13 } else { 0.04 })
                    }
                    .into(),
                ),
                text_color: if active {
                    Color::from_rgb8(97, 246, 198)
                } else {
                    Color::from_rgb8(216, 221, 225)
                },
                border: Border {
                    radius: 7.into(),
                    width: 1.,
                    color: if hover || active {
                        color.scale_alpha(0.55)
                    } else {
                        Color::WHITE.scale_alpha(0.08)
                    },
                },
                ..Default::default()
            }
        })
}
impl State {
    pub fn side(&self) -> Option<bool> {
        match self.mode {
            1 if !self.hidden[0] => Some(false),
            2 if !self.hidden[2] => Some(true),
            _ => None,
        }
    }
    pub fn view<'a>(&'a self, w: f32, color: Color, panels: &'a panels::State) -> View<'a> {
        let c = &self.chats[self.mode];
        let small = w < 1200.;
        let narrow = w < 790.;
        let k = |s, a, b| key(s, a, b, color);
        let mut bar = row![].spacing(6).align_y(iced::Center);
        for (i, name) in MODES.iter().enumerate() {
            bar = bar.push(k(
                if narrow {
                    ["Chat", "Code", "Cowork"][i]
                } else {
                    name
                },
                A::Mode(i),
                i == self.mode,
            ))
        }
        if !narrow {
            bar = bar.push(label(
                [
                    "AI TALKS WITH YOU",
                    "AI DEVELOPS SOFTWARE WITH YOU",
                    "AI PERFORMS MULTI-STEP TASKS",
                ][self.mode],
            ));
        }
        bar = bar
            .push(space::horizontal())
            .push(k("Sample · F7", A::Sample, false));
        let mut layout = column![container(bar).padding([10, 16]).style(|_| panel(0.54))];
        if self.mode != 0 {
            let header = if self.mode == 1 {
                row![
                    label("CODE MODE     •     No project open"),
                    space::horizontal(),
                    k("Files", A::Panel(0), !self.hidden[0]),
                    k("Terminal", A::Panel(1), !self.hidden[1])
                ]
            } else {
                row![
                    label("COWORK MODE     •     Multi-step task engine"),
                    space::horizontal(),
                    k("Activity", A::Panel(2), !self.hidden[2])
                ]
            };
            layout = layout.push(
                container(header.spacing(6).align_y(iced::Center))
                    .padding([4, 16])
                    .style(|_| panel(0.4)),
            )
        }
        let mut body = row![].height(Fill);
        if !narrow && self.mode == 1 && !self.hidden[0] {
            body = body.push(
                container(panels.explorer())
                    .height(Fill)
                    .padding(12)
                    .width(if small { 162 } else { 256 })
                    .style(|_| panel(0.6)),
            )
        }
        let archive = container(
            column![
                row![
                    text(if small {
                        "SESSIONS"
                    } else {
                        "SESSIONS & ARCHIVE"
                    })
                    .font(Font::MONOSPACE)
                    .size(12)
                    .color(color),
                    space::horizontal(),
                    k("+ New", A::New, true)
                ]
                .align_y(iced::Center),
                text_input("Search history (FTS5)...", &c.query)
                    .style(field)
                    .size(12)
                    .padding(8)
                    .on_input(|s| send(A::Query(s)))
            ]
            .spacing(16),
        )
        .height(Fill)
        .width(if small { 174 } else { 288 })
        .padding(12)
        .style(|_| panel(0.64));
        let center: View = if let Some(e) = &c.selection {
            column![
                k("Back to preview", A::Back, true),
                text_editor(e)
                    .font(Font::MONOSPACE)
                    .height(Fill)
                    .on_action(|a| send(A::Edit(a)))
            ]
            .padding(12)
            .into()
        } else if c.messages.is_empty() && narrow && self.side().is_some() {
            container(label("Local chat")).center(Fill).into()
        } else if c.messages.is_empty() {
            let mut welcome = column![
                svg(svg::Handle::from_memory(
                    include_bytes!("../icons/CpuLine.svg").as_slice()
                ))
                .width(46)
                .height(46)
                .style(move |_, _| svg::Style { color: Some(color) }),
                text("J.A.R.V.I.S Autonomous Core Ready").size(if small { 15 } else { 18 }),
                label("Local chat · Qwen3 4B · No system commands")
            ]
            .spacing(12)
            .align_x(iced::Center);
            let mut chips = row![].spacing(6);
            for s in ["System Status", "What are active agents?", "Run diagnostic"] {
                chips = chips.push(k(s, A::Draft(s.into()), false))
            }
            if !small || (self.mode == 0 && !narrow) {
                welcome = welcome.push(chips)
            }
            container(welcome).center(Fill).into()
        } else {
            let mut list = column![].spacing(12).padding(12);
            for &i in c.filtered.iter().skip(c.page * PAGE).take(PAGE) {
                list = list.push(
                    container(
                        column![
                            markdown::view(c.messages[i].body(), Theme::Dark)
                                .map(|_| send(A::IgnoreLink)),
                            k("Select source", A::Select(i), false)
                        ]
                        .spacing(6),
                    )
                    .padding(14)
                    .width(Fill)
                    .style(|_| panel(0.68)),
                )
            }
            column![
                row![
                    k("Previous", A::Page(false), false),
                    label(format!(
                        "{} results · {}/{}",
                        c.filtered.len(),
                        c.page + 1,
                        c.last() + 1
                    )),
                    k("Next", A::Page(true), false)
                ]
                .spacing(8)
                .align_y(iced::Center),
                scrollable(list)
                    .height(Fill)
                    .id("chat-scroll")
                    .on_scroll(|v| send(A::Scroll(v.relative_offset().y)))
            ]
            .height(Fill)
            .into()
        };
        let input = text_input("Ask JARVIS locally…", &c.draft)
            .style(field)
            .id("composer")
            .size(13)
            .padding(12)
            .on_input(|s| send(A::Draft(s)))
            .on_submit(send(A::Submit));
        let compose = container(
            row![
                input,
                k(
                    if c.pending { "Working…" } else { "Send" },
                    A::Submit,
                    false
                )
            ]
            .align_y(iced::Center)
            .spacing(6),
        )
        .padding(if narrow { [6, 6] } else { [20, 16] })
        .style(|_| panel(0.68));
        let pane = container(column![center].push(c.error.map(label)).push(compose))
            .width(Fill)
            .height(Fill);
        let mut main = if narrow {
            let mut stack = column![
                row![
                    text_input("Search history", &c.query)
                        .style(field)
                        .on_input(|v| send(A::Query(v)))
                        .size(12),
                    k("+ New", A::New, true)
                ]
                .spacing(4)
            ];
            if self.mode == 1 && !self.hidden[0] {
                stack = stack.push(
                    container(panels.explorer()).height(if c.messages.is_empty() {
                        172
                    } else {
                        116
                    }),
                )
            }
            if self.mode == 2 && !self.hidden[2] {
                stack = stack.push(container(panels.activity()).height(195))
            }
            stack.push(pane).width(Fill).padding(6)
        } else {
            column![row![archive, pane].height(Fill)].width(Fill)
        };
        if self.mode == 1 && !self.hidden[1] {
            main = main.push(
                container(panels.terminal(true))
                    .width(Fill)
                    .height(if small { 134 } else { 224 })
                    .style(|_| container::background(Color::BLACK)),
            )
        }
        body = body.push(main);
        if !narrow && self.mode == 2 && !self.hidden[2] {
            body = body.push(
                container(panels.activity())
                    .height(Fill)
                    .padding(12)
                    .width(if small { 166 } else { 320 })
                    .style(|_| panel(0.54)),
            )
        }
        container(layout.push(body))
            .style(move |_| panel(if self.mode == 1 { 1. } else { 0.61 }))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn responses_stay_in_originating_chat_and_respect_new_drafts() {
        let mut state = State::default();
        let first = &mut state.chats[0];
        first.pending = true;
        first.generation = 3;
        first.draft = "next".into();
        let _ = state.update(A::Mode(1));
        let _ = state.update(A::Answer(0, 3, "hello".into(), Ok("hi".into())));
        assert_eq!(state.chats[0].messages.len(), 2);
        assert_eq!(state.chats[0].draft, "next");
        assert!(state.chats[1].messages.is_empty());
        let _ = state.update(A::Mode(0));
        let _ = state.update(A::New);
        let _ = state.update(A::Answer(0, 3, "hello".into(), Ok("old".into())));
        assert!(state.chats[0].messages.is_empty());
    }

    #[test]
    fn cached_search_matches_original_and_only_parses_visible_messages() {
        let mut state = State::default();
        let _ = state.update(A::Sample);
        let panels = panels::State::default();
        let _ = state.view(1280., Color::WHITE, &panels);
        assert_eq!(
            state.chats[0]
                .messages
                .iter()
                .filter(|m| m.body.get().is_some())
                .count(),
            PAGE
        );
        for query in ["SAMPLE 2", "你好", "CAFÉ", "  ", "xyz", "🚀"] {
            let _ = state.update(A::Query(query.into()));
            let c = &state.chats[0];
            let expected: Vec<_> = c
                .messages
                .iter()
                .enumerate()
                .filter_map(|(i, m)| {
                    (utility_rules::count(query) == 0 || utility_rules::matches(&m.source, query))
                        .then_some(i)
                })
                .collect();
            assert_eq!(c.filtered, expected)
        }
    }
    #[test]
    fn history() {
        let mut s = State::default();
        for a in [
            A::Sample,
            A::Page(true),
            A::Scroll(0.6),
            A::Mode(1),
            A::Draft("test".into()),
            A::Mode(0),
        ] {
            let _ = s.update(a);
        }
        assert_eq!((s.chats[0].page, s.chats[0].y), (1, 0.6));
        assert_eq!(s.chats[1].draft, "test");
        let _ = s.update(A::Query("SAMPLE 1000".into()));
        assert_eq!(s.chats[0].filtered, [999]);
        let _ = s.update(A::Select(999));
        let _ = s.update(A::Edit(text_editor::Action::Edit(
            text_editor::Edit::Insert('x'),
        )));
        assert!(
            s.chats[0]
                .selection
                .as_ref()
                .unwrap()
                .text()
                .starts_with("### Sample")
        );
    }

    #[test]
    fn empty_results_and_new_session() {
        let mut state = State::default();
        for action in [A::Sample, A::Query("missing text".into()), A::Page(true)] {
            let _ = state.update(action);
        }
        assert!(state.chats[0].filtered.is_empty());
        assert_eq!(state.chats[0].page, 0);
        assert!(state.shortcut(keyboard::key::Named::F5).is_none());
        let _ = state.update(A::Query("  ".into()));
        assert_eq!(state.chats[0].filtered.len(), 1000);
        let _ = state.update(A::Draft("private draft".into()));
        assert!(!state.status().contains("private draft"));
        let _ = state.update(A::New);
        assert!(state.chats[0].messages.is_empty() && state.chats[0].draft.is_empty());
    }
}

#[cfg(test)]
mod profiling {
    use super::*;
    #[test]
    #[ignore = "release diagnostic only"]
    fn history_workload() {
        let mut cold = Vec::new();
        let mut search = Vec::new();
        for _ in 0..40 {
            let mut s = State::default();
            let start = Instant::now();
            let _ = s.update(A::Sample);
            let _ = std::hint::black_box(s.view(1280., Color::WHITE, &panels::State::default()));
            cold.push(start.elapsed().as_micros());
            let start = Instant::now();
            for query in ["s", "sa", "sample", "sample 9", "sample 99", ""] {
                let _ = s.update(A::Query(query.into()));
                let _ =
                    std::hint::black_box(s.view(1280., Color::WHITE, &panels::State::default()));
            }
            search.push(start.elapsed().as_micros());
        }
        for (name, mut values) in [("history", cold), ("six queries", search)] {
            values.sort_unstable();
            println!(
                "{name} microseconds p50={} p95={} max={}",
                values[19], values[37], values[39]
            );
        }
    }
}
