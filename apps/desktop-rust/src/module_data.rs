// Offline defaults from the Electron Modules components.
pub const VOICE_LABELS: [&str; 5] = [
    "Microsoft David - English (United States) (en-US)",
    "Microsoft Ravi - English (India) (en-IN)",
    "Microsoft Heera - English (India) (en-IN)",
    "Microsoft Mark - English (United States) (en-US)",
    "Microsoft Zira - English (United States) (en-US)",
];
pub const QUICK_PROMPTS: [&str; 4] = [
    "All primary subsystems are online and operating at maximum efficiency.",
    "Good morning, sir. I have prepared your daily diagnostic report and agenda.",
    "Warning: Security anomaly detected in network gateway. Engaging defensive protocols.",
    "Quantum neural parameters calibrated. Awaiting your direct command.",
];
pub const LANGS: [&str; 12] = [
    "English",
    "Spanish",
    "French",
    "German",
    "Italian",
    "Portuguese",
    "Russian",
    "Japanese",
    "Chinese (Simplified)",
    "Hindi",
    "Arabic",
    "Korean",
];
pub const DIALECTS: [&str; 10] = [
    "English (United States) (en-US)",
    "English (United Kingdom) (en-GB)",
    "English (India) (en-IN)",
    "Spanish (Spain) (es-ES)",
    "French (France) (fr-FR)",
    "German (Germany) (de-DE)",
    "Japanese (Japan) (ja-JP)",
    "Chinese (Mandarin) (zh-CN)",
    "Hindi (India) (hi-IN)",
    "Russian (Russia) (ru-RU)",
];
pub const PHRASES: [&str; 4] = [
    "All security protocols and autonomous background services are running normally.",
    "Good morning. How may I assist you with your projects today?",
    "Critical alert: Unauthorized access attempt blocked at firewall level.",
    "CPU and GPU temperatures are within optimal operating thresholds.",
];
pub const LABELS: [&str; 4] = [
    "System Briefing",
    "Greeting",
    "Emergency Protocol",
    "Hardware Diagnostic",
];
pub const DEFAULTS: [&str; 4] = [
    "Welcome back, sir. All core subsystems and neural networks are online and functioning within nominal parameters.",
    "Hello JARVIS, please analyze the real-time system metrics.",
    "Hola JARVIS, por favor analiza las métricas del sistema en tiempo real.",
    "# User System Notes\n\n- [x] Initialized JARVIS Neural Interface\n- [x] Configured Theme & HUD Parameters\n- [ ] Connected External Model API Keys\n\n*Created in JARVIS Digital Documentation Hub.*",
];
pub const DOCS: [(&str, &str, &str); 4] = [
    (
        "System Architecture & Neural Core",
        "Electron main process, IPC channels, and local Python neural services.",
        "### 🏛️ JARVIS Dual-Layer Architecture\n\nJARVIS combines a ultra-low latency **Electron Desktop Shell** with autonomous **Python Microservices**:\n\n1. **Frontend Interface (Electron / React 19 / Vite)**:\n   - Modern glassmorphic HUD designed with reactive State Management (Zustand).\n   - Real-time hardware telemetry (CPU, RAM, GPU, Network) polled via OS native handles.\n   - Dynamic Theme & Preset Engine with real-time CSS custom property injection.\n\n2. **Core AI Service (`apps/core-service` • Port 8765)**:\n   - Autonomous multi-agent coordination engine.\n   - Tool execution gateway with explicit permission sandboxing.\n   - Encrypted local OS keystore for zero-leak external model tokens.\n\n3. **Neural Voice Service (`services/voice-service` • Port 8766)**:\n   - WebSocket streaming audio synthesis and speech transcription.\n   - Bidirectional audio visualizer pipeline.",
    ),
    (
        "Voice Commands & NLP Triggers",
        "Voice activation phrases, system queries, and automation directives.",
        "### 🗣️ Vocal Command Protocol\n\nSpeak naturally to JARVIS using any of the following standard protocols:\n\n- **System Diagnostics**:\n  - *\"JARVIS, report system status\"* — Live metrics on CPU, Memory, GPU & Network.\n  - *\"Run diagnostics sequence\"* — Audits all microservice ports and background daemons.\n\n- **Workspace Automation**:\n  - *\"Open terminal and run build\"* — Automatically launches shell and passes compilation commands.\n  - *\"Create note titled Project Roadmap\"* — Appends new persistent document in Notes module.\n  - *\"Search web for latest AI news\"* — Dispatches autonomous agent query with summary citations.\n\n- **Theme & HUD Control**:\n  - *\"Switch theme to Stark Arc Reactor\"* — Activates blue cyan HUD preset.\n  - *\"Activate privacy lock\"* — Engages biometric and 4-digit PIN security shield.",
    ),
    (
        "Autonomous Tool Sandboxing",
        "Security risk levels, execution gating, and audit logging.",
        "### 🛡️ Tool Sandboxing & Permission Matrix\n\nEvery action JARVIS performs on your local PC is classified by risk:\n\n| Risk Level | Trigger Mode | Action Examples |\n| :--- | :--- | :--- |\n| **LOW** | Auto-executed | Read system info, fetch public web pages, search local notes |\n| **MEDIUM** | Gated / Confirmed | Execute shell scripts, modify configuration files |\n| **HIGH** | Explicit Confirmation | Terminate active OS tasks, install software packages |\n| **CRITICAL**| Vault PIN Required | Modify master encryption keys, format storage directories |\n\n> [!NOTE]\n> Tool permissions can be permanently granted or revoked inside **Settings ➔ Permissions** at any time.",
    ),
    (
        "Keyboard Shortcuts & Quick Access",
        "Global accelerators, window shortcuts, and terminal toggles.",
        "### ⌨️ Global Accelerators & Hotkeys\n\n- **`Alt + Space`**: Toggle JARVIS Mini-Overlay (Floating HUD)\n- **`Ctrl + T`**: Switch immediately to Terminal Console\n- **`Ctrl + M`**: Toggle Microphone Active / Standby\n- **`Ctrl + Shift + S`**: Open Settings Command Center\n- **`Ctrl + L`**: Clear current chat or terminal session\n- **`Esc`**: Exit full-screen / Close active modals",
    ),
];
