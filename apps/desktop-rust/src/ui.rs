use super::*;
use iced::{
    alignment::Vertical,
    widget::{column, row, stack},
};
const GREEN: Color = Color::from_rgb(0.06, 0.82, 0.58);
const MUTED: Color = Color::from_rgb(0.65, 0.67, 0.71);
const MONO: Font = Font {
    weight: iced::font::Weight::Bold,
    ..Font::with_name("Consolas")
};
fn label(s: &str) -> Text<'_> {
    text(s).font(MONO).size(11).color(MUTED)
}
pub(super) fn scrollbar_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    let active = matches!(
        status,
        scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. }
    );
    let rail = scrollable::Rail {
        background: Some(Color::TRANSPARENT.into()),
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Color::from_rgba(0.06, 0.72, 0.5, if active { 0.55 } else { 0.24 }).into(),
            border: Border {
                radius: 4.into(),
                width: 0.,
                color: Color::TRANSPARENT,
            },
        },
    };
    style.vertical_rail = rail;
    style.horizontal_rail = rail;
    style
}
fn glass(_: &Theme) -> container::Style {
    container::Style::default()
        .background(Color::from_rgba(0.035, 0.035, 0.045, 0.41))
        .border(Border {
            radius: 16.into(),
            color: Color::from_rgba(1., 1., 1., 0.06),
            width: 1.,
        })
}
fn panel<'a>(content: impl Into<Element<'a, Msg>>) -> Container<'a, Msg> {
    container(content).width(Fill).padding(16).style(glass)
}
fn chip(s: &'static str, active: bool, msg: Msg) -> Button<'static, Msg> {
    button(text(s).size(12).font(MONO))
        .padding([8, 12])
        .on_press(msg)
        .style(move |_, status| {
            let lit = active || status == button::Status::Hovered;
            button::Style {
                background: Some(
                    if lit {
                        Color::from_rgba(0.06, 0.72, 0.5, 0.13)
                    } else {
                        Color::from_rgba(0.02, 0.02, 0.03, 0.58)
                    }
                    .into(),
                ),
                text_color: if lit { GREEN } else { MUTED },
                border: Border {
                    radius: 6.into(),
                    width: 1.,
                    color: if lit {
                        Color::from_rgba(0.06, 0.72, 0.5, 0.45)
                    } else {
                        Color::TRANSPARENT
                    },
                },
                ..Default::default()
            }
        })
}

macro_rules! icon {
    ($name:literal,$size:literal) => {{
        static HANDLE: std::sync::OnceLock<svg::Handle> = std::sync::OnceLock::new();
        svg(HANDLE
            .get_or_init(|| {
                svg::Handle::from_memory(
                    include_bytes!(concat!("../icons/", $name, ".svg")).as_slice(),
                )
            })
            .clone())
        .width($size)
        .height($size)
    }};
}
fn round_button<'a>(
    body: impl Into<Element<'a, Msg>>,
    diameter: f32,
    red: bool,
    msg: Msg,
) -> Button<'a, Msg> {
    button(container(body).center(diameter))
        .padding(0)
        .on_press(msg)
        .style(move |_, status| {
            let hue = if red {
                Color::from_rgba(0.9, 0.1, 0.14, 0.19)
            } else {
                Color::TRANSPARENT
            };
            button::Style {
                background: Some(
                    if status == button::Status::Hovered {
                        Color::from_rgba(1., 1., 1., 0.12)
                    } else {
                        hue
                    }
                    .into(),
                ),
                border: Border {
                    radius: 40.into(),
                    width: if diameter > 50. { 2. } else { 0. },
                    color: Color::from_rgb(0.72, 0.08, 0.09),
                },
                ..Default::default()
            }
        })
}
impl App {
    pub fn view(&self) -> Element<'_, Msg> {
        let _span = self.out.as_ref().map(|_| {
            ProbeSpan(
                if self.page == "CHAT" {
                    "chat_view"
                } else {
                    "view"
                },
                Instant::now(),
            )
        });
        let shell_mode = self.shell.enabled;
        let (theme_name, accent, bg) = self.palette();
        if shell_mode && self.overlay {
            return self.mini_bar();
        }
        let scene = Shader::new(scene::Scene {
            time: self.hud.pose.unwrap_or(self.t),
            measure: self.out.is_some(),
            trace: self.shell.trace,
            backdrop_start: self.backdrop_only().then_some(self.start),
            params: self.hud.params(self.hud.pose.unwrap_or(self.t)),
            overlay: self.overlay,
            active: self.mode == "CLOUD" || self.hud.layer > 0,
            focus: self.focus && self.page == "DASHBOARD",
            cursor: [0.; 2],
            fixed: self.hud.pose.is_some(),
            dashboard: self.page == "DASHBOARD",
        })
        .width(Fill)
        .height(Fill);
        if self.overlay {
            return stack![
                scene,
                mouse_area(space::horizontal().height(Fill)).on_press(Msg::Drag),
                container(row![
                    chip("RESIZE", false, Msg::Focus),
                    chip("×", false, Msg::Close)
                ])
                .center_x(Fill)
                .align_bottom(Fill)
            ]
            .into();
        }
        let title = if shell_mode {
            self.shell_title()
        } else {
            stack![
                mouse_area(
                    container(
                        row![
                            text("●").size(10).color(GREEN),
                            text("J A R V I S").size(11).font(MONO).color(MUTED)
                        ]
                        .spacing(9)
                    )
                    .center_x(Fill)
                    .center_y(40)
                )
                .on_press(Msg::Drag),
                row![
                    space::horizontal(),
                    chip("—", false, Msg::Min).width(48),
                    chip("□", false, Msg::Max).width(48),
                    chip("×", false, Msg::Close).width(48)
                ]
                .align_y(Vertical::Center)
                .height(40)
            ]
            .into()
        };

        let tabs = [
            ("CHAT", icon!("Chat1Line", 12)),
            ("MODULES", icon!("CpuLine", 12)),
            ("DASHBOARD", icon!("LayoutGridLine", 12)),
            ("TASK MANAGER", icon!("Dashboard2Line", 12)),
            ("Apps", icon!("FolderOpenLine", 12)),
            ("NOTES", icon!("FolderOpenLine", 12)),
            ("GALLERY", icon!("ImageLine", 12)),
            ("TERMINAL", icon!("TerminalBoxLine", 12)),
            ("PHONE", icon!("PhoneLine", 12)),
            ("SETTINGS", icon!("Settings4Line", 12)),
        ];
        let medium = shell_mode && (1280. ..=1450.).contains(&self.width);
        let mut nav = row![].spacing(8);
        for (name, glyph) in tabs {
            if shell_mode && !self.util.prefs.visible(name) {
                continue;
            }
            let active = name == self.page;
            let action = match name {
                _ if shell_mode => Some(Msg::Page(name)),
                "DASHBOARD" | "TERMINAL" => Some(Msg::Page(name)),
                _ => None,
            };
            let title = if name == "TASK MANAGER" && self.width < 1400. {
                "TASK\nMANAGER"
            } else {
                name
            };
            let item = row![glyph, text(title).font(MONO).size(12).align_x(iced::Center)]
                .spacing(8)
                .align_y(Vertical::Center);
            nav = nav.push(
                button(container(item).center_y(if self.width < 1400. { 32 } else { 16 }))
                    .padding([7, if medium { 13 } else { 17 }])
                    .on_press_maybe(action)
                    .style(move |_, status| {
                        let lit = active || status == button::Status::Hovered;
                        button::Style {
                            background: Some(
                                if lit && shell_mode {
                                    accent.scale_alpha(0.15)
                                } else if lit {
                                    Color::from_rgba(0.06, 0.72, 0.5, 0.15)
                                } else {
                                    Color::TRANSPARENT
                                }
                                .into(),
                            ),
                            text_color: if lit && shell_mode {
                                accent
                            } else if lit {
                                GREEN
                            } else {
                                MUTED
                            },
                            border: Border {
                                radius: 6.into(),
                                width: 1.,
                                color: if lit && shell_mode {
                                    accent.scale_alpha(0.43)
                                } else if lit {
                                    Color::from_rgba(0.06, 0.72, 0.5, 0.43)
                                } else {
                                    Color::TRANSPARENT
                                },
                            },
                            ..Default::default()
                        }
                    }),
            );
        }
        let strip = container(nav).padding(4).style(|_| {
            container::Style::default()
                .background(Color::from_rgba(0.02, 0.02, 0.03, 0.68))
                .border(Border {
                    radius: 8.into(),
                    width: 1.,
                    color: Color::from_rgba(1., 1., 1., 0.12),
                })
        });
        let margin = if self.width > 1600. { 54 } else { 24 };
        let mut bar = row![]
            .align_y(Vertical::Center)
            .height(56)
            .padding(iced::Padding::from([0, 24]).left(margin).top(3));
        if self.width > 1450. {
            bar = bar
                .push(
                    row![
                        icon!("ShieldFlashLine", 20),
                        column![
                            text("J A R V I S  A I")
                                .font(Font {
                                    weight: iced::font::Weight::Bold,
                                    ..Font::default()
                                })
                                .size(14),
                            text("NEURAL INTERFACE")
                                .font(MONO)
                                .size(10)
                                .color(if shell_mode { accent } else { GREEN })
                        ]
                    ]
                    .spacing(8)
                    .align_y(Vertical::Center),
                )
                .push(space::horizontal());
        }
        if medium {
            bar = bar.push(
                row![
                    icon!("ShieldFlashLine", 16),
                    column![
                        text("J A R V I S  A I").size(13).font(Font {
                            weight: iced::font::Weight::Bold,
                            ..Font::default()
                        }),
                        text("NEURAL INTERFACE").size(9).font(MONO).color(accent)
                    ]
                    .width(77)
                ]
                .spacing(7)
                .align_y(Vertical::Center)
                .width(105),
            );
        }
        bar = if shell_mode && self.width <= 1450. {
            bar.push(
                scrollable(strip)
                    .direction(scrollable::Direction::Horizontal(
                        scrollable::Scrollbar::new()
                            .width(3)
                            .scroller_width(3)
                            .margin(0),
                    ))
                    .style(scrollbar_style)
                    .id("shell-tabs")
                    .width(Fill),
            )
        } else {
            bar.push(strip)
        };
        if medium {
            bar = bar.push(
                container(
                    text("●  SYSTEM\n   STANDBY")
                        .font(MONO)
                        .size(10)
                        .color(MUTED),
                )
                .center_x(84)
                .padding([6, 4])
                .style(glass),
            );
        }
        if self.width > 1450. {
            bar = bar.push(space::horizontal()).push(
                row![
                    container(label("●  SYSTEM STANDBY"))
                        .padding([7, 13])
                        .style(glass),
                    container(
                        text(if self.matrix.is_some() {
                            "12:00:00 PM"
                        } else {
                            &self.local_time
                        })
                        .font(Font::with_name("Consolas"))
                        .size(12)
                        .color(MUTED)
                        .align_x(iced::Center)
                    )
                    .width(86)
                    .padding([6, 4])
                    .style(glass)
                ]
                .spacing(16),
            );
        }
        let header = container(column![title, bar]).style(move |_| {
            if shell_mode {
                return container::Style::default().background(bg.scale_alpha(0.92));
            }
            container::Style::default().background(Color::from_rgba(0.015, 0.018, 0.025, 0.89))
        });
        let content: Element<'_, Msg> = match self.page {
            "MODULES" if shell_mode => self.modules.view(self.width, accent),
            "TERMINAL" if shell_mode => self.panels.terminal(false),
            "TERMINAL" => {
                let lines = (0..80).map(|i| {
                    text(format!(
                        "{i:02}   │  GPU    │  {:.2} ms  │  local sample",
                        i as f32 / 8.
                    ))
                    .font(MONO)
                    .size(14)
                    .into()
                });
                panel(
                    column![
                        label("TERMINAL    /    READ-ONLY SAMPLE GRID"),
                        scrollable(Column::with_children(lines)).height(Fill)
                    ]
                    .spacing(16),
                )
                .into()
            }
            "MAP" => mouse_area(canvas(self).width(Fill).height(Fill))
                .on_press(Msg::Grab(true))
                .on_release(Msg::Grab(false))
                .on_exit(Msg::Grab(false))
                .on_move(Msg::Pan)
                .on_scroll(Msg::Zoom)
                .into(),
            "NATIVE" | "HELP" => container(space::horizontal().height(Fill)).into(),
            "TYPE" => panel(
                column![
                    label("INPUT COMPARISON   /   LOCAL ONLY"),
                    text("Segoe UI    •    বাংলা    •    日本語    •    العربية")
                        .shaping(text::Shaping::Advanced),
                    text_input("Single line", &self.input).on_input(Msg::Input),
                    text_editor(&self.editor)
                        .height(140)
                        .size(16)
                        .font(Font::MONOSPACE)
                        .on_action(Msg::Edit),
                    text(self.editor.text())
                        .font(Font::MONOSPACE)
                        .shaping(text::Shaping::Advanced)
                ]
                .spacing(18),
            )
            .into(),
            "CHAT" if shell_mode => self.chat.view(self.width, accent, &self.panels),
            page if shell_mode && utility::page(page) => self.utilities(),
            other if shell_mode && other != "DASHBOARD" => container(
                column![
                    text(other).font(MONO).size(22).color(accent),
                    text("Shell preview").size(14).color(MUTED),
                    text(theme_name).size(12).color(accent)
                ]
                .spacing(10)
                .align_x(iced::Center),
            )
            .center(Fill)
            .into(),
            _ => self.dashboard(),
        };
        if self.hud.layer != 0 {
            return scene.into();
        }
        let mut layers = if self.focus && self.page == "DASHBOARD" {
            stack![
                scene,
                mouse_area(space::horizontal().height(Fill))
                    .on_press(Msg::Orbit(true))
                    .on_move(Msg::Motion)
                    .on_exit(Msg::Orbit(false))
                    .on_release(Msg::Orbit(false)),
                container(
                    button("EXIT FOCUS    Esc")
                        .on_press(Msg::Focus)
                        .style(button::secondary)
                )
                .align_right(Fill)
                .padding(24)
            ]
        } else {
            stack![scene, column![header, content]]
        };
        if shell_mode && self.page == "DASHBOARD" && self.hud.widget != 0 {
            layers = layers.push(self.fixture());
        }
        if self.shell.modal() {
            layers = layers.push(self.shell_dialog())
        }
        if self.flash {
            layers = layers.push(
                container(space::horizontal())
                    .width(36)
                    .height(36)
                    .style(|_| container::Style::default().background(Color::WHITE)),
            );
        }
        layers.into()
    }
    fn dashboard(&self) -> Element<'_, Msg> {
        let focus = button(
            row![
                icon!("Focus3Line", 16),
                text(if self.focus { "EXIT FOCUS" } else { "FOCUS" })
                    .font(MONO)
                    .size(12)
            ]
            .spacing(8),
        )
        .on_press(Msg::Focus)
        .padding([7, 16])
        .style(|_, _| button::Style {
            background: Some(Color::from_rgba(0., 0., 0., 0.55).into()),
            text_color: Color::WHITE,
            border: Border {
                radius: 20.into(),
                ..Default::default()
            },
            ..Default::default()
        });
        let center = column![
            focus,
            mouse_area(space::vertical().width(Fill))
                .on_press(Msg::Orbit(true))
                .on_move(Msg::Motion)
                .on_release(Msg::Orbit(false))
                .on_exit(Msg::Orbit(false)),
            container(
                row![
                    round_button(
                        icon!("CameraLine", 20),
                        44.,
                        false,
                        if self.shell.enabled {
                            Msg::Shell(shell::Action::Dialog)
                        } else {
                            Msg::Page("MAP")
                        }
                    ),
                    round_button(
                        icon!("PhoneFill", 24),
                        60.,
                        true,
                        if self.shell.enabled {
                            Msg::Shell(shell::Action::Dismiss)
                        } else {
                            Msg::Focus
                        }
                    ),
                    round_button(
                        icon!("MicOffLine", 20),
                        44.,
                        true,
                        if self.shell.enabled {
                            Msg::OpenSpeech
                        } else {
                            Msg::Page("TYPE")
                        },
                    )
                ]
                .spacing(32)
                .align_y(Vertical::Center)
            )
            .padding([12, 24])
            .style(|t| container::Style {
                border: Border {
                    radius: 48.into(),
                    ..glass(t).border
                },
                ..glass(t)
            })
        ]
        .align_x(iced::Center)
        .width(Fill)
        .padding(iced::Padding {
            top: if self.width < 1024. { 32. } else { 16. },
            bottom: if self.width < 1024. { 78. } else { 42. },
            ..Default::default()
        });
        if self.focus || self.width < 1024. {
            return center.into();
        }
        let mut modes = row![].spacing(6);
        for m in ["LOCAL", "CLOUD", "ADAPTIVE"] {
            modes = modes.push(chip(m, self.mode == m, Msg::Mode(m)).width(Fill));
        }
        let field = |name| {
            container(row![
                text(name).size(11).color(Color::WHITE),
                space::horizontal(),
                icon!("PanelArrowDownSLine", 14)
            ])
            .width(Fill)
            .padding(9)
            .style(glass)
        };
        let settings = panel(column![
            row![icon!("PanelBrainLine",16), text("NEURAL CORE SETTINGS").color(GREEN).size(12).font(MONO)].spacing(8),
            rule::horizontal(1),
            label("COMPUTE MODE"),modes,
            label("Adaptive mode dynamically routes simple tasks to Local, and complex tasks to Cloud."),
            space::vertical(),
            row![label("ACTIVE MODEL").width(Fill),label("REASONING").width(Fill)],
            row![field(self.model.as_str()),field(self.reason.as_str())].spacing(10)
        ].spacing(13)).height(280);
        let track = || {
            container(space::horizontal()).height(4).style(|_| {
                container::Style::default().background(Color::from_rgba(0., 0., 0., 0.8))
            })
        };
        let meter = |name| {
            row![label(name).size(8), track()]
                .spacing(6)
                .align_y(Vertical::Center)
        };
        let telemetry = panel(
            column![
                row![
                    icon!("PanelPulseLine", 14),
                    label(" NETWORK TELEMETRY"),
                    space::horizontal(),
                    label("STANDBY")
                ],
                rule::horizontal(1),
                row![
                    label("WSS LATENCY"),
                    space::horizontal(),
                    label("PACKET RATE"),
                    space::horizontal(),
                    label("ROUTING")
                ],
                row![
                    label("--"),
                    space::horizontal(),
                    label("--"),
                    space::horizontal(),
                    label("LOCAL")
                ],
                meter("TX"),
                meter("RX")
            ]
            .spacing(8),
        );
        macro_rules! card {
            ($name:literal,$glyph:literal,$tint:expr) => {
                container(stack![
                    container(icon!($glyph, 108).opacity(0.04_f32))
                        .align_right(Fill)
                        .align_bottom(Fill),
                    container(
                        column![
                            row![
                                icon!($glyph, 16).opacity(0.75_f32),
                                space::horizontal(),
                                label($name).size(9)
                            ],
                            space::vertical(),
                            container(label("--").size(14)).align_right(Fill),
                            track()
                        ]
                        .spacing(6)
                    )
                    .padding(12)
                    .width(Fill)
                    .height(Fill)
                ])
                .width(Fill)
                .height(Fill)
                .clip(true)
                .style(|t| {
                    let wash = iced::gradient::Linear::new(iced::Radians(std::f32::consts::PI))
                        .add_stop(0., $tint)
                        .add_stop(1., Color::from_rgb8(9, 16, 21));
                    glass(t).background(iced::Gradient::Linear(wash))
                })
            };
        }
        let metrics = panel(
            column![
                row![icon!("PanelServerLine", 14), label(" CORE METRICS")],
                row![
                    card!("CPU LOAD", "PanelCpuLine", Color::from_rgb8(12, 33, 31)),
                    card!(
                        "RAM USAGE",
                        "PanelRamLine",
                        if self.util.prefs.custom {
                            utility::color(self.secondary()).scale_alpha(0.18)
                        } else {
                            Color::from_rgb8(14, 40, 44)
                        }
                    )
                ]
                .spacing(12)
                .height(Fill),
                row![
                    card!("TEMP", "PanelToolsFill", Color::from_rgb8(26, 22, 23)),
                    card!("OS", "PanelComputerLine", Color::from_rgb8(24, 26, 50))
                ]
                .spacing(12)
                .height(Fill)
            ]
            .spacing(12),
        );
        let mut log = column![].spacing(10);
        for entry in &self.history {
            log = log.push(text(entry).size(14));
        }
        let transcript = panel(
            column![
                row![label("TRANSCRIPT"), space::horizontal(), label("LIVE-LOG")],
                rule::horizontal(1),
                space::vertical(),
                container(
                    column![
                        icon!("PanelHistoryLine", 24),
                        label(if self.history.is_empty() {
                            "NO DATA STREAM"
                        } else {
                            "LOCAL PREVIEW"
                        })
                        .size(9)
                    ]
                    .spacing(6)
                    .align_x(iced::Center)
                )
                .center_x(Fill),
                scrollable(log).height(Fill),
                rule::horizontal(1),
                row![
                    container(icon!("PanelAttachment2", 18))
                        .center(44)
                        .style(glass),
                    text_input("System offline...", &self.input)
                        .id("transcript")
                        .padding(10)
                        .style(|theme, status| text_input::Style {
                            background: Color::from_rgba(0., 0., 0., 0.38).into(),
                            border: if matches!(status, text_input::Status::Focused { .. }) {
                                Border {
                                    color: GREEN,
                                    width: 2.,
                                    ..glass(theme).border
                                }
                            } else {
                                glass(theme).border
                            },
                            ..text_input::default(theme, status)
                        })
                        .size(14)
                        .on_input(Msg::Input)
                        .on_submit(Msg::Submit),
                    button(container(icon!("SendPlaneLine", 18)).center(44))
                        .on_press(Msg::Submit)
                        .padding(0)
                        .style(|_, _| button::Style {
                            background: Some(
                                if self.input.trim().is_empty() {
                                    GREEN.scale_alpha(0.36)
                                } else {
                                    GREEN
                                }
                                .into()
                            ),
                            border: Border {
                                radius: 12.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        })
                ]
                .spacing(8)
            ]
            .spacing(12),
        );
        let width = (self.width - 80.) / 4.;
        row![
            column![settings, telemetry, metrics]
                .spacing(16)
                .width(width),
            center,
            container(transcript).width(width)
        ]
        .padding(iced::Padding {
            bottom: 38.,
            ..iced::Padding::new(16.)
        })
        .spacing(16)
        .height(Fill)
        .into()
    }
}
impl canvas::Program<Msg> for App {
    type State = ();
    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        _: &Theme,
        b: iced::Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(renderer, b.size());
        if self.hud.widget == 4 {
            let angle = self.hud.pose.unwrap_or(self.t) * std::f32::consts::TAU;
            let spinner = canvas::Path::new(|p| {
                p.arc(canvas::path::Arc {
                    center: Point::new(32., 32.),
                    radius: 28.,
                    start_angle: iced::Radians(angle),
                    end_angle: iced::Radians(angle + 1.5 * std::f32::consts::PI),
                })
            });
            f.stroke(
                &spinner,
                canvas::Stroke::default()
                    .with_width(4.)
                    .with_color(Color::from_rgb8(249, 115, 22)),
            );
            return vec![f.into_geometry()];
        }
        if self.hud.widget == 2 {
            // Cubic Hermite interpolation with monotone slopes for DEMO's four quotes.
            let prices = [100., 97., 103., 105.];
            let slopes = [-4.5, 0., 4., 1.];
            let point = |i: f32, v: f32| Point::new(i * b.width / 3., b.height * (106. - v) / 10.);
            let curve = |area| {
                canvas::Path::new(|p| {
                    p.move_to(point(0., prices[0]));
                    for i in 0..3 {
                        p.bezier_curve_to(
                            point(i as f32 + 1. / 3., prices[i] + slopes[i] / 3.),
                            point(i as f32 + 2. / 3., prices[i + 1] - slopes[i + 1] / 3.),
                            point(i as f32 + 1., prices[i + 1]),
                        );
                    }
                    if area {
                        p.line_to(Point::new(b.width, b.height));
                        p.line_to(Point::new(0., b.height));
                        p.close();
                    }
                })
            };
            f.fill(
                &curve(true),
                canvas::gradient::Linear::new(Point::ORIGIN, Point::new(0., b.height))
                    .add_stop(0.05, GREEN.scale_alpha(0.3))
                    .add_stop(0.95, Color::TRANSPARENT),
            );
            f.stroke(
                &curve(false),
                canvas::Stroke::default().with_color(GREEN).with_width(2.),
            );
            return vec![f.into_geometry()];
        }
        if matches!(self.hud.widget, 6 | 9) {
            f.fill_rectangle(Point::ORIGIN, b.size(), Color::BLACK);
            f.translate(iced::Vector::new(
                self.pan.x + b.width / 2.,
                self.pan.y + b.height / 2.,
            ));
            if self.hud.widget == 9 {
                f.stroke(
                    &canvas::Path::line(
                        Point::ORIGIN,
                        Point::new(120. * self.zoom, -60. * self.zoom),
                    ),
                    canvas::Stroke::default().with_color(GREEN).with_width(3.),
                );
            }
            f.fill(
                &canvas::Path::circle(Point::ORIGIN, 10.),
                Color::from_rgb8(39, 144, 237),
            );
            f.fill(&canvas::Path::circle(Point::ORIGIN, 4.), Color::WHITE);
            return vec![f.into_geometry()];
        }
        f.fill_rectangle(Point::ORIGIN, b.size(), Color::from_rgb(0.04, 0.09, 0.12));
        f.translate(iced::Vector::new(
            self.pan.x + b.width / 2.,
            self.pan.y + b.height / 2.,
        ));
        f.scale(self.zoom);
        for i in -40..41 {
            let d = i as f32 * 80.;
            for (a, b) in [((d, -3200.), (d, 3200.)), ((-3200., d), (3200., d))] {
                f.stroke(
                    &canvas::Path::line(a.into(), b.into()),
                    canvas::Stroke::default().with_color(Color::from_rgb(0.1, 0.2, 0.23)),
                );
            }
        }
        let pts = [
            (-310., 140.),
            (-160., 140.),
            (-60., 40.),
            (120., 40.),
            (120., -120.),
            (260., -120.),
        ];
        for p in pts.windows(2) {
            f.stroke(
                &canvas::Path::line(p[0].into(), p[1].into()),
                canvas::Stroke::default().with_color(GREEN).with_width(3.),
            );
        }
        for p in pts {
            f.fill(&canvas::Path::circle(p.into(), 6.), Color::WHITE);
        }
        vec![f.into_geometry()]
    }
}

impl App {
    fn shell_title(&self) -> Element<'_, Msg> {
        let accent = self.palette().1;
        let controls = row![
            button(icon!("SubtractLine", 16))
                .padding([10, 16])
                .style(button::text)
                .on_press(Msg::Min),
            button(if self.shell.maximized {
                icon!("CheckboxMultipleBlankLine", 16)
            } else {
                icon!("CheckboxBlankLine", 16)
            })
            .padding([10, 16])
            .style(button::text)
            .on_press(Msg::Max),
            button(icon!("CloseLine", 16))
                .padding([10, 16])
                .style(button::text)
                .on_press(Msg::Close)
        ];
        stack![
            mouse_area(
                container(
                    row![
                        text("●").size(10).color(accent),
                        text("J A R V I S").font(MONO).size(11).color(MUTED)
                    ]
                    .spacing(9)
                )
                .center_x(Fill)
                .center_y(40)
            )
            .on_press(Msg::Drag)
            .on_double_click(Msg::Max),
            container(controls)
                .align_right(Fill)
                .center_y(40)
                .padding([0, 16])
        ]
        .into()
    }
    fn mini_bar(&self) -> Element<'_, Msg> {
        let zinc = Color::from_rgb8(113, 113, 122);
        let emerald = Color::from_rgb8(16, 185, 129);
        let dim = |_: &Theme, _| svg::Style {
            color: Some(Color::WHITE),
        };
        let circle = |bg: Color, edge| {
            container::Style::default().background(bg).border(Border {
                width: 1.,
                color: edge,
                radius: 32.into(),
            })
        };
        let gap = |width: f32| space::horizontal().width(width);
        let status =
            container(container(gap(10.)).height(10).style(move |_| {
                circle(Color::from_rgb8(127, 29, 29), Color::from_rgb8(127, 29, 29))
            }))
            .center(32)
            .style(move |_| circle(Color::from_rgb8(24, 24, 27), Color::from_rgb8(63, 63, 70)));
        let controls = row![
            container(icon!("MicOffLine", 18).style(dim).opacity(0.3_f32)).center(38),
            gap(12.),
            container(
                icon!("ShutDownLine", 20).style(move |_, _| svg::Style { color: Some(zinc) })
            )
            .center(46)
            .style(move |_| circle(Color::from_rgb8(39, 39, 42), Color::from_rgb8(82, 82, 91))),
            gap(12.),
            container(icon!("CameraLine", 18).style(dim).opacity(0.3_f32)).center(38),
            gap(8.),
            container(icon!("ComputerLine", 18).style(dim).opacity(0.3_f32)).center(38)
        ]
        .align_y(Vertical::Center);
        let expand =
            button(icon!("FullscreenLine", 16).style(move |_, _| svg::Style { color: Some(zinc) }))
                .padding(8)
                .style(button::text)
                .on_press(Msg::Shell(shell::Action::Overlay));
        container(
            row![
                mouse_area(status).on_press(Msg::Drag),
                space::horizontal(),
                gap(4.),
                controls,
                space::horizontal(),
                container(gap(1.))
                    .height(32)
                    .style(move |_| container::background(emerald.scale_alpha(0.2))),
                gap(16.),
                expand,
                gap(8.),
                mouse_area(
                    icon!("DragMove2Fill", 14)
                        .style(move |_, _| svg::Style {
                            color: Some(emerald)
                        })
                        .opacity(0.3_f32)
                )
                .on_press(Msg::Drag)
            ]
            .align_y(Vertical::Center),
        )
        .padding([0, 13])
        .center_y(Fill)
        .width(Fill)
        .style(move |_| circle(Color::from_rgba8(9, 9, 11, 0.9), emerald.scale_alpha(0.3)))
        .into()
    }
    fn shell_dialog(&self) -> Element<'_, Msg> {
        use shell::Action;
        let dismiss = Msg::Shell(Action::Dismiss);
        let heading = if self.shell.help {
            "KEYBOARD SHORTCUTS"
        } else {
            "ESTABLISH UPLINK"
        };
        let body: Element<'_, Msg> = if self.shell.help {
            text("F4    Next section / new note or device\nPgUp / PgDn    Scroll utilities\nF9    Search apps or tasks\nF7    Samples / save note / customize\nF4    Cycle core states\nF7    Cycle sample widgets\nF6 / Shift+F6    Switch tabs\nF2    Choose a source\nF3    Change theme\nF5    Focus dashboard\nF9    Focus wide transcript\nF10  Mini overlay / restore\nF11  Fullscreen / restore\nF12  Always on top\nEsc   Dismiss / return").size(15).into()
        } else {
            let choice = |i, glyph: Svg<'static>, name: &'static str| {
                let selected = self.shell.choice == i;
                button(
                    container(
                        column![glyph, text(name).font(MONO).size(12)]
                            .spacing(14)
                            .align_x(iced::Center),
                    )
                    .center_x(Fill),
                )
                .padding([24, 8])
                .width(Fill)
                .on_press(Msg::Shell(Action::Activate))
                .style(move |_, status| button::Style {
                    background: Some(Color::from_rgba(0., 0., 0., 0.4).into()),
                    text_color: MUTED,
                    border: Border {
                        width: 1.,
                        radius: 12.into(),
                        color: if selected || status == button::Status::Hovered {
                            GREEN
                        } else {
                            MUTED.scale_alpha(0.2)
                        },
                    },
                    ..Default::default()
                })
            };
            row![
                choice(0, icon!("CameraLine", 28), "CAMERA FEED"),
                choice(1, icon!("PanelComputerLine", 28), "SCREEN SHARE")
            ]
            .spacing(16)
            .into()
        };
        let card = container(
            column![
                row![
                    text(heading).font(MONO).color(GREEN).size(14),
                    space::horizontal(),
                    button(icon!("CloseLine", 18))
                        .on_press(dismiss.clone())
                        .style(button::text)
                ]
                .align_y(Vertical::Center),
                rule::horizontal(1),
                body
            ]
            .spacing(16),
        )
        .padding(18)
        .width(384)
        .style(|_| {
            container::Style::default()
                .background(Color::from_rgb8(12, 20, 16))
                .border(Border {
                    radius: 16.into(),
                    width: 1.,
                    color: GREEN.scale_alpha(0.35),
                })
        });
        opaque(stack![
            mouse_area(container(space::horizontal()).center(Fill).style(|_| {
                container::Style::default().background(Color::from_rgba(0., 0., 0., 0.8))
            }))
            .on_press(dismiss),
            container(opaque(card)).center(Fill)
        ])
    }
}

impl App {
    fn fixture(&self) -> Element<'_, Msg> {
        let i = self.hud.widget;
        let (name, width, height) = match i {
            1 => (
                "Example    /    IN",
                768.,
                ((self.width - 48.).min(768.) / 2.).max(278.),
            ),
            2 => ("DEMO     /     REAL-TIME FINANCIAL DATA", 768., 490.),
            3 | 7 => ("SECURE INBOX LINK", 1024., 680.),
            4 | 8 => ("JARVIS IMAGE GENERATOR  //  REFERENCE IMAGE", 800., 500.),
            5 => ("CLOUDFLARE WORMHOLE", 768., 400.),
            _ => ("TARGET: Example", 1152., 680.),
        };
        let ink = match i {
            1 => Color::WHITE,
            4 | 8 => Color::from_rgb8(255, 162, 45),
            6 | 9 => Color::from_rgb8(0, 216, 245),
            _ => GREEN,
        };
        let body: Element<'_, Msg> = match i {
            1 => row![
                column![
                    space::vertical(),
                    text("25°")
                        .size(if self.width < 600. { 64. } else { 112. })
                        .font(MONO),
                    text("CLEAR").size(18)
                ]
                .width(Fill),
                column![
                    text("☀")
                        .size(if self.width < 600. { 76. } else { 138. })
                        .color(Color::from_rgb8(255, 221, 62)),
                    container(text("8 km/h     65%     DAY").size(if self.width < 600. {
                        12.
                    } else {
                        16.
                    }))
                    .padding(16)
                    .style(glass)
                ]
                .align_x(iced::Center)
            ]
            .into(),
            2 => column![
                text("105   INR    +5%").color(GREEN).font(MONO).size(25),
                canvas(self).width(Fill).height(Fill)
            ]
            .into(),
            3 => column![
                button(
                    column![
                        text("Example").color(GREEN),
                        text("Synthetic reference"),
                        label("Layout sample")
                    ]
                    .spacing(8)
                    .width(Fill)
                )
                .style(button::text)
                .on_press(Msg::Widget(7))
            ]
            .into(),
            7 => column![
                text("Synthetic reference").size(22),
                text("Example <demo@example.invalid>"),
                label("2026-01-01  12:00 UTC"),
                text("Fixture"),
                button("Back").style(button::text).on_press(Msg::Widget(3))
            ]
            .spacing(14)
            .into(),
            4 => container(
                column![
                    canvas(self).width(64).height(64),
                    text("JARVIS IS CREATING YOUR IMAGE...")
                        .font(MONO)
                        .size(12)
                        .color(ink)
                ]
                .align_x(iced::Center)
                .spacing(12),
            )
            .center(Fill)
            .into(),
            8 => container(
                column![
                    text("⚠").size(54).color(Color::from_rgb8(255, 195, 60)),
                    text("GENERATION PAUSED")
                        .font(MONO)
                        .size(22)
                        .color(Color::from_rgb8(255, 107, 107)),
                    text("Offline fixture").font(MONO)
                ]
                .align_x(iced::Center)
                .spacing(14),
            )
            .center(Fill)
            .into(),
            5 => row![
                svg(svg::Handle::from_memory(
                    include_bytes!("../icons/FixtureQR.svg").as_slice()
                ))
                .width(if self.width < 600. { 112. } else { 180. }),
                column![
                    text("GLOBAL TUNNEL OPEN")
                        .font(MONO)
                        .size(if self.width < 600. { 16. } else { 25. }),
                    label("PUBLIC ROUTE"),
                    text("https://example.invalid/").color(GREEN),
                    label("OFFLINE FIXTURE")
                ]
                .spacing(16)
            ]
            .spacing(18)
            .align_y(Vertical::Center)
            .into(),
            _ => column![
                row![
                    button("+")
                        .on_press(Msg::Zoom(mouse::ScrollDelta::Lines { x: 0., y: 1. }))
                        .style(button::secondary),
                    button("-")
                        .on_press(Msg::Zoom(mouse::ScrollDelta::Lines { x: 0., y: -1. }))
                        .style(button::secondary),
                    button(if i == 6 { "Show route" } else { "Hide route" })
                        .style(button::text)
                        .on_press(Msg::Widget(if i == 6 { 9 } else { 6 })),
                    space::horizontal(),
                    label("1° N   1° E")
                ]
                .spacing(5)
                .align_y(Vertical::Center),
                mouse_area(canvas(self).width(Fill).height(Fill))
                    .on_press(Msg::Grab(true))
                    .on_release(Msg::Grab(false))
                    .on_exit(Msg::Grab(false))
                    .on_move(Msg::Pan)
                    .on_scroll(Msg::Zoom)
            ]
            .into(),
        };
        let card = container(
            column![
                row![
                    text(name)
                        .size(if i == 1 { 24. } else { 14. })
                        .font(MONO)
                        .color(ink),
                    space::horizontal(),
                    button(text("Close").font(MONO).size(13))
                        .on_press(Msg::Widget(0))
                        .padding([8, 12])
                        .style(|_, status| button::Style {
                            text_color: Color::from_rgb8(255, 153, 153),
                            background: Some(
                                Color::from_rgba(
                                    0.48,
                                    0.05,
                                    0.08,
                                    if matches!(status, button::Status::Hovered) {
                                        0.9
                                    } else {
                                        0.4
                                    }
                                )
                                .into()
                            ),
                            border: Border {
                                radius: 8.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        })
                ]
                .align_y(Vertical::Center),
                rule::horizontal(1),
                body
            ]
            .spacing(16),
        )
        .padding(20)
        .width(Fill)
        .max_width(width)
        .height(Fill)
        .max_height(height)
        .clip(true)
        .style(move |t| {
            let mut style = glass(t).background(Color::from_rgb8(9, 9, 12));
            style.shadow = iced::Shadow {
                color: ink.scale_alpha(0.15),
                blur_radius: 42.,
                ..Default::default()
            };
            style.border.color = ink.scale_alpha(0.45);
            if i == 1 {
                style = style.background(iced::Gradient::Linear(
                    iced::gradient::Linear::new(iced::Radians(2.6))
                        .add_stop(0., Color::from_rgb8(10, 166, 250))
                        .add_stop(1., Color::from_rgb8(126, 174, 255)),
                ))
            }
            style
        });
        opaque(
            container(card).center(Fill).padding(24).style(|_| {
                container::Style::default().background(Color::from_rgba(0., 0., 0., 0.85))
            }),
        )
    }
}
