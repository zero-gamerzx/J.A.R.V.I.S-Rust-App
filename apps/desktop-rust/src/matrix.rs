//! Diagnostic-only route driver. Reuses the live shell view and screenshot path.
use super::*;
const SCREENS: &[(&str, &str, usize)] = &[
    ("dashboard", "DASHBOARD", 0),
    ("Normal-Chat", "CHAT", 0),
    ("Code-Workspace", "CHAT", 1),
    ("Cowork", "CHAT", 2),
    ("Text-to-Speech", "MODULES", 0),
    ("Speech-to-Text", "MODULES", 1),
    ("Translator", "MODULES", 2),
    ("Digital-Documentation", "MODULES", 3),
    ("task-manager", "TASK MANAGER", 0),
    ("performance", "TASK MANAGER", 1),
    ("startup", "TASK MANAGER", 2),
    ("users", "TASK MANAGER", 3),
    ("details", "TASK MANAGER", 4),
    ("services", "TASK MANAGER", 5),
    ("apps", "Apps", 0),
    ("notes", "NOTES", 0),
    ("gallery", "GALLERY", 0),
    ("terminal", "TERMINAL", 0),
    ("phone", "PHONE", 0),
    ("device", "PHONE", 1),
    ("settings-general", "SETTINGS", 0),
    ("settings-appearance", "SETTINGS", 1),
    ("settings-ai-parameters", "SETTINGS", 2),
    ("settings-behaviors", "SETTINGS", 3),
    ("settings-api-keys", "SETTINGS", 4),
    ("settings-permissions", "SETTINGS", 5),
    ("settings-security", "SETTINGS", 6),
    ("settings-about", "SETTINGS", 7),
    ("overlay", "DASHBOARD", 1),
];
#[derive(Default)]
pub struct Run {
    index: usize,
}

// A frozen fixture needs only a settled draw. Request its screenshot directly
// without rebuilding the editor between the last paint and the GPU readback.
pub fn capture_after(ms: u64) -> Task<Msg> {
    Task::future(async_io::Timer::after(std::time::Duration::from_millis(ms)))
        .then(|_| win(|id| window::screenshot(id).map(Msg::Capture)))
}
impl App {
    pub fn next_screen(&mut self, shot: &window::Screenshot) -> Task<Msg> {
        let run = self.matrix.as_mut().unwrap();
        let name = SCREENS[run.index % SCREENS.len()].0;
        let base = self.out.as_ref().unwrap();
        save_frame(&format!("{base}-{}-{name}.png", self.shell.theme), shot);
        run.index += 1;
        if run.index == SCREENS.len() * shell::THEMES.len() {
            return iced::exit();
        }
        let (_, page, id) = SCREENS[run.index % SCREENS.len()];
        self.shell.theme = run.index / SCREENS.len();
        let overlay = page == "DASHBOARD" && id == 1;
        let capture = capture_after(if overlay || self.overlay { 600 } else { 180 });
        match page {
            "CHAT" => self.chat.mode = id,
            "MODULES" => self.modules.page = id,
            "TASK MANAGER" => self.util.task = id,
            "PHONE" => self.util.phone = id == 1,
            "SETTINGS" => self.util.section = id,
            _ => {}
        }
        let page_task = self.update(Msg::Page(page));
        let change = if overlay != self.overlay {
            page_task.chain(self.shell_action(shell::Action::Overlay))
        } else {
            page_task
        };
        Task::batch([change, capture])
    }
}
