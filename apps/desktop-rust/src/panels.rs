use self::Action as A;
use super::*;
use Msg::Panels as send;
use iced::widget::{column, row};
use panel_rules::{basename, is_folder, toggle};
use std::collections::VecDeque;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;
const SHELLS: [&str; 3] = ["Windows PowerShell", "Command Prompt", "Git Bash"];
const FILES: [(&str, &str, &str); 5] = [
    ("src", "[DIR]", ""),
    ("src/main.rs", "1 KB", "file"),
    ("src/你好.rs", "2 KB", "file"),
    ("docs", "", "directory"),
    ("docs/README.md", "3 KB", "file"),
];
const EVENTS: [&str; 3] = ["Review draft", "Index sample", "Preview changes"];
#[derive(Clone, Debug)]
pub enum Action {
    Add(usize),
    Close(usize),
    Tab(usize),
    Menu,
    Focus,
    Input(String),
    Submit,
    Burst,
    Project,
    File(usize),
    Filter(String),
    Events,
    Event(usize),
    Refresh,
    Move(bool),
    Activate,
}
#[derive(Default)]
struct Tab {
    shell: usize,
    input: String,
    lines: VecDeque<String>,
    sequence: usize,
}
impl Tab {
    fn next_line(&mut self) -> &mut String {
        // Reuse the evicted row during bursts. Do not retain oversized
        // allocations from earlier multi-kilobyte input.
        let mut line = if self.lines.len() == 128 {
            self.lines
                .pop_front()
                .filter(|s| s.capacity() <= 512)
                .unwrap_or_default()
        } else {
            String::new()
        };
        line.clear();
        self.lines.push_back(line);
        self.lines.back_mut().unwrap()
    }
    fn submit(&mut self) {
        let input = std::mem::take(&mut self.input);
        for line in input.lines() {
            self.next_line()
                .extend(line.chars().filter(|c| !c.is_control()));
        }
    }
}
pub struct State {
    tabs: Vec<Tab>,
    active: usize,
    menu: bool,
    project: bool,
    open: [bool; 5],
    selected: Option<usize>,
    filter: String,
    events: bool,
    detail: String,
    cursor: Option<usize>,
    feed: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            tabs: vec![Tab::default()],
            active: 0,
            menu: false,
            project: false,
            open: [false; 5],
            selected: None,
            filter: String::new(),
            events: false,
            detail: String::new(),
            cursor: None,
            feed: false,
        }
    }
}
fn folder(i: usize) -> bool {
    let (_, info, kind) = FILES[i];
    is_folder(info, kind)
}
impl State {
    fn visible(&self) -> Vec<usize> {
        let mut result = vec![];
        let mut parent = 0;
        let matches = |i: usize| {
            utility_rules::count(&self.filter) == 0
                || utility_rules::contains(basename(FILES[i].0), &self.filter)
        };
        for i in 0..FILES.len() {
            if folder(i) {
                parent = i;
                if matches(i)
                    || (i + 1..FILES.len())
                        .take_while(|j| !folder(*j))
                        .any(matches)
                {
                    result.push(i)
                }
            } else if self.open[parent] && matches(i) {
                result.push(i)
            }
        }
        result
    }
    pub fn status(&self) -> String {
        let t = self.tabs.get(self.active);
        format!(
            " | tabs {} | {} | menu {} | lines {} | chars {} | files {} | selected {:?} | events {} | expanded {}",
            self.tabs.len(),
            t.map_or("Empty", |v| SHELLS[v.shell]),
            self.menu,
            t.map_or(0, |v| v.lines.len()),
            t.map_or(0, |v| v.input.chars().count()),
            if self.project {
                self.visible().len()
            } else {
                0
            },
            self.selected,
            self.events,
            self.detail
        )
    }
    pub fn blur(&mut self) {
        self.cursor = None;
        self.menu = false;
    }
    pub fn shortcut(
        &self,
        key: keyboard::key::Named,
        terminal: bool,
        side: Option<bool>,
    ) -> Option<A> {
        use keyboard::key::Named::*;
        Some(match key {
            F4 if terminal => A::Add(0),
            F3 if terminal => A::Menu,
            F7 if terminal => A::Burst,
            F8 if terminal => A::Close(self.active),
            F9 if terminal => A::Focus,
            F5 if terminal && !self.tabs.is_empty() => A::Tab((self.active + 1) % self.tabs.len()),
            Escape if self.menu => A::Menu,
            ArrowDown | ArrowUp if self.menu => A::Move(key == ArrowDown),
            Enter | Space if self.menu => A::Activate,
            Insert if side.is_some() => {
                if side? {
                    A::Events
                } else {
                    A::Project
                }
            }
            ArrowDown | ArrowUp if side == Some(self.feed) && self.cursor.is_some() => {
                A::Move(key == ArrowDown)
            }
            Enter | Space if side == Some(self.feed) && self.cursor.is_some() => A::Activate,
            _ => return None,
        })
    }
    pub fn update(&mut self, a: A) -> Task<Msg> {
        match a {
            A::Menu => {
                self.menu = !self.menu;
                self.cursor = self.menu.then_some(0);
                return operation::focus("panel-navigation");
            }
            A::Add(shell) => {
                self.tabs.push(Tab {
                    shell,
                    ..Default::default()
                });
                self.active = self.tabs.len() - 1;
                self.blur();
                return operation::snap_to("term-tabs", scrollable::RelativeOffset::END);
            }
            A::Tab(i) if i < self.tabs.len() => {
                self.active = i;
                self.blur()
            }
            A::Close(i) if i < self.tabs.len() => {
                self.tabs.remove(i);
                if self.active == i {
                    self.active = self.tabs.len().saturating_sub(1)
                } else if i < self.active {
                    self.active -= 1
                }
                self.blur()
            }
            A::Focus => {
                self.blur();
                return operation::focus("term-input");
            }
            A::Input(s) => {
                self.blur();
                if let Some(t) = self.tabs.get_mut(self.active) {
                    t.input = s.chars().take(4096).collect()
                }
            }
            A::Submit => {
                if let Some(t) = self.tabs.get_mut(self.active) {
                    t.submit()
                }
            }
            A::Burst => {
                if let Some(t) = self.tabs.get_mut(self.active) {
                    for _ in 0..2048 {
                        t.sequence += 1;
                        use std::fmt::Write;
                        let sequence = t.sequence;
                        write!(t.next_line(),
                            "{sequence:06}   local sample   |   你好   |   e\u{301}   |   🚀   |   offline"
                        ).expect("writing a string cannot fail");
                    }
                }
            }
            A::Project => {
                self.project = !self.project;
                self.open.fill(false);
                self.selected = None;
                self.filter.clear();
                self.feed = false;
                self.cursor = self.project.then_some(0);
                self.menu = false;
                return operation::focus("panel-navigation");
            }
            A::Filter(q) => {
                self.menu = false;
                self.filter = q;
                self.cursor = self.visible().first().copied();
                self.feed = false
            }
            A::File(i) => {
                self.menu = false;
                self.feed = false;
                self.cursor = Some(i);
                if folder(i) {
                    self.open[i] = !self.open[i]
                } else {
                    self.selected = Some(i)
                }
                return operation::focus("panel-navigation").chain(self.reveal());
            }
            A::Refresh | A::Events => {
                self.events = matches!(a, A::Events);
                self.detail.clear();
                self.feed = true;
                self.menu = false;
                self.cursor = self.events.then_some(0);
                return operation::focus("panel-navigation");
            }
            A::Event(i) => {
                self.menu = false;
                self.detail = toggle(&self.detail, EVENTS[i]);
                self.cursor = Some(i);
                self.feed = true
            }
            A::Move(down) => {
                let ids = if self.menu || self.feed {
                    vec![0, 1, 2]
                } else {
                    self.visible()
                };
                if let Some(pos) = ids.iter().position(|i| Some(*i) == self.cursor) {
                    self.cursor = Some(
                        ids[if down {
                            (pos + 1) % ids.len()
                        } else {
                            (pos + ids.len() - 1) % ids.len()
                        }],
                    )
                }
            }
            A::Activate => {
                if let Some(i) = self.cursor {
                    return self.update(if self.menu {
                        A::Add(i)
                    } else if self.feed {
                        A::Event(i)
                    } else {
                        A::File(i)
                    });
                }
            }
            _ => {}
        }
        self.reveal()
    }
    fn reveal(&self) -> Task<Msg> {
        if self.menu {
            return Task::none();
        }
        if let Some(i) = self.cursor {
            let y = if self.feed {
                i as f32 / 2.
            } else {
                let items = self.visible();
                items.iter().position(|j| *j == i).unwrap_or_default() as f32
                    / items.len().saturating_sub(1).max(1) as f32
            };
            return operation::snap_to("panel-list", scrollable::RelativeOffset { x: 0., y });
        }
        Task::none()
    }
}
type View<'a> = Element<'a, Msg>;
fn btn<'a>(s: impl Into<String>, a: A, active: bool) -> Button<'a, Msg> {
    button(text(s.into()).size(12))
        .padding([6, 8])
        .on_press(send(a))
        .style(move |_, status| {
            let color = Color::from_rgb8(52, 211, 153);
            button::Style {
                text_color: if active {
                    color
                } else {
                    Color::from_rgb8(212, 220, 224)
                },
                background: Some(
                    color
                        .scale_alpha(if matches!(status, button::Status::Hovered) {
                            0.22
                        } else if active {
                            0.13
                        } else {
                            0.025
                        })
                        .into(),
                ),
                border: Border {
                    radius: 5.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        })
}
fn caption<'a>(s: impl Into<String>) -> Text<'a> {
    text(s.into())
        .font(Font::MONOSPACE)
        .size(11)
        .color(Color::from_rgb8(200, 210, 216))
}
fn wrap(line: &str, cols: usize) -> Vec<String> {
    let mut rows = vec![];
    let mut start = 0;
    let mut width = 0;
    for (i, g) in line.grapheme_indices(true) {
        let cells = g.width();
        if width > 0 && width + cells > cols {
            rows.push(line[start..i].into());
            start = i;
            width = 0
        }
        width += cells;
    }
    rows.push(line[start..].into());
    rows
}
fn grid(t: &Tab, size: Size) -> View<'_> {
    static MEASURE: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("PROBE_OUT").is_some());
    let _span = MEASURE.then(|| ProbeSpan("terminal_grid", Instant::now()));
    let rows = (size.height / 18.) as usize;
    let cols = ((size.width / 8.5) as usize).max(2);
    let mut lines = vec![];
    for s in t.lines.iter().rev() {
        lines.extend(wrap(s, cols).into_iter().rev());
        if lines.len() >= rows {
            break;
        }
    }
    let mut output = column![];
    for s in lines.into_iter().take(rows).rev() {
        let mut line = row![].height(18);
        let mut start = 0;
        for (i, g) in s.grapheme_indices(true) {
            if !g.is_ascii() {
                if start < i {
                    line = line.push(
                        text(s[start..i].to_owned())
                            .size(13)
                            .font(Font::MONOSPACE)
                            .width((i - start) as f32 * 8.5),
                    )
                }
                line = line.push(
                    text(g.to_owned())
                        .size(13)
                        .shaping(text::Shaping::Advanced)
                        .width(g.width() as f32 * 8.5),
                );
                start = i + g.len()
            }
        }
        output = output.push(line.push(text(s[start..].to_owned()).size(13).font(Font::MONOSPACE)))
    }
    output.into()
}
impl State {
    pub fn terminal(&self, embedded: bool) -> View<'_> {
        let mut tabs = row![].spacing(2);
        for (i, t) in self.tabs.iter().enumerate() {
            tabs = tabs
                .push(
                    btn(SHELLS[t.shell], A::Tab(i), i == self.active).width(if embedded {
                        130
                    } else {
                        168
                    }),
                )
                .push(btn("×", A::Close(i), false))
        }
        tabs = tabs
            .push(btn("+", A::Add(0), true))
            .push(btn("⌄", A::Menu, self.menu));
        let bar = row![
            scrollable(tabs)
                .direction(scrollable::Direction::Horizontal(Default::default()))
                .id("term-tabs")
                .width(Fill),
            btn("Sample", A::Burst, false)
        ]
        .spacing(4);
        let mut content = column![bar].spacing(4);
        if self.menu {
            let mut menu = row![].spacing(2);
            for (i, name) in SHELLS.iter().enumerate() {
                menu = menu.push(btn(*name, A::Add(i), self.cursor == Some(i)))
            }
            content = content.push(menu)
        }
        if let Some(t) = self.tabs.get(self.active) {
            let input = text_input("", &t.input)
                .id("term-input")
                .size(13)
                .font(Font::MONOSPACE)
                .on_input(|s| send(A::Input(s)))
                .on_paste(|s| send(A::Input(s)))
                .on_submit(send(A::Submit))
                .style(|theme, status| text_input::Style {
                    background: Color::BLACK.into(),
                    border: Border {
                        color: Color::from_rgb8(52, 211, 153),
                        width: if matches!(status, text_input::Status::Focused { .. }) {
                            1.
                        } else {
                            0.
                        },
                        ..Default::default()
                    },
                    ..text_input::default(theme, status)
                });
            let display =
                mouse_area(responsive(move |size| grid(t, size))).on_press(send(A::Focus));
            content = content.push(
                container(column![display, input])
                    .height(if embedded {
                        iced::Length::Fill
                    } else {
                        iced::Length::Fixed(408.)
                    })
                    .width(Fill)
                    .padding(4)
                    .style(|_| container::background(Color::BLACK)),
            )
        }
        let body = container(content)
            .height(Fill)
            .width(Fill)
            .padding(8)
            .style(|_| container::Style {
                border: Border {
                    color: Color::from_rgba(0., 0.8, 0.6, 0.22),
                    width: 1.,
                    radius: 10.into(),
                },
                ..Default::default()
            });
        if embedded {
            body.into()
        } else {
            container(body).padding(18).into()
        }
    }
    pub fn explorer(&self) -> View<'_> {
        let mut files = column![
            row![
                caption("EXPLORER"),
                space::horizontal(),
                btn(
                    if self.project { "Close" } else { "Open" },
                    A::Project,
                    true
                )
            ]
            .align_y(iced::Center)
        ]
        .spacing(8);
        if self.project {
            files = files.push(
                text_input("Filter files", &self.filter)
                    .size(12)
                    .on_input(|s| send(A::Filter(s))),
            );
            let mut list = column![].spacing(3);
            for i in self.visible() {
                let prefix = if !folder(i) {
                    "    "
                } else if self.open[i] {
                    "− "
                } else {
                    "+ "
                };
                list = list.push(
                    btn(
                        format!(
                            "{}{} {}",
                            prefix,
                            basename(FILES[i].0),
                            if folder(i) { "" } else { FILES[i].1 }
                        ),
                        A::File(i),
                        self.cursor == Some(i) || self.selected == Some(i),
                    )
                    .width(Fill),
                )
            }
            files = files.push(scrollable(list).id("panel-list").height(Fill))
        } else {
            files = files.push(
                container(
                    column![
                        svg(svg::Handle::from_memory(
                            include_bytes!("../icons/FolderOpenLine.svg").as_slice()
                        ))
                        .width(32)
                        .height(32),
                        caption("NO PROJECT OPEN"),
                        caption("Offline sample only"),
                        btn("Open sample", A::Project, true)
                    ]
                    .align_x(iced::Center)
                    .spacing(10),
                )
                .center(Fill),
            )
        }
        files.into()
    }
    pub fn activity(&self) -> View<'_> {
        let mut feed = column![
            caption("ACTIVITY FEED"),
            row![
                btn("Sample", A::Events, true),
                btn("Refresh", A::Refresh, false)
            ]
        ]
        .spacing(7);
        if self.events {
            let mut list = column![].spacing(8);
            for (i, name) in EVENTS.iter().enumerate() {
                list = list.push(
                    btn(
                        *name,
                        A::Event(i),
                        self.cursor == Some(i) || self.detail == *name,
                    )
                    .width(Fill),
                );
                if self.detail == *name {
                    list = list.push(caption(
                        "12:00:00 · LOW\nOffline sample · No action performed",
                    ))
                }
            }
            feed = feed.push(scrollable(list).id("panel-list").height(Fill))
        } else {
            feed = feed.push(container(caption("No activity recorded yet")).center(Fill))
        }
        feed.push(caption(if self.events {
            "3 events logged"
        } else {
            "0 events logged"
        }))
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_reflows_without_splitting_clusters() {
        let s = "a你好e\u{301}👩‍💻";
        assert_eq!(wrap(s, 3), ["a你", "好e\u{301}", "👩‍💻"]);
        assert_eq!(wrap(s, 8), [s]);
        for cols in 2..128 {
            let rows = wrap(s, cols);
            assert_eq!(rows.concat(), s);
            assert!(rows.iter().all(|r| r.width() <= cols));
        }
    }
    #[test]
    fn paste_payload_stays_local_and_bounded() {
        let mut state = State::default();
        let content = "echo 你好 🚀";
        let mut field = text_input::Value::new("echo  🚀");
        field.insert_many(5, text_input::Value::new("你好"));
        let _ = state.update(A::Input(field.to_string()));
        assert!(!state.status().contains(content));
        let _ = state.update(A::Submit);
        assert_eq!(state.tabs[0].lines[0], content);
        let _ = state.update(A::Input("界".repeat(8192)));
        assert_eq!(state.tabs[0].input.chars().count(), 4096);
        let _ = state.update(A::Burst);
        assert_eq!(state.tabs[0].lines.len(), 128);
        assert!(state.tabs[0].lines.back().unwrap().starts_with("002048"));
    }
    #[test]
    fn terminal_bursts_reuse_rows_without_retaining_old_text() {
        let mut state = State::default();
        let _ = state.update(A::Burst);
        let addresses: Vec<_> = state.tabs[0].lines.iter().map(|s| s.as_ptr()).collect();
        let _ = state.update(A::Burst);
        let lines = &state.tabs[0].lines;
        assert_eq!(lines.len(), 128);
        for (i, line) in lines.iter().enumerate() {
            assert_eq!(line.as_ptr(), addresses[i]);
            assert_eq!(
                line,
                &format!(
                    "{:06}   local sample   |   你好   |   e\u{301}   |   🚀   |   offline",
                    3969 + i
                )
            );
        }
    }

    #[test]
    fn tab_close_tracks_active_identity() {
        let mut state = State::default();
        for a in [A::Add(1), A::Add(2), A::Close(0)] {
            let _ = state.update(a);
        }
        assert_eq!(state.tabs[state.active].shell, 2);
        let _ = state.update(A::Close(1));
        assert_eq!(state.tabs[state.active].shell, 1);
        let _ = state.update(A::Close(0));
        assert!(state.tabs.is_empty());
        let _ = state.update(A::Add(0));
        assert_eq!(state.active, 0);
    }
    #[test]
    fn tree_filter_activation_and_activity() {
        let mut state = State::default();
        for a in [A::Project, A::Activate, A::Filter("你好".into())] {
            let _ = state.update(a);
        }
        assert_eq!(state.visible(), [0, 2]);
        for a in [A::Move(true), A::Activate, A::File(0)] {
            let _ = state.update(a);
        }
        assert_eq!(state.selected, Some(2));
        assert_eq!(state.visible(), [0]);
        for a in [A::Events, A::Event(1), A::Event(2)] {
            let _ = state.update(a);
        }
        assert_eq!(state.detail, EVENTS[2]);
        let _ = state.update(A::Event(2));
        assert!(state.detail.is_empty());
        let _ = state.update(A::Refresh);
        assert!(!state.events);
    }
}
