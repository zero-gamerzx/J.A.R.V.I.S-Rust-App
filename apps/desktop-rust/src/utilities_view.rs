use super::utility::{self as u, Action as A};
use super::*;
use Msg::Utility as send;
use iced::widget::{column, row};
type View<'a> = Element<'a, Msg>;
const DIM: Color = Color::from_rgb(0.67, 0.73, 0.76);
pub(super) fn caption<'a>(s: impl Into<String>) -> Text<'a> {
    text(s.into()).font(Font::MONOSPACE).size(12).color(DIM)
}
pub(super) fn title<'a>(s: impl Into<String>, c: Color) -> Text<'a> {
    text(s.into()).size(19).color(c).font(Font {
        weight: iced::font::Weight::Bold,
        ..Font::DEFAULT
    })
}
fn press<'a>(s: impl Into<String>, a: A) -> Button<'a, Msg> {
    button(text(s.into()).size(14))
        .padding([10, 14])
        .on_press(send(a))
        .style(button::text)
}
fn voice_option<'a>(label: &str, action: A, active: bool) -> Button<'a, Msg> {
    let gender = matches!(action, A::Gender(_));
    let content = text(label.to_uppercase())
        .font(Font {
            weight: iced::font::Weight::Bold,
            ..Font::DEFAULT
        })
        .size(if gender { 10 } else { 12 });
    button(container(content).center(Fill))
        .width(Fill)
        .height(if gender { 33 } else { 48 })
        .padding(0)
        .on_press(send(action))
        .style(move |_, status| {
            let accent = Color::from_rgb8(16, 185, 129);
            let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let (bg, fg, edge) = if active && gender {
                (
                    accent.scale_alpha(0.2),
                    Color::from_rgb8(110, 231, 183),
                    accent.scale_alpha(0.4),
                )
            } else if active {
                (Color::WHITE, Color::BLACK, Color::WHITE)
            } else {
                (
                    if hover && !gender {
                        accent.scale_alpha(0.05)
                    } else {
                        Color::BLACK.scale_alpha(0.3)
                    },
                    if hover {
                        Color::WHITE
                    } else {
                        Color::from_rgb8(161, 161, 170)
                    },
                    accent.scale_alpha(if hover { 0.3 } else { 0.1 }),
                )
            };
            button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: Border {
                    color: edge,
                    width: 1.,
                    radius: if gender { 6.into() } else { 8.into() },
                },
                ..Default::default()
            }
        })
}
fn select<'a>(s: impl Into<String>, a: A, active: bool, c: Color) -> Button<'a, Msg> {
    press(s, a).style(move |_, status| button::Style {
        background: Some(
            c.scale_alpha(if active {
                0.17
            } else if matches!(status, button::Status::Hovered) {
                0.1
            } else {
                0.02
            })
            .into(),
        ),
        text_color: if active {
            Color::from_rgb(0.35 + c.r * 0.65, 0.35 + c.g * 0.65, 0.35 + c.b * 0.65)
        } else {
            Color::from_rgb8(222, 230, 234)
        },
        border: Border {
            color: if active {
                c.scale_alpha(0.6)
            } else {
                Color::TRANSPARENT
            },
            width: 1.,
            radius: 8.into(),
        },
        ..Default::default()
    })
}
pub(super) fn panel<'a>(body: impl Into<View<'a>>, opacity: f32) -> Container<'a, Msg> {
    container(body).width(Fill).padding(18).style(move |_| {
        container::Style::default()
            .background(Color::from_rgba(0.012, 0.022, 0.03, opacity))
            .border(Border {
                radius: 14.into(),
                color: Color::WHITE.scale_alpha(if opacity < 0.1 { 0. } else { 0.09 }),
                width: 1.,
            })
    })
}
fn field_border(focus: bool) -> Border {
    Border {
        color: if focus {
            Color::from_rgb8(52, 211, 153)
        } else {
            Color::WHITE.scale_alpha(0.12)
        },
        width: if focus { 2. } else { 1. },
        radius: 10.into(),
    }
}
pub(super) fn editor_style(theme: &Theme, status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Color::BLACK.scale_alpha(0.22).into(),
        placeholder: DIM,
        border: field_border(matches!(status, text_editor::Status::Focused { .. })),
        ..text_editor::default(theme, status)
    }
}
fn input<'a>(hint: &str, v: &'a str, f: fn(String) -> A) -> TextInput<'a, Msg> {
    text_input(hint, v)
        .style(|theme, status| text_input::Style {
            background: Color::BLACK.scale_alpha(0.52).into(),
            placeholder: DIM,
            border: field_border(matches!(status, text_input::Status::Focused { .. })),
            ..text_input::default(theme, status)
        })
        .on_input(move |s| send(f(s)))
        .padding(12)
        .size(15)
}
pub(super) fn nav_icon(bytes: &'static [u8], size: f32, tint: Color) -> Svg<'static> {
    svg(svg::Handle::from_memory(bytes))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(tint) })
}

fn task_surface(c: Color) -> container::Style {
    container::Style::default()
        .background(Color::BLACK.scale_alpha(0.44))
        .border(Border {
            color: c.scale_alpha(0.2),
            width: 1.,
            radius: 12.into(),
        })
}

fn task_nav<'a>(index: usize, c: Color, frozen: bool) -> View<'a> {
    const ICONS: [&[u8]; u::TASKS.len()] = [
        include_bytes!("../icons/LayoutGridLine.svg"),
        include_bytes!("../icons/PanelPulseLine.svg"),
        include_bytes!("../icons/Dashboard2Line.svg"),
        include_bytes!("../icons/UserLine.svg"),
        include_bytes!("../icons/FileTextLine.svg"),
        include_bytes!("../icons/Settings4Line.svg"),
    ];
    let header = row![
        container(nav_icon(ICONS[0], 20., c))
            .padding(9)
            .style(move |_| container::background(c.scale_alpha(0.10))),
        title("TASK MANAGER", c).size(14)
    ]
    .align_y(iced::Center)
    .spacing(12);
    let mut nav = column![
        container(header)
            .width(Fill)
            .padding(16)
            .style(move |_| container::background(c.scale_alpha(0.05))),
        space::vertical().height(4)
    ]
    .spacing(2);
    for (i, name) in u::TASKS.iter().enumerate() {
        let active = index == i;
        let label = if active {
            title(*name, c)
        } else {
            text(*name).color(Color::from_rgb8(161, 161, 170))
        };
        let line = row![
            container(space::horizontal())
                .width(4)
                .height(44)
                .style(move |_| container::background(if active { c } else { Color::TRANSPARENT })),
            container(nav_icon(
                ICONS[i],
                18.,
                c.scale_alpha(if active { 1. } else { 0.55 })
            ))
            .padding(iced::Padding::default().left(12).right(16)),
            label.size(13)
        ]
        .align_y(iced::Center);
        nav = nav.push(
            button(line)
                .width(Fill)
                .padding(0)
                .on_press(send(A::Task(i)))
                .style(move |_, status| {
                    let hover = !frozen
                        && matches!(status, button::Status::Hovered | button::Status::Pressed);
                    button::Style {
                        background: Some(
                            c.scale_alpha(if active {
                                0.15
                            } else if hover {
                                0.06
                            } else {
                                0.
                            })
                            .into(),
                        ),
                        ..button::Style::default()
                    }
                }),
        );
    }
    container(scrollable(nav).height(Fill))
        .width(260)
        .height(Fill)
        .style(move |_| task_surface(c))
        .into()
}

const SETTINGS_ICONS: [&[u8]; u::SECTIONS.len()] = [
    include_bytes!("../icons/UserLine.svg"),
    include_bytes!("../icons/PaletteLine.svg"),
    include_bytes!("../icons/BrainLine.svg"),
    include_bytes!("../icons/Settings4Line.svg"),
    include_bytes!("../icons/Key2Line.svg"),
    include_bytes!("../icons/ShieldCheckLine.svg"),
    include_bytes!("../icons/ShieldKeyholeLine.svg"),
    include_bytes!("../icons/InformationLine.svg"),
];

static SETTINGS_HANDLES: std::sync::LazyLock<[svg::Handle; u::SECTIONS.len()]> =
    std::sync::LazyLock::new(|| SETTINGS_ICONS.map(svg::Handle::from_memory));

fn settings_nav<'a>(index: usize, c: Color, compact: bool) -> View<'a> {
    let badge = container(nav_icon(
        include_bytes!("../icons/PanelBrainLine.svg"),
        28.,
        c,
    ))
    .padding(12)
    .style(move |_| {
        container::Style::default()
            .background(c.scale_alpha(0.1))
            .border(Border {
                width: 1.,
                radius: 12.into(),
                color: c.scale_alpha(0.3),
            })
    });
    let mut items = column![].spacing(4);
    let mut strip = row![].spacing(4);
    for (i, name) in u::SECTIONS.iter().enumerate() {
        let active = index == i;
        let tint = if active {
            c
        } else {
            Color::from_rgb8(161, 161, 170)
        };
        let content = row![
            svg(SETTINGS_HANDLES[i].clone())
                .width(15)
                .height(15)
                .style(move |_, _| svg::Style { color: Some(tint) }),
            title(
                name.to_uppercase(),
                if active { Color::WHITE } else { tint }
            )
            .size(11)
        ]
        .align_y(iced::Center)
        .spacing(10);
        let item = button(content)
            .padding([14, 16])
            .on_press(send(A::Section(i)))
            .style(move |_, status| {
                let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(
                        if active {
                            c.scale_alpha(0.15)
                        } else if hover {
                            Color::WHITE.scale_alpha(0.06)
                        } else {
                            Color::TRANSPARENT
                        }
                        .into(),
                    ),
                    border: Border {
                        width: 1.,
                        radius: 12.into(),
                        color: if active {
                            c.scale_alpha(0.4)
                        } else {
                            Color::TRANSPARENT
                        },
                    },
                    ..Default::default()
                }
            });
        if compact {
            strip = strip.push(item);
        } else {
            items = items.push(item.width(Fill));
        }
    }
    let header = row![
        badge,
        column![
            title("Command\nCenter", Color::WHITE).size(20),
            caption("○  OFFLINE").size(10)
        ]
        .spacing(6)
    ]
    .spacing(16)
    .align_y(iced::Center);
    let content: View = if compact {
        let tabs = scrollable(container(strip).padding(iced::Padding::from(0).bottom(14)))
            .id("settings-strip")
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(5).scroller_width(5),
            ))
            .width(Fill);
        column![header, rule::horizontal(1), tabs]
            .spacing(20)
            .into()
    } else {
        scrollable(column![header, rule::horizontal(1), items].spacing(22))
            .height(Fill)
            .into()
    };
    container(content)
        .width(if compact {
            Fill
        } else {
            iced::Length::Fixed(256.)
        })
        .height(if compact { iced::Length::Shrink } else { Fill })
        .padding(20)
        .style(move |_| {
            container::Style::default()
                .background(Color::BLACK.scale_alpha(0.4))
                .border(Border {
                    width: 1.,
                    radius: 16.into(),
                    color: c.scale_alpha(0.2),
                })
        })
        .into()
}

fn art<'a>(i: usize) -> Svg<'a> {
    let bytes: &'static [u8] = match i {
        0 => include_bytes!("../icons/Ridge.svg"),
        1 => include_bytes!("../icons/Night.svg"),
        _ => include_bytes!("../icons/FixtureQR.svg"),
    };
    static ICONS: [std::sync::OnceLock<svg::Handle>; 3] = [const { std::sync::OnceLock::new() }; 3];
    svg(ICONS[i]
        .get_or_init(|| svg::Handle::from_memory(bytes))
        .clone())
}
struct Graph {
    time: f32,
    memory: bool,
    samples: bool,
}
impl canvas::Program<Msg> for Graph {
    type State = ();
    fn draw(
        &self,
        _: &(),
        r: &iced::Renderer,
        _: &Theme,
        b: iced::Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(r, b.size());
        let w = b.width - 38.;
        let h = b.height - 28.;
        let pt = |x, y| Point::new(24. + x * w, 12. + h * (1. - y));
        let axes = canvas::Path::new(|p| {
            p.move_to(pt(0., 1.));
            p.line_to(pt(0., 0.));
            p.line_to(pt(1., 0.));
        });
        f.stroke(
            &axes,
            canvas::Stroke::default().with_color(DIM.scale_alpha(0.3)),
        );
        if self.samples {
            let curve = canvas::Path::new(|p| {
                for j in 0..=100 {
                    let x = j as f32 / 100.;
                    let t = x * 12. + self.time;
                    let y = if self.memory {
                        0.58 + 0.08 * (0.6 * t).sin() + 0.025 * (3. * t).cos()
                    } else {
                        0.36 + 0.16 * (1.7 * t).cos()
                            + 0.12 * (4.1 * t).sin()
                            + 0.08 * (8. * t).sin()
                    };
                    if j == 0 {
                        p.move_to(pt(x, y))
                    } else {
                        p.line_to(pt(x, y))
                    }
                }
            });
            f.stroke(
                &curve,
                canvas::Stroke::default()
                    .with_width(2.5)
                    .with_color(Color::from_rgb8(52, 211, 153)),
            );
        }
        vec![f.into_geometry()]
    }
}
impl App {
    pub fn utilities(&self) -> View<'_> {
        let s = &self.util;
        let (_, c, _) = self.palette();
        let sample = || {
            select(
                if s.samples {
                    "Hide samples"
                } else {
                    "Samples  F7"
                },
                A::Samples,
                s.samples,
                c,
            )
        };
        let body: View = match self.page {
            "SETTINGS" | "TASK MANAGER" => {
                let settings = self.page == "SETTINGS";
                let (names, index): (&[&str], usize) = if settings {
                    (&u::SECTIONS, s.section)
                } else {
                    (&u::TASKS, s.task)
                };
                let content = if settings {
                    self.settings_view()
                } else {
                    self.task_view()
                };
                let gutter = if settings && self.width >= 760. {
                    24
                } else {
                    4
                };
                let right = scrollable(
                    container(content).width(Fill).padding(
                        iced::Padding::from(4)
                            .top(if settings && self.width >= 1100. && s.section == 0 {
                                0
                            } else {
                                4
                            })
                            .right(gutter),
                    ),
                )
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new()
                        .width(6)
                        .scroller_width(6)
                        .margin(2),
                ))
                .style(ui::scrollbar_style)
                .height(Fill)
                .id("utility-scroll");
                let right: View = if settings {
                    right.into()
                } else {
                    container(right)
                        .width(Fill)
                        .height(Fill)
                        .style(move |_| task_surface(c))
                        .into()
                };
                if self.width < 760. && settings {
                    column![settings_nav(index, c, true), right]
                        .spacing(24)
                        .into()
                } else if self.width < 760. {
                    let n = names.len();
                    column![
                        row![
                            select("<", A::Task((index + n - 1) % n), false, c),
                            space::horizontal(),
                            title(names[index], c),
                            space::horizontal(),
                            select("Next", A::Task((index + 1) % n), false, c)
                        ]
                        .align_y(iced::Center),
                        right
                    ]
                    .spacing(12)
                    .into()
                } else {
                    let sidebar = if settings {
                        settings_nav(index, c, false)
                    } else {
                        task_nav(index, c, self.matrix.is_some())
                    };
                    container(
                        container(
                            row![sidebar, right]
                                .spacing(if settings { 28 } else { 16 })
                                .height(Fill),
                        )
                        .max_width(if settings { 1152. } else { 2200. }),
                    )
                    .center_x(Fill)
                    .into()
                }
            }
            "NOTES" => self.notes_view(),
            "PHONE" => self.phone_view(),
            "GALLERY" => {
                if let Some(i) = s.picture {
                    column![
                        row![
                            title(u::GALLERY[i], c),
                            space::horizontal(),
                            press("Close", A::Cancel)
                        ],
                        container(art(i).width(Fill).height(Fill)).center(Fill),
                        row![
                            press("Previous", A::Picture((i + 2) % 3)),
                            space::horizontal(),
                            caption(format!("{} / 3", i + 1)),
                            space::horizontal(),
                            press("Next", A::Picture((i + 1) % 3))
                        ]
                        .align_y(iced::Center)
                    ]
                    .spacing(14)
                    .into()
                } else {
                    let mut cards = column![].spacing(14);
                    if s.samples {
                        for i in 0..3 {
                            cards = cards.push(
                                button(
                                    column![art(i).width(Fill).height(210), text(u::GALLERY[i])]
                                        .spacing(8),
                                )
                                .style(button::text)
                                .on_press(send(A::Picture(i)))
                                .width(Fill),
                            );
                        }
                    } else {
                        cards = cards.push(
                            container(
                                column![
                                    nav_icon(include_bytes!("../icons/ImageLine.svg"), 32., DIM),
                                    caption("NO ARTIFACTS FOUND")
                                ]
                                .spacing(14)
                                .align_x(iced::Center),
                            )
                            .center_x(Fill)
                            .center_y(300),
                        );
                    }
                    let count = caption(if s.samples {
                        "3 ARTIFACTS"
                    } else {
                        "0 ARTIFACTS"
                    })
                    .size(10);
                    let heading = row![
                        nav_icon(include_bytes!("../icons/ImageLine.svg"), 22., c),
                        column![
                            title("VISUAL VAULT", c).size(14),
                            caption("GENERATED BY JARVIS").size(10)
                        ]
                        .spacing(3),
                    ]
                    .spacing(12)
                    .align_y(iced::Center);
                    let header: View = if self.width < 600. {
                        column![
                            heading,
                            row![count, space::horizontal(), sample()].align_y(iced::Center)
                        ]
                        .spacing(6)
                        .into()
                    } else {
                        row![heading, space::horizontal(), count, sample()]
                            .spacing(14)
                            .align_y(iced::Center)
                            .into()
                    };
                    column![
                        header,
                        rule::horizontal(1),
                        scrollable(cards).id("utility-scroll").height(Fill)
                    ]
                    .spacing(20)
                    .into()
                }
            }
            _ => {
                let apps = s.apps();
                let mut grid = column![].spacing(10);
                if apps.is_empty() {
                    grid = grid.push(
                        container(caption("No Apps Found."))
                            .center_x(Fill)
                            .padding(34),
                    );
                }
                for chunk in apps.chunks(((self.width - 64.) / 225.).floor().max(1.) as usize) {
                    let mut line = row![].spacing(12);
                    for name in chunk {
                        line = line.push(panel(
                            column![title(name, c), caption("OFFLINE SAMPLE")].spacing(8),
                            0.55,
                        ));
                    }
                    grid = grid.push(line);
                }
                let header = row![
                    nav_icon(include_bytes!("../icons/LayoutGridLine.svg"), 22., c),
                    column![
                        title("SYSTEM APPLICATIONS", c).size(16),
                        caption("INDEXED SOFTWARE LIBRARY").size(10)
                    ]
                    .width(Fill),
                    caption(format!("{} FOUND", apps.len())).color(c),
                    sample()
                ]
                .spacing(12)
                .align_y(iced::Center);
                column![header, rule::horizontal(1)]
                    .push(s.samples.then(|| {
                        input("Search applications…", &s.app_search, A::AppSearch).id("search")
                    }))
                    .push(scrollable(grid).id("utility-scroll").height(Fill))
                    .spacing(16)
                    .into()
            }
        };
        let wrap = column![body].push((!s.notice.is_empty()).then(|| {
            text(s.notice)
                .size(15)
                .color(Color::from_rgb8(255, 202, 117))
        }));
        let surface = if self.page == "TASK MANAGER" {
            container(wrap).width(Fill)
        } else if self.page == "Apps" {
            panel(wrap, 0.5).padding(if self.width < 600. { 12 } else { 32 })
        } else if self.page == "GALLERY" {
            container(wrap)
                .width(Fill)
                .padding(if self.width < 600. { 18 } else { 32 })
                .style(move |_| {
                    container::Style::default()
                        .background(Color::from_rgba(0.07, 0.075, 0.085, 0.4))
                        .border(Border {
                            width: 1.,
                            radius: 12.into(),
                            color: c.scale_alpha(0.2),
                        })
                })
        } else {
            panel(
                wrap,
                if matches!(self.page, "SETTINGS" | "PHONE" | "NOTES") {
                    0.06
                } else {
                    0.43
                },
            )
        };
        container(surface.height(Fill))
            .padding(if self.width < 600. { 5 } else { 16 })
            .height(Fill)
            .into()
    }
    fn task_view(&self) -> View<'_> {
        let s = &self.util;
        let c = self.palette().1;
        let mut col = column![
            container(
                input(
                    &format!("Search {}...", u::TASKS[s.task]),
                    &s.search,
                    A::Search
                )
                .width(400)
                .id("search")
            )
            .center_x(Fill),
            row![
                title(u::TASKS[s.task].to_uppercase(), c).size(if self.width < 760. {
                    18
                } else {
                    24
                }),
                space::horizontal(),
                select(
                    if s.samples {
                        "Hide samples"
                    } else {
                        "Samples  F7"
                    },
                    A::Samples,
                    s.samples,
                    c
                )
            ]
            .align_y(iced::Center)
        ]
        .spacing(18);
        if s.task == 1 {
            for memory in [false, true] {
                col = col
                    .push(
                        container(
                            title(
                                if memory {
                                    "MEMORY USAGE"
                                } else {
                                    "CPU PERFORMANCE"
                                },
                                c,
                            )
                            .size(16),
                        )
                        .padding(iced::Padding::default().top(16)),
                    )
                    .push(panel(
                        canvas(Graph {
                            memory,
                            time: self.hud.pose.unwrap_or(self.t),
                            samples: s.samples,
                        })
                        .width(Fill)
                        .height(129),
                        0.52,
                    ));
            }
        } else {
            if s.task == 0 {
                col = col.push(caption("RUN TASK   /   UNAVAILABLE IN PREVIEW"));
            }
            // Share the Electron column proportions between headings and sample rows.
            let columns: &[(&str, u16)] = match s.task {
                0 => &[
                    ("NAME", 3),
                    ("STATUS", 1),
                    ("CPU", 1),
                    ("MEMORY", 1),
                    ("DISK", 1),
                    ("NETWORK", 1),
                ],
                2 => &[
                    ("NAME", 1),
                    ("PUBLISHER / COMMAND", 2),
                    ("STATUS (LOCATION)", 2),
                ],
                3 => &[("LOGGED IN USERS", 1)],
                4 => &[
                    ("NAME", 2),
                    ("PID", 1),
                    ("STATUS", 1),
                    ("USER", 1),
                    ("MEMORY", 2),
                ],
                _ => &[("NAME", 2), ("PID", 1), ("STATUS", 1), ("START MODE", 1)],
            };
            let compact = self.width < 960.;
            let cells = |values: Vec<String>, heading: bool| {
                let mut line = row![].spacing(16);
                for ((_, weight), value) in columns.iter().zip(values) {
                    let label = caption(value);
                    line = line.push(
                        if heading { label.color(c) } else { label }
                            .width(iced::Length::FillPortion(*weight)),
                    );
                }
                line.width(Fill)
            };
            if !compact || s.task == 3 {
                let labels = columns.iter().map(|(name, _)| name.to_string()).collect();
                col = col.push(
                    container(cells(labels, true))
                        .padding([12, 14])
                        .width(Fill)
                        .style(move |_| {
                            container::Style::default().background(c.scale_alpha(0.06))
                        }),
                );
            } else if !s.samples {
                col = col.push(
                    caption(
                        columns
                            .iter()
                            .map(|(name, _)| *name)
                            .collect::<Vec<_>>()
                            .join("  ·  "),
                    )
                    .color(c),
                );
            }
            if s.samples {
                for i in 0..36 {
                    let name = format!("{} {i:02}", ["Renderer", "Studio", "Service"][i % 3]);
                    if !super::utility_rules::contains(&name, &s.search) {
                        continue;
                    }
                    let pid = (400 + i).to_string();
                    let memory = format!("{} MB", 512 - i * 10);
                    let values = match s.task {
                        0 => vec![
                            name,
                            "Running".into(),
                            format!("{}%", i % 8),
                            memory,
                            "0".into(),
                            "0".into(),
                        ],
                        2 => vec![name, "Preview".into(), "Disabled".into()],
                        3 => vec![format!("{name} · Local sample")],
                        4 => vec![name, pid, "Running".into(), "Demo".into(), memory],
                        _ => vec![name, pid, "Stopped".into(), "Manual".into()],
                    };
                    if compact {
                        let lines = columns
                            .iter()
                            .zip(values)
                            .map(|((label, _), value)| format!("{label}  {value}"))
                            .collect::<Vec<_>>();
                        col = col.push(caption(lines.join("\n")));
                    } else {
                        col =
                            col.push(container(cells(values, false)).width(Fill).padding([0, 14]));
                    }
                }
            }
        }
        container(col).width(Fill).padding(12).into()
    }
    fn notes_view(&self) -> View<'_> {
        let s = &self.util;
        let c = self.palette().1;
        let narrow = self.width < 700.;
        let mut list = column![
            row![
                title("MEMORY BANK", c),
                space::horizontal(),
                select("+", A::New, true, c)
            ]
            .align_y(iced::Center),
            caption(format!("{} ITEMS   /   SESSION ONLY", s.notes.len())),
            rule::horizontal(1)
        ]
        .spacing(12);
        if s.notes.is_empty() {
            list = list.push(caption("No memories saved.\nClick + or ask JARVIS."));
        }
        for (i, (name, _)) in s.notes.iter().enumerate() {
            list = list.push(select(name, A::Select(i), s.selected == Some(i), c).width(Fill));
        }
        let left = panel(scrollable(list).height(Fill), 0.54).height(Fill);
        let right: View = if s.editing {
            column![
                row![
                    input("ENTER NOTE TITLE…", &s.title, A::Title).id("note-title"),
                    press("Cancel", A::Cancel)
                ],
                text_editor(&s.body)
                    .style(editor_style)
                    .placeholder("Write your note in Markdown…")
                    .on_action(|v| send(A::Body(v)))
                    .height(Fill)
                    .padding(16),
                container(select("SAVE TO MEMORY   F7", A::Save, true, c)).align_right(Fill)
            ]
            .spacing(12)
            .into()
        } else if let Some(i) = s.selected {
            let (name, b) = &s.notes[i];
            column![
                row![
                    press("Back", A::Cancel),
                    press("Edit", A::Edit),
                    press("Delete", A::Delete)
                ],
                title(name, c),
                scrollable(text(b)).height(Fill)
            ]
            .spacing(18)
            .into()
        } else {
            container(caption("SELECT A DATA NODE OR CREATE NEW"))
                .center(Fill)
                .into()
        };
        if narrow {
            if s.editing || s.selected.is_some() {
                right
            } else {
                left.into()
            }
        } else {
            row![left.width(280), panel(right, 0.43).height(Fill)]
                .spacing(16)
                .into()
        }
    }
    fn phone_view<'a>(&'a self) -> View<'a> {
        let s = &self.util;
        let c = self.palette().1;
        if !s.phone {
            let add = button(
                container(
                    column![
                        container(text("+").size(38)).center(64).style(|_| {
                            container::Style::default()
                                .background(Color::BLACK.scale_alpha(0.7))
                                .border(Border {
                                    radius: 32.into(),
                                    ..Default::default()
                                })
                        }),
                        caption("NEW DEVICE")
                    ]
                    .spacing(14)
                    .align_x(iced::Center),
                )
                .center_x(210)
                .center_y(if self.width < 650. { 208 } else { 332 }),
            )
            .on_press(send(A::Phone))
            .style(move |_, status| button::Style {
                background: Some(Color::BLACK.scale_alpha(0.16).into()),
                border: Border {
                    radius: 38.into(),
                    color: if matches!(status, button::Status::Hovered) {
                        c
                    } else {
                        Color::WHITE.scale_alpha(0.16)
                    },
                    width: 2.,
                },
                text_color: Color::WHITE,
                ..Default::default()
            });
            return container(
                column![
                    svg(svg::Handle::from_memory(
                        include_bytes!("../icons/PanelHistoryLine.svg").as_slice()
                    ))
                    .width(42)
                    .height(42),
                    title("N E U R A L   A R C H I V E", Color::WHITE).size(if self.width < 650. {
                        21.
                    } else {
                        36.
                    }),
                    caption("SELECT A TARGET DEVICE FOR UPLINK").color(c),
                    space::vertical().height(28),
                    add
                ]
                .spacing(14)
                .align_x(iced::Center),
            )
            .center(Fill)
            .into();
        }
        let heading = panel(
            row![
                container(
                    svg(svg::Handle::from_memory(
                        include_bytes!("../icons/Android.svg").as_slice()
                    ))
                    .width(24)
                    .height(24)
                    .style(move |_, _| svg::Style { color: Some(c) })
                )
                .center(50)
                .style(move |_| container::Style::default()
                    .background(c.scale_alpha(0.08))
                    .border(Border {
                        color: c.scale_alpha(0.3),
                        width: 1.,
                        radius: 12.into()
                    })),
                space::horizontal().width(16),
                column![
                    title("Device Uplink", Color::WHITE).size(18),
                    caption("TCP/IP CONFIGURATION").size(10).color(c)
                ],
                space::horizontal(),
                press("Back", A::Phone)
            ]
            .align_y(iced::Center),
            0.70,
        )
        .padding(if self.width < 600. { 14 } else { 25 });
        let field = |label: &'static str, icon: &'static [u8], entry: TextInput<'a, Msg>| {
            column![
                title(label, c).size(12),
                iced::widget::stack![
                    entry.padding(iced::Padding::from(19).left(52)),
                    container(nav_icon(icon, 20., c))
                        .padding(iced::Padding::from(0).left(20))
                        .center_y(Fill)
                ]
            ]
            .spacing(12)
        };
        let form = panel(
            column![
                field(
                    "Target IP Address",
                    include_bytes!("../icons/WifiLine.svg"),
                    input("192.168.1.xxx", &s.address, A::Address).id("phone-ip")
                ),
                field(
                    "Target Port",
                    include_bytes!("../icons/LinkM.svg"),
                    input("5555", &s.port, A::Port)
                ),
                button(
                    container(text("ESTABLISH CONNECTION").font(Font::MONOSPACE).size(15))
                        .center_x(Fill)
                )
                .width(Fill)
                .padding(21)
                .on_press(send(A::Notice("Offline preview • connection unavailable")))
                .style(move |_, _| button::Style {
                    background: Some(c.into()),
                    text_color: Color::BLACK,
                    border: Border {
                        radius: 10.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                })
            ]
            .spacing(33.5),
            0.72,
        )
        .padding(32);
        let left = column![heading, form].spacing(24);
        let intro = column![
            row![
                nav_icon(include_bytes!("../icons/TerminalBoxLine.svg"),28.,c),
                title("FIRST-TIME SETUP PROTOCOL",c).size(17)
            ].spacing(16).align_y(iced::Center),
            text("Wireless ADB requires the device's TCP/IP daemon to be initialized via USB first. Follow these steps to prepare your device for remote uplink.")
                .font(Font::MONOSPACE).size(14).line_height(1.6).color(DIM)
        ].spacing(32);
        let mut steps = column![intro].spacing(44);
        for (i,(label,body)) in [
            ("ENABLE USB DEBUGGING","Go to Settings > Developer Options on your Android and enable USB Debugging. If hidden, tap Build Number 7 times in About Phone."),
            ("PHYSICAL LINK","Connect the device to this PC via USB cable. Only accept the USB debugging prompt on your phone if you trust this computer."),
            ("START THE DAEMON","Open your PC's Command Prompt or Terminal to start the daemon. This offline preview cannot execute commands."),
            ("SEVER CABLE & CONNECT","Disconnect the USB cable and enter the device’s Wi-Fi IP address. Device connections are unavailable in this offline build.")
        ].iter().enumerate() {
            let final_step=i==3;
            let number=container(text((i+1).to_string()).size(13).color(if final_step {Color::BLACK}else{c}))
                .center(32).style(move |_|container::Style::default()
                    .background(if final_step{c}else{c.scale_alpha(0.16)})
                    .border(Border{radius:16.into(),color:c.scale_alpha(0.5),width:1.}));
            let mut detail=column![
                title(*label,Color::WHITE).size(15),
                text(*body).font(Font::MONOSPACE).size(12).line_height(1.6).color(DIM)
            ].spacing(9);
            if i==2 {
                let copy=button(nav_icon(include_bytes!("../icons/FileCopyLine.svg"),18.,c))
                    .padding(5).style(button::text).on_press(send(A::CopyCommand));
                detail=detail.push(panel(row![
                    caption(u::ADB_COMMAND).size(14).color(c).width(Fill),
                    iced::widget::tooltip(copy,"Copy command",iced::widget::tooltip::Position::Top)
                ].align_y(iced::Center),0.95).padding([13,17]));
            }
            steps=steps.push(row![number,detail].spacing(20));
        }
        let watermark = nav_icon(
            include_bytes!("../icons/TerminalLine.svg"),
            240.,
            Color::WHITE,
        )
        .opacity(0.05_f32);
        let guide = panel(
            iced::widget::stack![steps, container(watermark).align_right(Fill)],
            1.,
        )
        .padding(if self.width < 650. { 18 } else { 41 })
        .style(move |_| {
            container::Style::default()
                .background(Color::BLACK)
                .border(Border {
                    width: 1.,
                    radius: 16.into(),
                    color: c.scale_alpha(0.2),
                })
        });
        let fields: View = if self.width < 1024. {
            column![left, guide].spacing(24).into()
        } else {
            row![left.width(((self.width - 96.) / 3.).min(448.)), guide]
                .spacing(32)
                .into()
        };
        scrollable(
            container(
                container(fields)
                    .max_width(((self.width - 96.) * 5. / 6. + 32.).clamp(320., 1152.)),
            )
            .padding([15, 0])
            .center_x(Fill),
        )
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(6)
                .scroller_width(6)
                .margin(2),
        ))
        .style(ui::scrollbar_style)
        .height(Fill)
        .id("utility-scroll")
        .into()
    }
}
impl App {
    fn settings_view<'a>(&'a self) -> View<'a> {
        let s = &self.util;
        let p = &s.prefs;
        let (theme, c, _) = self.palette();
        let spacious = self.width >= 1100.;
        let heading = |label| title(label, Color::WHITE).size(15);
        let card = |body: View<'a>| {
            container(body)
                .width(Fill)
                .padding(if spacious { 32 } else { 18 })
                .style(move |_| {
                    container::Style::default()
                        .background(Color::BLACK.scale_alpha(p.glass as f32 / 100.))
                        .border(Border {
                            radius: 16.into(),
                            width: 1.,
                            color: c.scale_alpha(0.2),
                        })
                })
        };
        let mut col = column![]
            .spacing(if spacious && s.section == 0 { 30 } else { 24 })
            .width(Fill);
        match s.section {
            0 => {
                let words = super::utility_rules::count(&s.persona.text());
                col = col
                    .push(card(
                        column![
                            row![heading("AI Personality Matrix").width(Fill), caption(format!("{words} / 150 WORDS"))].spacing(8),
                            text_editor(&s.persona)
                                .style(editor_style)
                                .height(if spacious { 136 } else { 128 })
                                .padding(12)
                                .placeholder("Define who JARVIS is. Example: 'You are a sassy, highly technical assistant...'")
                                .on_action(|a| send(A::Persona(a)))
                        ]
                        .spacing(20)
                        .into(),
                    ))
                    .push(container(card(
                        column![
                            heading("User Designation"),
                            input("Enter operator name...", &p.designation, A::Name)
                        ]
                        .spacing(20)
                        .into(),
                    )).max_width(if spacious {408.} else {f32::INFINITY}));
                let mut voices = row![].spacing(12);
                for i in if s.female { 3..5 } else { 0..3 } {
                    voices = voices.push(voice_option(u::VOICES[i], A::Voice(i), i == p.voice));
                }
                col = col.push(card(
                    column![
                        container(heading("OS Voice Profile"))
                            .padding(iced::Padding::default().bottom(12)),
                        row![
                            voice_option("Male voices", A::Gender(false), !s.female),
                            voice_option("Female voices", A::Gender(true), s.female)
                        ]
                        .spacing(8),
                        voices
                    ]
                    .spacing(12)
                    .into(),
                ));
                let mut tabs = column![
                    row![
                        heading("Navigation Modules").width(Fill),
                        caption("TOGGLE VISIBILITY")
                    ],
                    rule::horizontal(1)
                ]
                .spacing(20);
                let columns = if spacious {
                    3
                } else if self.width >= 760. {
                    2
                } else {
                    1
                };
                for (r, group) in shell::TABS[3..9].chunks(columns).enumerate() {
                    let mut line = row![].spacing(12);
                    for (j, &name) in group.iter().enumerate() {
                        let i = r * columns + j;
                        let visible = !p.hidden[i];
                        let toggle = toggler(visible)
                            .label(name)
                            .text_size(12)
                            .on_toggle(move |_| send(A::Tab(i)))
                            .style(move |theme, status| {
                                let mut style = toggler::default(theme, status);
                                if visible {
                                    style.background = c.into();
                                }
                                style
                            });
                        line =
                            line.push(container(toggle).width(Fill).padding(12).style(move |_| {
                                container::Style::default()
                                    .background(if visible {
                                        c.scale_alpha(0.10)
                                    } else {
                                        Color::BLACK.scale_alpha(0.25)
                                    })
                                    .border(Border {
                                        color: c.scale_alpha(if visible { 0.32 } else { 0.08 }),
                                        width: 1.,
                                        radius: 9.into(),
                                    })
                            }));
                    }
                    tabs = tabs.push(line);
                }
                col = col.push(card(tabs.into()));
            }
            1 => {
                let wide = self.width >= 1200.;
                let heading = title("Appearance & Customization", Color::WHITE).size(18);
                let reset = press("Reset Defaults", A::Preset(0))
                    .padding([7, 16])
                    .style(|_, status| button::Style {
                        background: Some(
                            Color::BLACK
                                .scale_alpha(if matches!(status, button::Status::Hovered) {
                                    0.55
                                } else {
                                    0.35
                                })
                                .into(),
                        ),
                        text_color: Color::WHITE.scale_alpha(0.9),
                        border: Border {
                            color: Color::WHITE.scale_alpha(
                                if matches!(status, button::Status::Hovered) {
                                    0.28
                                } else {
                                    0.14
                                },
                            ),
                            width: 1.,
                            radius: 10.into(),
                        },
                        ..Default::default()
                    });
                let label = caption("READY-MADE THEME PRESETS");
                let current = caption(format!("CURRENT: {}", theme.to_uppercase())).color(c);
                let subtitle = caption(
                    "Customize software themes, HUD neon accents, background tones, and glassmorphic effects.",
                );
                col = if wide {
                    col.spacing(16)
                        .push(
                            column![
                                row![
                                    nav_icon(SETTINGS_ICONS[1], 22., c),
                                    heading.width(Fill),
                                    reset
                                ]
                                .spacing(10)
                                .align_y(iced::Center),
                                subtitle
                            ]
                            .spacing(2),
                        )
                        .push(iced::widget::rule::horizontal(1))
                        .push(row![label.width(Fill), current])
                } else {
                    col.push(heading).push(reset).push(label).push(current)
                };
                let mut presets = row![].spacing(16);
                for (i, (name, tint, background)) in shell::THEMES.iter().enumerate() {
                    let selected = !p.custom && self.shell.theme == i;
                    let tint = *tint;
                    let swatch = |tone| {
                        container(space::horizontal())
                            .width(20)
                            .height(20)
                            .style(move |_| {
                                container::Style::default().background(tone).border(Border {
                                    radius: 10.into(),
                                    width: 1.,
                                    color: Color::WHITE.scale_alpha(0.2),
                                })
                            })
                    };
                    let badge = text(["⚡", "🪷", "❄️"][i])
                        .size(24)
                        .shaping(text::Shaping::Advanced);
                    let subtitle = [
                        "Emerald Protocol (Default)",
                        "Gateway Orange & Horizon Blue",
                        "Frost Silver & Steel Blue",
                    ][i];
                    let status = container(
                        text(if selected { "✓" } else { "" })
                            .size(14)
                            .color(Color::BLACK),
                    )
                    .center(24)
                    .style(move |_| {
                        container::Style::default()
                            .background(if selected { tint } else { Color::TRANSPARENT })
                            .border(Border {
                                radius: 12.into(),
                                ..Default::default()
                            })
                    });
                    let tile = button(
                        column![
                            row![badge,column![title(*name,Color::WHITE).size(14),caption(subtitle).size(10)].spacing(3).width(Fill),status]
                                .align_y(iced::Center).spacing(12),
                            text([
                                "Autonomous neural network green with cybernetic cyan secondary accents.",
                                "Warm gateway orange with horizon blue, inspired by Sarvam AI's blue-to-orange brand spectrum.",
                                "Icy frost silver on true black with cool steel blue accents. Clean, minimal, and elegant."
                            ][i]).size(12).line_height(1.6)
                                .height(if wide {iced::Length::Fixed(40.)} else {iced::Length::Shrink})
                                .color(Color::from_rgb8(161,161,170)),
                            column![rule::horizontal(1),row![
                                caption("PALETTE").size(10),
                                swatch(tint),swatch(u::color(u::SECONDARY[i])),swatch(*background)
                            ].align_y(iced::Center).spacing(8)].spacing(8)
                        ].spacing(if wide {22} else {13}),
                    )
                    .padding(20)
                    .width(Fill)
                    .on_press(send(A::Preset(i)))
                    .style(move |_, status| button::Style {
                        background: Some(
                            if selected {
                                tint.scale_alpha(0.08)
                            } else {
                                Color::BLACK.scale_alpha(0.5)
                            }
                            .into(),
                        ),
                        text_color: Color::WHITE,
                        border: Border {
                            radius: 14.into(),
                            width: 1.,
                            color: if selected || matches!(status, button::Status::Hovered) {
                                tint
                            } else {
                                Color::WHITE.scale_alpha(0.14)
                            },
                        },
                        ..Default::default()
                    });
                    if !wide {
                        col = col.push(tile);
                    } else {
                        presets = presets.push(tile);
                        if i % 2 == 1 {
                            col = col.push(presets);
                            presets = row![].spacing(16);
                        }
                    }
                }
                if wide && shell::THEMES.len() % 2 == 1 {
                    col = col.push(presets.push(iced::widget::Space::new().width(Fill)));
                }
                let picker = |secondary: bool| {
                    let label = if secondary {
                        "Secondary Neon Accent"
                    } else {
                        "Primary Neon Accent"
                    };
                    let rgb = if secondary {
                        self.secondary()
                    } else {
                        let [r, g, b, _] = c.into_rgba8();
                        u32::from_be_bytes([0, r, g, b])
                    };
                    let mut group = column![
                        row![
                            title(label, Color::WHITE).size(12).width(Fill),
                            caption(format!("#{rgb:06X}")).color(u::color(rgb))
                        ]
                        .spacing(6)
                    ]
                    .spacing(12);
                    for chunk in u::SWATCHES.chunks(if wide { 8 } else { 4 }) {
                        let mut line = row![].spacing(8);
                        for &i in chunk {
                            let tint = u::color(u::COLORS[i]);
                            let selected = rgb == u::COLORS[i];
                            let action = if secondary {
                                A::Secondary(i)
                            } else {
                                A::Accent(i)
                            };
                            line =
                                line.push(
                                    button(
                                        container(text(if selected { "✓" } else { "" }).size(15))
                                            .center(32),
                                    )
                                    .padding(0)
                                    .on_press(send(action))
                                    .style(move |_, status| button::Style {
                                        background: Some(tint.into()),
                                        text_color: Color::BLACK,
                                        border: Border {
                                            radius: 8.into(),
                                            width: if selected
                                                || matches!(status, button::Status::Hovered)
                                            {
                                                2.
                                            } else {
                                                0.
                                            },
                                            color: Color::WHITE,
                                        },
                                        ..Default::default()
                                    }),
                                );
                        }
                        group = group.push(line);
                    }
                    group.width(Fill)
                };
                let mut colors =
                    column![title("Custom Color Palette", Color::WHITE).size(15)].spacing(28);
                colors = if wide {
                    colors.push(row![picker(false), picker(true)].spacing(24))
                } else {
                    colors.push(picker(false)).push(picker(true))
                };
                colors = colors.push(caption("BACKGROUND TONE"));
                let mut tones = row![].spacing(8);
                for (i, t) in [
                    "Obsidian Black",
                    "Midnight Navy",
                    "Dark Carbon",
                    "Pitch Black",
                ]
                .iter()
                .enumerate()
                {
                    let i = [0, 4, 5, 2][i];
                    let tone = select(
                        *t,
                        A::Background(i),
                        self.palette().2 == u::color(u::BACKS[i]),
                        c,
                    );
                    if wide {
                        tones = tones.push(tone.width(Fill));
                    } else {
                        colors = colors.push(tone);
                    }
                }
                if wide {
                    colors = colors.push(tones);
                }
                colors = colors
                    .push(caption(format!("Panel opacity   {}%", p.glass)))
                    .push(slider(30..=95, p.glass, |v| send(A::Glass(v))));
                col = col.push(card(colors.into()));
            }
            2 => {
                let parameter = |name, value: String, help| {
                    column![
                        row![heading(name).width(Fill), caption(value).color(c)].spacing(8),
                        caption(help)
                    ]
                    .spacing(4)
                };
                col = col.push(card(
                    column![
                        heading("AI Brain Parameters"),
                        rule::horizontal(1),
                        parameter(
                            "Creativity (Temperature)",
                            format!("{:.2}", p.temperature as f32 / 100.),
                            "Low = Strict/Analytical, High = Creative"
                        ),
                        slider(0..=200, p.temperature, |v| send(A::Temperature(v))),
                        parameter(
                            "Response Length (Max Tokens)",
                            p.tokens.to_string(),
                            "Limit how much JARVIS can output at once"
                        ),
                        slider(256..=8192, p.tokens, |v| send(A::Tokens(v))).step(256u16)
                    ]
                    .spacing(20)
                    .into(),
                ))
            }
            3 => {
                let behavior = card(
                    column![
                        heading("App Behaviors"),
                        rule::horizontal(1),
                        column![
                            checkbox(self.shell.pinned)
                                .label("Always on Top")
                                .on_toggle(|_| Msg::Shell(shell::Action::Pin)),
                            caption("Keep JARVIS above other windows")
                        ]
                        .spacing(5),
                        column![
                            checkbox(p.auto_start)
                                .label("Auto-Start")
                                .on_toggle(|v| send(A::AutoStart(v))),
                            caption("Saved preference only. Windows startup stays unchanged.")
                        ]
                        .spacing(5)
                    ]
                    .spacing(20)
                    .into(),
                );
                let audio = card(
                    column![
                        heading("Audio & Storage"),
                        rule::horizontal(1),
                        column![
                            checkbox(p.sounds)
                                .label("UI Sound Effects")
                                .on_toggle(|v| send(A::Sounds(v))),
                            caption("Preference only")
                        ]
                        .spacing(5),
                        column![
                            heading("Storage Path"),
                            caption(if p.storage_path.is_empty() {
                                "Default directory"
                            } else {
                                &p.storage_path
                            }),
                            caption("Imported preference · Session notes stay in memory")
                        ]
                        .spacing(5)
                    ]
                    .spacing(20)
                    .into(),
                );
                col = if spacious {
                    col.push(row![behavior, audio].spacing(24))
                } else {
                    col.push(behavior).push(audio)
                };
            }
            4 => {
                let save = button(text("SAVE ALL KEYS").size(12))
                    .padding([10, 16])
                    .style(|_, _| button::Style {
                        background: Some(Color::WHITE.scale_alpha(0.8).into()),
                        text_color: Color::BLACK,
                        border: Border {
                            radius: 8.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    });
                let warning = container(column![
                    caption("LOCAL MODE · EXTERNAL API KEYS DISABLED").color(Color::from_rgb8(252,211,77)),
                    caption("Local chat and translation use Ollama on this computer. The fields below are for display only. Do not enter real keys.")
                ].spacing(6)).padding(14).width(Fill).style(|_| {
                    let amber = Color::from_rgb8(245,158,11);
                    container::Style::default().background(amber.scale_alpha(0.1))
                        .border(Border {radius:12.into(),width:1.,color:amber.scale_alpha(0.3)})
                });
                let mut fields = column![
                    row![heading("External API Endpoints").width(Fill), save].align_y(iced::Center),
                    warning
                ]
                .spacing(20);
                let mut providers = column![].spacing(4);
                for (i, provider) in [
                    "Google AI Studio / Gemini Core",
                    "Groq Fast Inferencing",
                    "OpenAI API Key",
                    "Anthropic Claude",
                    "OpenRouter Multi-Model",
                    "DeepSeek API Key",
                    "Tavily Search Engine",
                    "xAI Grok",
                    "HuggingFace Token",
                ]
                .iter()
                .enumerate()
                {
                    let label = text(*provider)
                        .size(12)
                        .color(Color::from_rgb8(212, 212, 216));
                    let field = text_input(
                        [
                            "AIza…",
                            "gsk_…",
                            "sk-proj-…",
                            "sk-ant-…",
                            "sk-or-v1-…",
                            "sk-…",
                            "tvly-…",
                            "xai-…",
                            "hf_…",
                        ][i],
                        &s.keys[i],
                    )
                    .secure(true)
                    .padding([7, 12])
                    .size(12)
                    .on_input(move |v| send(A::Token(i, v)))
                    .style(|t, status| text_input::Style {
                        background: Color::BLACK.scale_alpha(0.5).into(),
                        border: field_border(matches!(status, text_input::Status::Focused { .. })),
                        ..text_input::default(t, status)
                    });
                    let entry: View = if spacious {
                        row![label.width(260), field]
                            .spacing(10)
                            .align_y(iced::Center)
                            .into()
                    } else {
                        column![label, field].spacing(7).into()
                    };
                    providers = providers
                        .push(container(entry).padding(12))
                        .push(rule::horizontal(1));
                }
                fields = fields
                    .push(
                        scrollable(providers)
                            .direction(scrollable::Direction::Vertical(
                                scrollable::Scrollbar::new()
                                    .width(6)
                                    .scroller_width(6)
                                    .margin(2),
                            ))
                            .style(ui::scrollbar_style)
                            .height(if spacious { 500 } else { 360 }),
                    )
                    .push(
                    panel(caption("Privacy · These sample fields are cleared when you leave Settings. No keys are saved or sent to a provider."),0.45)
                );
                col = col.push(card(fields.into()));
            }
            5 => {
                col = col.push(card(
                    column![
                        heading("Autonomous Tool Permissions"),
                        caption("Ungranted tools require confirmation."),
                        text("No registered tools detected.")
                    ]
                    .spacing(20)
                    .into(),
                ))
            }
            6 => {
                let denied = A::Notice("Access denied");
                let pin = input("PIN", &s.pin, A::Pin)
                    .width(128)
                    .secure(true)
                    .on_submit(send(denied.clone()));
                let unlock = press("Unlock", denied).padding([12, 20]);
                let vault = column![
                    svg(svg::Handle::from_memory(
                        include_bytes!("../icons/LockPasswordLine.svg").as_slice()
                    ))
                    .width(40)
                    .height(40),
                    caption("AUTHENTICATE TO ACCESS VAULT SETTINGS"),
                    row![pin, unlock].spacing(12),
                    caption("Locked preview. Use a sample PIN only.")
                ]
                .spacing(20)
                .align_x(iced::Center);
                col = col.push(
                    container(vault)
                        .padding(16)
                        .center_x(Fill)
                        .center_y(264)
                        .style(move |_| {
                            container::Style::default()
                                .background(Color::BLACK.scale_alpha(0.92))
                                .border(Border {
                                    radius: 16.into(),
                                    width: 1.,
                                    color: c.scale_alpha(0.3),
                                })
                        }),
                );
            }
            _ => {
                let identity = column![
                    svg(svg::Handle::from_memory(
                        include_bytes!("../icons/CpuLine.svg").as_slice()
                    ))
                    .width(64)
                    .height(64),
                    heading("JARVIS Desktop"),
                    caption(concat!("Native preview ", env!("CARGO_PKG_VERSION")))
                ]
                .align_x(iced::Center)
                .spacing(8);
                let updates = card(
                    column![
                        heading("Updates are unavailable offline."),
                        press("Check now", A::Notice("Update service unavailable"))
                    ]
                    .spacing(16)
                    .into(),
                );
                let about = column![
                    container(identity).center_x(Fill).padding(24),
                    caption("UPDATES"),
                    updates,
                    checkbox(false).label("Automatic updates"),
                    caption("Automatic updates are disabled in the native preview.")
                ]
                .spacing(12)
                .max_width(736);
                col = col.push(container(about).center_x(Fill));
            }
        }
        col.into()
    }
}
