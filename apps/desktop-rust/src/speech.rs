//! Local Windows speech. Only the bundled script is executable. User input travels as JSON on stdin.
use iced::futures::channel::mpsc::{UnboundedReceiver, unbounded};
use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::mpsc::{RecvTimeoutError, Sender, channel},
    time::Duration,
};

pub fn download(text: &str, document: bool) -> io::Result<()> {
    let root = std::env::var_os("USERPROFILE").ok_or(io::ErrorKind::NotFound)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let name = if document {
        format!("JARVIS_Document_{stamp}.md")
    } else {
        format!("JARVIS_Transcription_{stamp}.txt")
    };
    let dest = std::path::PathBuf::from(root).join("Downloads").join(name);
    std::fs::File::create_new(dest)?.write_all(text.as_bytes())
}

#[derive(Debug, Clone)]
pub enum Event {
    Ready,
    Text(String),
    Done(&'static str),
}

pub struct Session {
    pub id: u64,
    pub paused: bool,
    control: Sender<bool>,
}

impl Session {
    pub fn toggle(&mut self) {
        if self.control.send(!self.paused).is_ok() {
            self.paused = !self.paused;
        }
    }
}

pub fn start(id: u64, request: serde_json::Value) -> (Session, UnboundedReceiver<Event>) {
    let (events, stream) = unbounded();
    let (control, commands) = channel();
    std::thread::spawn(move || {
        let result = (|| -> io::Result<i32> {
            let root = std::env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?;
            let mut command = Command::new(
                std::path::PathBuf::from(root)
                    .join("System32/WindowsPowerShell/v1.0/powershell.exe"),
            );
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x08000000);
            }
            let mut child = command
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    include_str!("speech.ps1"),
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?;
            let mut input = child.stdin.take().unwrap();
            let output = child.stdout.take().unwrap();
            let tx = events.clone();
            let read = std::thread::spawn(move || {
                for line in BufReader::new(output).lines().map_while(Result::ok) {
                    let item = if line == "ready" {
                        Event::Ready
                    } else if let Some(text) = line.strip_prefix("text ") {
                        Event::Text(text.to_owned())
                    } else {
                        continue;
                    };
                    if tx.unbounded_send(item).is_err() {
                        break;
                    }
                }
            });
            let run = (|| -> io::Result<i32> {
                writeln!(input, "{request}")?;
                loop {
                    if let Some(status) = child.try_wait()? {
                        return Ok(status.code().unwrap_or(1));
                    }
                    match commands.recv_timeout(Duration::from_millis(50)) {
                        Ok(paused) => {
                            writeln!(input, "{}", if paused { "pause" } else { "resume" })?
                        }
                        Err(RecvTimeoutError::Timeout) => (),
                        Err(RecvTimeoutError::Disconnected) => return Ok(0),
                    }
                }
            })();
            drop(input);
            if !matches!(child.try_wait(), Ok(Some(_))) {
                let _ = child.kill();
                let _ = child.wait();
            }
            let _ = read.join();
            run
        })();
        let message = match result {
            Ok(0) => "",
            Ok(3) => "Voice unavailable · Select an installed Windows voice",
            Ok(4) => "Install the selected Windows speech recognition language",
            _ => "Windows speech unavailable · Check audio devices and permissions",
        };
        let _ = events.unbounded_send(Event::Done(message));
    });
    (
        Session {
            id,
            paused: false,
            control,
        },
        stream,
    )
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use iced::futures::{StreamExt, executor::block_on};

    fn run_test(request: serde_json::Value) -> (bool, &'static str) {
        let (_session, mut stream) = start(1, request);
        let mut recognized = false;
        let mut done = "";
        while let Some(event) = block_on(stream.next()) {
            match event {
                Event::Text(s) => recognized |= !s.is_empty(),
                Event::Done(message) => done = message,
                Event::Ready => (),
            }
        }
        (recognized, done)
    }

    #[test]
    fn local_speech_round_trip_without_microphone_or_playback() {
        if std::env::var_os("JARVIS_TEST_SPEECH").is_none() {
            return;
        }
        let (recognized, done) = run_test(serde_json::json!({
            "mode":"test","text":"Good morning. How are you today?", "voice":"Microsoft David",
            "volume":100,"pitch":"+0","rate":0,"dialect":"en-US"
        }));
        assert_eq!(done, "");
        assert!(recognized);
    }

    #[test]
    fn missing_voice_and_language_report_clear_errors() {
        if std::env::var_os("JARVIS_TEST_SPEECH").is_none() {
            return;
        }
        let (_, missing_voice) = run_test(serde_json::json!({
            "mode":"test","text":"Hello", "voice":"__JarvisMissingVoice__", "language":"",
            "volume":100,"pitch":"+0","rate":0,"dialect":"en-US"
        }));
        assert_eq!(
            missing_voice,
            "Voice unavailable · Select an installed Windows voice"
        );
        let (_, missing_lang) = run_test(serde_json::json!({
            "mode":"test","text":"Hello", "voice":"Microsoft David", "language":"en",
            "volume":100,"pitch":"+0","rate":0,"dialect":"zz-ZZ"
        }));
        assert_eq!(
            missing_lang,
            "Install the selected Windows speech recognition language"
        );
    }
}
