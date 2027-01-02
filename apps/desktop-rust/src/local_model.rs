//! One private loopback worker per app. Only explicit submissions start it.
use super::{Msg, Task};
use serde_json::json;
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdout, Command, Stdio},
    sync::Mutex,
};

pub type Reply = Result<String, &'static str>;
const ERROR: &str = "Local model unavailable. Check Ollama and qwen3:4b.";
const ERR_MISSING_OLLAMA: &str = "Ollama not found. Install Ollama for Windows.";
const ERR_MISSING_MODEL: &str = "Model qwen3:4b not found in local Ollama.";
const ERR_SERVER_START: &str = "Local Ollama server failed to start.";
const ERR_HTTP: &str = "Local Ollama returned an HTTP error.";
const ERR_TOO_LONG: &str = "Response too long. Try a shorter request.";

fn exit_error(code: Option<i32>) -> &'static str {
    match code {
        Some(3) => ERR_MISSING_OLLAMA,
        Some(4) => ERR_MISSING_MODEL,
        Some(5) => ERR_SERVER_START,
        Some(6) => ERR_HTTP,
        _ => ERROR,
    }
}

struct Worker {
    child: Child,
    output: BufReader<ChildStdout>,
}
static WORKER: Mutex<Option<Worker>> = Mutex::new(None);

impl Worker {
    fn launch() -> Result<Self, &'static str> {
        let root = std::env::var_os("SystemRoot").ok_or(ERROR)?;
        let mut cmd = Command::new(
            std::path::PathBuf::from(root).join("System32/WindowsPowerShell/v1.0/powershell.exe"),
        );
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("local_model.ps1"),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| ERROR)?;
        let output = BufReader::new(child.stdout.take().unwrap());
        Ok(Self { child, output })
    }
    fn wait_error(&mut self) -> &'static str {
        exit_error(self.child.wait().ok().and_then(|s| s.code()))
    }
    fn ask(&mut self, body: &str) -> Reply {
        if writeln!(self.child.stdin.as_mut().unwrap(), "{body}").is_err() {
            return Err(self.wait_error());
        }
        let mut line = String::new();
        match self.output.read_line(&mut line) {
            Ok(0) | Err(_) => Err(self.wait_error()),
            Ok(_) => parse(&line),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}

fn parse(line: &str) -> Reply {
    let reply: serde_json::Value = serde_json::from_str(line).map_err(|_| ERROR)?;
    if reply["done_reason"] == "length" {
        return Err(ERR_TOO_LONG);
    }
    let raw = reply["response"].as_str().ok_or(ERROR)?;
    let payload: serde_json::Value = serde_json::from_str(raw).map_err(|_| ERROR)?;
    let text = payload["answer"].as_str().ok_or(ERROR)?.trim();
    if text.is_empty() || text.contains("<think>") || text.contains("</think>") {
        return Err(ERROR);
    }
    Ok(text.into())
}

fn request(system: &str, input: &str) -> Reply {
    if input.trim().is_empty() {
        return Err("Enter text first");
    }
    if input.chars().count() > 3000 {
        return Err("Use up to 3,000 characters per request");
    }
    let mut worker = WORKER
        .try_lock()
        .map_err(|_| "Local model busy. Try again shortly.")?;
    if worker.is_none() {
        *worker = Some(Worker::launch()?)
    }
    // Constrain generation to a single answer even with the Thinking model.
    let input = input.replace("<|im_", "< |im_");
    let prompt = format!(
        "<|im_start|>system\n{system} Respond with JSON containing a single answer string.<|im_end|>\n<|im_start|>user\n{input}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"
    );
    let body = json!({"model":"qwen3:4b","stream":false,"raw":true,"keep_alive":"2m","prompt":prompt,
        "format":{"type":"object","properties":{"answer":{"type":"string"}},"required":["answer"],"additionalProperties":false},
        "options":{"stop":["<|im_end|>","<|im_start|>"],"num_ctx":4096,"num_predict":512,"temperature":0.3,"seed":42,"repeat_penalty":1.1,"num_thread":3}});
    let result = worker.as_mut().unwrap().ask(&body.to_string());
    if matches!(result, Err(err) if err != ERR_TOO_LONG) {
        *worker = None
    }
    result
}

pub fn ask(
    system: String,
    input: String,
    callback: impl Fn(Reply) -> Msg + Send + 'static,
) -> Task<Msg> {
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(request(&system, &input));
    });
    Task::perform(async move { rx.await.unwrap_or(Err(ERROR)) }, callback)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_output_must_be_complete() {
        assert!(parse("{}").is_err());
        assert!(parse(r#"{"done_reason":"length","response":"partial"}"#).is_err());
        assert!(parse(r#"{"response":"unstructured"}"#).is_err());
        assert!(parse(r#"{"response":"{\"answer\":\"<think>unfinished\"}"}"#).is_err());
        assert_eq!(
            parse(r#"{"response":"{\"answer\":\"  Hello  \"}"}"#),
            Ok("Hello".into())
        );
        assert!(request("", "   ").is_err());
        assert_eq!(exit_error(Some(3)), ERR_MISSING_OLLAMA);
        assert_eq!(exit_error(Some(4)), ERR_MISSING_MODEL);
        assert_eq!(exit_error(Some(5)), ERR_SERVER_START);
        assert_eq!(exit_error(Some(6)), ERR_HTTP);
        assert_eq!(exit_error(Some(99)), ERROR);
        assert_eq!(exit_error(None), ERROR);
    }
    #[test]
    fn installed_model() {
        if std::env::var_os("JARVIS_TEST_MODEL").is_none() {
            return;
        }
        let instruction = "Translate English into Spanish. Output the translation only.";
        let greeting = request(instruction, "hi").unwrap();
        assert_eq!(
            greeting.trim_matches(['¡', '!', '.']).to_lowercase(),
            "hola"
        );
        let answer = request(instruction, "Good morning").unwrap();
        assert!(answer.to_lowercase().contains("buenos días"));
        let answer = request("Answer with a number only.", "What is two plus two?").unwrap();
        assert!(answer.contains('4'));
        *WORKER.lock().unwrap() = None;
    }
}
