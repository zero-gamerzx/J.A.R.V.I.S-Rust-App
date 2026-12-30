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
fn normalize(raw: &str) -> Option<usize> {
    let key = raw.trim().to_ascii_uppercase();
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
fn classify(tool: &str) -> usize {
    let tool = tool.trim();
    if let Some(i) = STATES.iter().position(|s| s.eq_ignore_ascii_case(tool)) {
        return i;
    }
    for (i, pattern) in [
        (
            5,
            r"(?i)^(gpt_researcher|delegate_task|deep_investigate|data_analyzer)|(?:^|[_\W])(deep_research|researcher?|delegate_task|delegate|investigate|investigation|analyzer?|analysis)(?:[_\W]|$)",
        ),
        (
            7,
            r"(?i)^(camera|mediapipe|deepface|vision|agent_s3|windows_mcp_snapshot|lidar)|(?:^|[_\W])(camera|mediapipe|deepface|vision|lidar|face_mesh|depth_scan)(?:[_\W]|$)",
        ),
        (
            8,
            r"(?i)^(memory|state_db|session|sqlite|savecorememory|retrievecorememory|savecore|retrievecore|vector_store)|(?:^|[_\W])(memory|state_db|sqlite|savecore|retrievecore|recall|checkpoint|vector_store|vectordb)(?:[_\W]|$)",
        ),
        (
            4,
            r"(?i)^(crawl4ai|browser_use|/search|google|web_scrape)|(?:^|[_\W])(search|browse|browser|crawl|crawler|scrape|scraper|google|web)(?:[_\W]|$)",
        ),
        (
            6,
            r"(?i)^(markitdown|code_|terminal_|shell_|bash_|file_edit)|(?:^|[_\W])(markitdown|code|coding|terminal|bash|shell|editor|edit|interpreter|exec_py)(?:[_\W]|$)",
        ),
    ] {
        if regex::Regex::new(pattern)
            .expect("static tool expression")
            .is_match(tool)
        {
            return i;
        }
    }
    9
}
