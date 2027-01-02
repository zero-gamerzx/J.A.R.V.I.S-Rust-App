# J.A.R.V.I.S. Next-Gen Native Platform — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Evolve the verified native Rust desktop app (`apps/desktop-rust`) into a single, cohesive, high-performance, theme-unified J.A.R.V.I.S. platform featuring full-scene theming, RustyFiles-based File Manager, ChatGPT-style Chat (`Chats`/`Work` + `Scheduled Tasks` & `Agents`), Alacritty/ConPTY Terminal, MIT `RustWTM`-inspired Task Manager, fast pure-Rust Apps launcher, practical API/Gateway/Model manager, inline Dashboard model downloader, pure-Rust Hermes Agent integration (unified across Chat and Voice), and permission-gated Skydive-style real-time voice + screen-action control.

**Architecture:** Convert `apps/desktop-rust` into a single Cargo workspace (`crates/*` + `apps/desktop-rust` UI binary) that compiles into **one standalone Windows executable (`Jarvis.exe`)**. Keep the backend **100% Rust** (`tokio`, `reqwest`, `rusqlite` FTS5, `sysinfo`, `alacritty_terminal`, `portable-pty`, custom MCP JSON-RPC client, optional `axum` loopback server) with an **optional, opt-in stdio MCP escape hatch** only for external Python tools the user chooses to attach later — zero Python interpreter required to launch or run the app, and zero external repo clones linked inside the workspace.

**Tech Stack:** Rust (edition 2024), Iced 0.14 (`wgpu` + WGSL, Vulkan default `vsync`), `tokio`, `reqwest`, `rusqlite` (`bundled` + `fts5`), `sysinfo`, `alacritty_terminal` (Apache-2.0), `portable-pty` (MIT), `windows-sys` / `windows` (ConPTY, DPAPI/Credential Manager, Shell icons, screen capture, UIA), `notify` (file watching), `zip` / `sevenz-rust` (archive browsing), `cron` / `chrono`, optional `axum` (loopback OpenAI-compatible API).

**Spec:** User requirements provided on `2027-01-02` (this plan supersedes the old parity-only queue after build `132` / `7DD347AC…` completed the migration).

---

## Backend Language Decision: Rust vs. Python

**Decision: Rust backend (with optional, isolated stdio/MCP plugin support for Python tools only if a user attaches them later).**

| Criterion | Rust Backend (Chosen) | Python Backend (Rejected for Core) |
|---|---|---|
| Single-app distribution | One native `Jarvis.exe`, no bundled interpreter/`venv`/`pip` | Requires shipping Python + wheels (~200–600 MB) and fragile env setup |
| Performance & memory | Zero GIL, native `tokio` concurrency, ~100 MB idle RAM, µs in-process channels | GIL contention, HTTP/IPC serialization overhead, 400–800+ MB idle RAM |
| Native subsystems | `rustyfiles` core, `alacritty_terminal`, `portable-pty`, `sysinfo`, `rusqlite`, `wgpu` are all Rust | Would still need Rust bindings/sidecars for terminal, files, and task monitor |
| Hermes Agent parity | Re-implements Hermes's clean loop, transports, FTS5 memory, `SKILL.md` skills, cron, subagents & MCP natively (MIT license) | Cloning `NousResearch/hermes-agent` violates the user's "single app, no cloned repo linked" rule |
| Voice & Skydive future | Native duplex audio/WebRTC/ONNX (`ort` / `cpal`) or BYO Realtime APIs; optional isolated Python MCP worker only for niche ML libraries | Faster for quick ML prototypes, but worse latency and packaging as the main backend |

---

## Open-Source Research & License Verification

| Subsystem | Upstream Repo / Crate | License | Integration Decision |
|---|---|---|---|
| **File Manager** | `gelenmedya/rustyfiles` (`rf-core`, `rf-archive` architecture) | **MIT** | Port/adapt pure-Rust backend logic (off-UI-thread directory scan, virtual rows, archive browsing, watcher, Quick Look preview) into `crates/jarvis-files`. **Do NOT pull `rf-gpui`** — render strictly with Iced 0.14 in J.A.R.V.I.S. theme. |
| **Terminal** | `alacritty_terminal` + `portable-pty` (referenced from `kemokempo/iced_term`) | **Apache-2.0** / **MIT** | Embed `alacritty_terminal` grid/VTE parser + `portable-pty` Windows ConPTY in `crates/jarvis-terminal`. Build a thin Iced 0.14 canvas/grid widget directly over it (avoids `iced_term` Iced version mismatch and keeps 100% theme control). |
| **Task Manager** | `RustWTM/RustWTM` (`wtm-sys`, `wtm-core` patterns) + `sysinfo` | **MIT** / **MIT** | Adapt process tree, resource ring buffers ("time travel" history), startup apps, services, users, and port/handle inspection in `crates/jarvis-sysmon`. **Explicitly REJECT `Ray-lea/Argus` (`AGPL-3.0-or-later`)** to avoid copyleft contamination. |
| **Agent Core** | `NousResearch/hermes-agent` (architectural reference only) | **MIT** | Re-implement natively in Rust (`crates/jarvis-providers`, `jarvis-memory`, `jarvis-skills`, `jarvis-mcp`, `jarvis-scheduler`, `jarvis-tools`, `jarvis-agent`). **Zero Python repo cloning/linking.** |
| **Skydive Voice + Desktop Agent** | `saadkamal/opensky` (**MIT**) / `Valen-Team/open-skydive` (**Apache-2.0**) | **MIT** / **Apache-2.0** | Port the voice + screenshot/OCR + action-loop design cleanly into `crates/jarvis-voice` & `crates/jarvis-skydive` using local models or user API keys. **Explicitly REJECT `dyhhhhhh/chatgpt-web-voice`**, which intercepts ChatGPT.com web tokens and risks account/ToS violations. |

---

## Global Constraints

- **Single app & single Cargo workspace:** compiles to one `Jarvis.exe`; no cloned upstream repos linked inside the workspace.
- **Preservation:** never touch `.data/phase-6b/electron-original/electron.zip`, `.data/phase-6c/source.zip`, `%LOCALAPPDATA%\JarvisNative\data\profile.json`, or historical logs under `docs/native-parity/`, `docs/phase-5/`, `docs/phase-6a/`.
- **Renderer safety:** keep Iced 0.14 + `wgpu` (WGSL) + Vulkan `ICED_PRESENT_MODE=vsync`; **never replace `StagingBelt` with `Queue::write_buffer` on DX12**.
- **Theme integrity:** all tabs (File Manager, Terminal, Task Manager, Apps, Chat, Settings, Dashboard, Modules, Notes, Gallery, Phone) derive every color, border, glow, scrollbar, chart, and ANSI palette from the active `ThemeTokens` struct — never embed third-party themes.
- **Security & permissions:** API keys stored via Windows Credential Manager / DPAPI (`CryptProtectData`), never logged or stored in plaintext JSON. Agent shell commands, file writes/deletes, process termination, and Skydive GUI actions sit behind an explicit permission mode (`ReadOnly` | `Ask` | `AllowList` | `Autonomous`) with confirmation modal, audit log, and global kill-switch hotkey.
- **Test hygiene:** automated tests use synthetic isolated temp profiles/directories and **never** move the user's physical cursor or steal foreground focus.
- **Performance bar (unmodified thresholds):** `>= 99%` frame intervals `<= 14.67 ms` at 75 Hz (`1920×1032` and `1280×800`), worst gap `<= 50 ms`, p95 input latency `< 50 ms`, `>= 1,800 s` endurance with flat `gpu_committed` and `handles`, `cargo fmt --check`, `cargo clippy --release --locked --all-targets -- -D warnings`.

## Review Focus

1. **Large directories & slow/disconnected drives in File Manager** (100k+ entries, unreadable permissions, symlinks, zip bombs): UI must stay 75 fps while scanning off-thread, cap preview/archive reads, and never panic on `AccessDenied` or broken symlinks.
2. **True full-scene theme switch including glass blur & custom fonts:** changing between Emerald, MCU Orange, and Arc Blue must update shader backplate, ambient lights, particles, orb, glass, borders, scrollbars, charts, and terminal ANSI colors in one frame with zero stale textures or missing-font crashes (graceful fallback to system sans/mono).
3. **ConPTY / terminal resize storm & binary/ANSI flood:** rapid resize to `400×620` or dumping huge ANSI output must not deadlock the PTY reader thread, leak buffers, or drop frame cadence.
4. **Secrets & untrusted agent actions:** API keys must never leak to logs, crash dumps, or model context; prompt injection inside fetched web pages/files must never bypass permission confirmation for shell, file-delete, process-kill, or Skydive click/type actions.
5. **Cancelled/failed model downloads & offline startup:** network drops, disk-full, or user cancellation during a local model pull must clean up partial `.part` files, show actionable errors beside the selector, and never freeze Chat or Voice.

---

## Target Cargo Workspace Layout

```text
apps/desktop-rust/
├── Cargo.toml                  # Workspace root + jarvis-app (bin: Jarvis.exe)
├── src/                        # Iced 0.14 UI shell, views, WGSL shaders, theme
│   ├── main.rs
│   ├── theme.rs                # ThemeTokens (Emerald / MCU Orange / Arc Blue), fonts, blur
│   ├── scene.rs / scene.wgsl   # Full theme-uniform backplate, lights, particles, orb, backdrop blur
│   ├── ui.rs                   # Top nav bar (adds FILES), Dashboard + Model/Thinking popover
│   ├── views/
│   │   ├── files.rs            # File Manager UI (app-themed RustyFiles layout)
│   │   ├── chat.rs             # ChatGPT-style UI (Chats / Work, Scheduled Tasks, Agents sidebar)
│   │   ├── terminal.rs         # Iced 0.14 Alacritty/ConPTY grid widget + frosted chrome
│   │   ├── task_manager.rs     # RustWTM-inspired themed views + historical graphs
│   │   ├── apps.rs             # Fast cached launcher UI
│   │   ├── settings.rs         # Personalization, Fonts/Blur, API Keys, Gateways, Models, Permissions, Agent, Voice
│   │   └── model_popover.rs    # Creative Dashboard Local model browser + live download progress
│   ├── modules.rs / recovery.rs / native.rs / shell.rs / speech.rs
└── crates/
    ├── jarvis-core/            # Shared config, event bus, permission policy, secret store (DPAPI), errors
    ├── jarvis-files/           # Off-UI-thread fs scanner, watcher, ops queue, archive browser, Quick Look
    ├── jarvis-terminal/        # alacritty_terminal + portable-pty ConPTY manager, multi-tab sessions, themes
    ├── jarvis-sysmon/          # sysinfo + Windows Win32 process/service/startup/port/ring-buffer monitor
    ├── jarvis-apps/            # Parallel Windows Start Menu / Registry / AppX scanner + icon cache + fuzzy search
    ├── jarvis-providers/       # Unified streaming LLM trait (Ollama, OpenAI-compat, Anthropic, custom gateways) + model downloader
    ├── jarvis-memory/          # SQLite WAL + FTS5 persistent sessions, semantic notes, audit log
    ├── jarvis-skills/          # SKILL.md parser/registry/self-improvement CRUD + validation
    ├── jarvis-mcp/             # MCP client (stdio + Streamable HTTP/SSE) with tool allow/deny lists
    ├── jarvis-scheduler/       # Persistent cron/interval Scheduled Tasks runner (SQLite-backed)
    ├── jarvis-tools/           # Sandboxed built-in tools (files, shell, web, sysmon, memory, notes, schedule)
    ├── jarvis-agent/           # Hermes-style agent loop, Work/Chat modes, subagent delegation, optional axum loopback API
    ├── jarvis-voice/           # Duplex mic capture, VAD, barge-in, STT/TTS traits (System.Speech + local/API engines)
    └── jarvis-skydive/         # Screen capture, UIA/OCR/vision grounding, overlay annotations, gated desktop action loop
```

---

## Phase 1 — Foundation, Workspace & Full Theme Engine

### Task 1: Convert `apps/desktop-rust` to a Cargo Workspace & Add `jarvis-core`

**Files:**
- Modify: `apps/desktop-rust/Cargo.toml`
- Create: `apps/desktop-rust/crates/jarvis-core/{Cargo.toml,src/lib.rs,src/secrets.rs,src/permissions.rs,src/events.rs}`

**Interfaces:**
- Produces:
  - `SecretStore::get/set/delete(key: &str) -> Result<Option<String>>` (DPAPI / Windows Credential Manager, in-memory fake for tests)
  - `PermissionMode` (`ReadOnly`, `Ask`, `AllowList`, `Autonomous`), `PermissionGate::check(action: &ActionRequest) -> Decision`
  - `EventBus` (`tokio::sync::broadcast`) carrying typed `CoreEvent` updates (downloads, agent tool calls, voice state, scheduler ticks, sysmon alerts)

- [ ] **Step 1: Write failing unit tests in `jarvis-core`** asserting DPAPI round-trip via test scope, zero plaintext key in `Debug` output (`SecretValue`), and `PermissionGate` denying `ShellExec` / `FileDelete` / `ProcessKill` / `GuiInput` in `ReadOnly` and returning `NeedsApproval` in `Ask`.
- [ ] **Step 2: Run `cargo test -p jarvis-core` — expect FAIL (crate missing).**
- [ ] **Step 3: Scaffold workspace `Cargo.toml` (keeping `cryoglyph` patch, `opt-level = 2`, and `jarvis-probe` binary name alias or `Jarvis.exe` output) and implement `jarvis-core`.**
- [ ] **Step 4: Run `cargo test -p jarvis-core` and existing `cargo test --locked --release` — expect PASS (49/49 preserved).**
- [ ] **Step 5: Verify no live profiles or archives touched (`SHA256SUMS.txt` unchanged).**

### Task 2: True Full-Scene Theme Engine, Fonts & Glass Blur (`theme.rs`, `scene.rs`, `scene.wgsl`)

**Files:**
- Create: `apps/desktop-rust/src/theme.rs`
- Modify: `apps/desktop-rust/src/scene.rs`, `apps/desktop-rust/src/scene.wgsl`, `apps/desktop-rust/src/presets.json`, `apps/desktop-rust/src/utility.rs` (`Prefs` extended with `font_family`, `mono_family`, `font_scale`, `blur_strength`, `glass_opacity`, `glow_intensity`, `reduced_motion`, `motion_speed`), `apps/desktop-rust/src/ui.rs`

**Interfaces:**
- Produces:
  - `ThemePreset`: `Emerald` (Matrix green `#10b981` / `#06b6d4`), `JarvisOrange` (MCU Stark amber/orange `#ff8c1a` / `#f59e0b` / `#b45309`, warm obsidian-bronze backplate), `ArcBlue` (Arc-reactor blue `#0ea5e9` / `#38bdf8` / `#1d4ed8`, deep arctic-navy backplate)
  - `ThemeTokens` (derived colors for primary, secondary, bg stops `[4]`, ambient lights `[3]`, particle near/far, orb tint, surface, border, glow, text, muted, danger, success, warning, `ansi: [Color; 16]`, `chart_series: [Color; 4]`)
  - `ThemeTokens::to_shader_uniforms(&self) -> ThemeUniforms` (extends `Params` in `scene.wgsl` keeping `StagingBelt` intact and preserving `bg_pipeline` quarter-res optimization)
  - `BlurPass` or weighted multi-tap shader backdrop tint driven by `blur_strength` (`0.0..=1.0`) — keeping frame time `<= 14.67 ms` on Intel UHD 630!

- [ ] **Step 1: Write failing unit tests in `theme.rs`** verifying all 3 presets produce distinct luminance/hue profiles for `bg_stops`, `ambient_lights`, `particle_near`, `orb_tint`, and `ansi[16]`; custom hex overrides merge cleanly; `Prefs::parse` validates `font_scale` (`0.8..=1.4`), `blur_strength` (`0..=100`), missing font names fall back cleanly without panic, and legacy `utility-v1.json` still deserializes via `#[serde(default)]`.
- [ ] **Step 2: Run tests — expect FAIL.**
- [ ] **Step 3: Replace hardcoded green/teal RGB stops (`scene.wgsl:52-58, 153-163`) with uniform-driven `bg_stops`, `light_colors`, `particle_colors`, and `blur_strength`; expose `ThemeTokens` across `ui.rs`, `utilities_view.rs`, `modules.rs`, and `workspace.rs`.**
- [ ] **Step 4: Build & run unit tests + verify all 3 themes visually (`Emerald`, `JarvisOrange`, `ArcBlue`) and confirm zero green pixels leak in `JarvisOrange` / `ArcBlue` backplate screenshots.**
- [ ] **Step 5: Quick Vulkan `vsync` cadence smoke check on Intel UHD 630 (`>= 99%` `<= 14.67 ms`) to ensure blur/uniform changes don't regress GPU cost.**

---

## Phase 2 — Native Rust Tabs & UI Overhaul

### Task 3: `jarvis-files` + App-Themed `FILES` Tab (RustyFiles Architecture)

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-files/{Cargo.toml,src/lib.rs,src/scanner.rs,src/ops.rs,src/archive.rs,src/watch.rs,src/preview.rs}`
- Create: `apps/desktop-rust/src/views/files.rs`
- Modify: `apps/desktop-rust/src/shell.rs` (`TABS`: add `"FILES"`), `apps/desktop-rust/src/ui.rs`

**Interfaces:**
- Produces:
  - `FileService::list_dir(path, opts, cancel) -> Receiver<DirChunk>` (streams sorted batches off UI thread; supports cancellation)
  - `FileService::list_archive(zip_or_7z_path, inner_path) -> Result<Vec<FileEntry>>` (read-only virtual browse for ZIP/7z/tar with size & entry caps against zip bombs)
  - `FileOp`: `Copy`, `Move`, `Rename`, `Trash` (Recycle Bin by default, never silent permanent delete), `Mkdir`, with progress stream + cancel
  - `FileWatcher` (`notify` crate, debounced incremental refresh)
  - `QuickLookPreview`: text/code snippet, metadata, image thumbnail (bounded bytes)

- [ ] **Step 1: Write failing tests in `jarvis-files`** covering synthetic 20k-file dir chunking & cancellation, `AccessDenied`/broken symlink resilience, archive browse + zip-bomb entry limit rejection, and Trash/Rename/Copy/Move round-trip inside `tempfile::tempdir()`.
- [ ] **Step 2: Run `cargo test -p jarvis-files` — expect FAIL.**
- [ ] **Step 3: Implement `jarvis-files` (referencing MIT `gelenmedya/rustyfiles` `rf-core`/`rf-archive` architecture, zero `rf-gpui`) and build Iced 0.14 `views/files.rs` with tabs, optional dual-pane toggle, breadcrumbs, search/filter, virtualized visible rows, drag/drop path copy, command palette, and Quick Look pane — styled strictly with `ThemeTokens`.**
- [ ] **Step 4: Verify unit tests + synthetic hidden-window UI check (create/browse/filter/rename/zip browse/theme switch across all 3 presets).**

### Task 4: `jarvis-terminal` + Redesigned `TERMINAL` Tab (`alacritty_terminal` + `portable-pty`)

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-terminal/{Cargo.toml,src/lib.rs,src/session.rs,src/theme_map.rs}`
- Create: `apps/desktop-rust/src/views/terminal.rs`
- Modify: `apps/desktop-rust/src/panels.rs` (migrate terminal state, keep file-explorer compatibility until replaced by `FILES`)

**Interfaces:**
- Produces:
  - `TerminalSession::spawn(shell: ShellKind, cwd, cols, rows, event_tx) -> Result<Self>` (Windows PowerShell, Command Prompt, Git Bash, WSL if installed)
  - `TerminalSession::write(&self, bytes)`, `resize(&self, cols, rows)`, `snapshot(&self) -> GridSnapshot`, `copy_selection(&self) -> String`, `search(&self, query)`
  - `terminal_palette(tokens: &ThemeTokens) -> [Rgb; 16]` (full theme-matched ANSI colors, cursor, selection, background translucency)

- [ ] **Step 1: Write failing tests in `jarvis-terminal`** verifying ANSI/256/truecolor parsing, resize reflow (`400×620` <-> `1920×1032`), scrollback cap under a 50k-line flood without unbounded memory growth, and Unicode/CJK cell widths (`unicode-width`).
- [ ] **Step 2: Run `cargo test -p jarvis-terminal` — expect FAIL.**
- [ ] **Step 3: Implement `alacritty_terminal` (Apache-2.0) + `portable-pty` (MIT) backend and a sleek frosted-HUD Iced 0.14 terminal canvas widget (`views/terminal.rs`): header bar with shell switcher, tab pills, cwd badge, search bar, split pane button, font/ligature from `ThemeTokens`, glowing cursor, theme-harmonized translucent glass panel (no harsh black box!).**
- [ ] **Step 4: Run tests + synthetic PTY round-trip test (`echo hello`, resize storm, ANSI flood, Ctrl+C interrupt) and visual capture in all 3 themes.**

### Task 5: `jarvis-sysmon` + Upgraded `TASK MANAGER` Tab (`sysinfo` + MIT `RustWTM` Patterns)

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-sysmon/{Cargo.toml,src/lib.rs,src/history.rs,src/startup.rs,src/services.rs,src/ports.rs}`
- Create: `apps/desktop-rust/src/views/task_manager.rs`
- Modify: `apps/desktop-rust/src/utility.rs`, `apps/desktop-rust/src/utilities_view.rs`

**Interfaces:**
- Produces:
  - `SysmonService` (background 1 Hz sampler, bounded ring buffer storing last 1 hour of CPU/RAM/Disk/Net/GPU/per-process snapshots for "time travel" inspection)
  - `ProcessRow`, `PerfSample`, `StartupItem`, `ServiceRow`, `UserSession`, `PortRow`
  - `end_process(pid: u32, gate: &PermissionGate) -> Result<()>` (requires explicit user confirmation, refuses critical OS PIDs!)

- [ ] **Step 1: Write failing tests in `jarvis-sysmon`** for ring-buffer retention cap, sorting/filtering determinism, critical-PID protection, and `PermissionGate` enforcement.
- [ ] **Step 2: Run `cargo test -p jarvis-sysmon` — expect FAIL.**
- [ ] **Step 3: Implement live sampling via `sysinfo` + Win32 APIs (MIT `RustWTM` architecture; **no AGPL `Argus` code**) and themed `views/task_manager.rs` (Processes grouped/flat, Performance live canvas charts with interactive time-travel scrubber, Startup Apps, Users, Details + listening ports, Services).**
- [ ] **Step 4: Run tests + verify zero UI stalls and `< 1%` CPU overhead during idle sampling.**

### Task 6: `jarvis-apps` + Fast Pure-Rust `Apps` Tab

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-apps/{Cargo.toml,src/lib.rs,src/scan.rs,src/icons.rs,src/index.rs}`
- Create: `apps/desktop-rust/src/views/apps.rs`

**Interfaces:**
- Produces:
  - `AppIndex::refresh_async(cache_path) -> Receiver<AppScanEvent>` (parallel scan of Start Menu `.lnk`, `HKLM/HKCU` Uninstall/App Paths, optional `Get-StartApps` fallback off-thread, disk cache for instant startup `< 20 ms`)
  - `AppIndex::search(query: &str) -> &[AppEntry]` (case-folded fuzzy subsequence match, pinned/recent boost)
  - `launch_app(entry: &AppEntry) -> Result<()>` (no shell injection; direct `ShellExecuteW` / validated target)

- [ ] **Step 1: Write failing tests in `jarvis-apps`** covering synthetic `.lnk`/manifest indexing, cache load/invalidation, fuzzy ranking (sub-millisecond on 2,000 synthetic apps), and deduplication.
- [ ] **Step 2: Run `cargo test -p jarvis-apps` — expect FAIL.**
- [ ] **Step 3: Implement `jarvis-apps` with lazy async icon extraction & LRU cache, and themed `views/apps.rs` with category pills, pinned favorites, instant search box, grid/list toggle, reveal-in-`FILES` button, and right-click/menu actions.**
- [ ] **Step 4: Run tests + measure cold/warm index time (`< 50 ms` warm cache).**

### Task 7: ChatGPT-Style `CHAT` Tab (`Chats` / `Work` + Left Sidebar `Scheduled Tasks` & `Agents`)

**Files:**
- Create: `apps/desktop-rust/src/views/chat.rs`
- Modify: `apps/desktop-rust/src/workspace.rs`, `apps/desktop-rust/src/shell.rs`

**Interfaces:**
- Consumes: `jarvis-memory` (Task 10), `jarvis-agent` (Task 11), `jarvis-scheduler` (Task 11)
- Produces:
  - **Modes reduced from 3 → 2:** `Chats` (conversational, quick Q&A, voice-synced threads) and `Work` (agentic multi-step tasks, tool-call trace cards, file/terminal diff previews, approval chips). Removes `Normal Chat`, `Code Workspace`, `Cowork`.
  - **ChatGPT-style collapsible left sidebar:**
    - Top actions: `New chat`, `Search chats`
    - Navigation items: **`Scheduled Tasks`**, **`Agents`** (initially these two, extensible)
    - Pinned & chronological thread history (rename, archive, delete, export markdown)
  - **Main view switches cleanly** between active conversation (`Chats` / `Work`), `Scheduled Tasks` manager (create/edit/pause/run-now/history), and `Agents` hub (active subagents, built-in/custom personas, skills attached, live run logs).

- [ ] **Step 1: Write failing tests** for mode migration (legacy 3-mode state loads cleanly mapping `Normal Chat → Chats`, `Code Workspace`/`Cowork → Work`), sidebar view transitions, message streaming buffer, tool-call card collapse/expand, and search filtering.
- [ ] **Step 2: Run tests — expect FAIL.**
- [ ] **Step 3: Build `views/chat.rs` matching `ThemeTokens` with smooth streaming markdown, code copy button, inline tool-call progress cards, approval banner, and file-attach button (opens `FILES` picker).**
- [ ] **Step 4: Verify unit tests + hidden-window navigation across `Chats`, `Work`, `Scheduled Tasks`, and `Agents`.**

### Task 8: Upgraded `SETTINGS` (Personalization, Fonts, Blur, Practical API Keys, Gateways & Model Downloads)

**Files:**
- Create: `apps/desktop-rust/src/views/settings.rs`
- Modify: `apps/desktop-rust/src/utilities_view.rs`, `apps/desktop-rust/src/utility.rs`

**Sections:**
1. `General` — designation, startup preferences, data/profile backup & export, tab visibility toggles.
2. `Personalization` — 3 full-scene theme cards (**Emerald**, **MCU J.A.R.V.I.S. Orange**, **Arc Blue**) with live mini-preview, **custom accent/secondary/background pickers**, **Font family** (UI + monospace) & **Font scale slider**, **Glass blurriness slider**, **Panel opacity**, **Glow intensity**, **Animation speed**, **Reduced motion**, `Reset Defaults`.
3. `API Keys & Gateways` — searchable/filterable provider list (Ollama, OpenRouter, OpenAI, Anthropic, Groq, Gemini, Custom OpenAI-compatible, Custom Anthropic-compatible), **Add / Edit / Duplicate / Test Connection / Show-Hide / Copy / Delete** buttons, custom base URL & headers, latency/health badge, DPAPI secret storage indicator, per-provider default model.
4. `Local Models` — installed model list (size, quant, last used, delete), downloadable curated catalog + custom model tag pull, active download queue with progress bar, MB/s, ETA, pause/cancel, disk-free readout, hardware RAM/VRAM fit badge (e.g., flags models too big for 16 GB RAM + Intel UHD 630).
5. `AI Parameters` — temperature, top_p, max tokens, context length, thinking-budget toggle, system prompt template.
6. `Agent & Tools` (Hermes config) — permission mode (`ReadOnly` | `Ask` | `AllowList` | `Autonomous`), tool allow/deny toggles, MCP servers manager (add/edit/test/enable stdio & HTTP servers), Skills manager (`SKILL.md` viewer/editor/import/export), optional loopback OpenAI-compatible API server toggle (`127.0.0.1:8642`, off by default, random API key).
7. `Voice & Skydive` — mic/speaker device selection, STT/TTS engine choice, wake word / push-to-talk / kill-switch hotkey, barge-in sensitivity, Skydive screen-control safety toggle (disabled by default until explicitly enabled).
8. `Permissions`, `Security` (audit log viewer + secret rotation), `About` (versions, licenses, diagnostics export).

- [ ] **Step 1: Write failing tests** for API provider CRUD (no secret leaked in serialized config JSON), gateway URL validation (reject malformed/empty), font/blur preference clamping, and hardware-fit badge calculation.
- [ ] **Step 2: Run tests — expect FAIL.**
- [ ] **Step 3: Implement `views/settings.rs` consuming `SecretStore`, `ThemeTokens`, and `jarvis-providers`.**
- [ ] **Step 4: Run tests + verify all 8 sections visually across all 3 themes.**

### Task 9: Creative Dashboard Model & Thinking Selector + Inline Local Model Downloader

**Files:**
- Create: `apps/desktop-rust/src/views/model_popover.rs`
- Modify: `apps/desktop-rust/src/ui.rs` (Dashboard mode/model bar)

**Design (anchored hover/click popover beside the Dashboard Model & Thinking chip):**
- Primary compact pill on Dashboard: `[ LOCAL | CLOUD | ADAPTIVE ] · [ model-name ▾ ] · [ Thinking: Off/Low/High ]` + subtle inline circular progress ring whenever a download is active.
- Hovering or clicking `LOCAL` (or the model pill) opens a **frosted floating drawer/popover** directly beside the selector with two columns:
  - **Installed Models** (one-click switch, VRAM/RAM tag, context size, quick benchmark/test button)
  - **Available to Download** (search, capability badges: `Chat`, `Tools`, `Vision`, `Fast`, `Reasoning`, size, **fit indicator for this PC**, `Pull` button)
- **Side download status rail** anchored alongside the popover (and persists as a compact badge on the Dashboard when closed): shows live progress bar, downloaded/total bytes, speed, ETA, and `Cancel` / `Retry` buttons.
- `CLOUD` tab lists configured API Keys / Custom Gateways with health dot + one-click switch (or shortcut to `SETTINGS → API Keys & Gateways`).
- `ADAPTIVE` lets users choose routing pair (`Fast Local` + `Strong Cloud/Local`) and thinking escalation rule.

- [ ] **Step 1: Write failing tests** for popover open/close state, model switch preserving active chat thread, download progress state transitions (`Queued → Downloading → Verifying → Installed | Cancelled | Failed`), and cleanup of partial state on cancel/error.
- [ ] **Step 2: Run tests — expect FAIL.**
- [ ] **Step 3: Implement `model_popover.rs` backed by `jarvis-providers::ModelManager`.**
- [ ] **Step 4: Run tests + verify popover layout at `1920×1032`, `1280×800`, and `400×620` (becomes bottom sheet at narrow width).**

---

## Phase 3 — Native Rust Hermes Agent Integration (Single App)

### Task 10: `jarvis-providers` & `jarvis-memory` (Streaming LLM Transports, Model Puller, FTS5 Store)

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-providers/{Cargo.toml,src/lib.rs,src/ollama.rs,src/openai.rs,src/anthropic.rs,src/catalog.rs,src/downloader.rs}`
- Create: `apps/desktop-rust/crates/jarvis-memory/{Cargo.toml,src/lib.rs,src/schema.sql,src/sessions.rs,src/memory.rs,src/audit.rs}`

**Interfaces:**
- Produces:
  - `#[async_trait] ProviderTransport::stream(req: ChatRequest, cancel: CancellationToken) -> Result<BoxStream<StreamEvent>>` (deltas, thinking tokens, tool calls, usage, finish reason)
  - `ModelManager::list_installed/list_catalog/pull(tag, progress_tx, cancel)/delete(tag)` (supports Ollama loopback `/api/pull` streaming JSON with `OLLAMA_NO_CLOUD=1`, plus GGUF/custom registry fallback messaging; handles cancel + error cleanup cleanly)
  - `MemoryStore` (SQLite WAL + FTS5): `threads`, `messages`, `tool_calls`, `memories` (user profile + facts + recall ranking), `scheduled_tasks`, `agent_runs`, `audit_log`

- [ ] **Step 1: Write failing tests** with mock loopback HTTP server (SSE chunking, tool-call delta assembly, Anthropic vs OpenAI vs Ollama payloads, pull cancellation cleanup, timeout mapping) and SQLite FTS5 tests (Unicode search, migration idempotency, WAL concurrency, audit log append-only).
- [ ] **Step 2: Run `cargo test -p jarvis-providers -p jarvis-memory` — expect FAIL.**
- [ ] **Step 3: Implement both crates cleanly (preserving existing `OLLAMA_NO_CLOUD=1` safety and structured JSON fallback for `qwen3:4b`).**
- [ ] **Step 4: Run `cargo test -p jarvis-providers -p jarvis-memory` + live opt-in Ollama smoke test (`JARVIS_TEST_MODEL=1`).**

### Task 11: `jarvis-skills`, `jarvis-mcp`, `jarvis-scheduler`, `jarvis-tools` & `jarvis-agent` (Hermes Core)

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-skills/{Cargo.toml,src/lib.rs}` (`SKILL.md` YAML frontmatter loader, registry, agent-authored skill creation/refinement with diff preview & user approval)
- Create: `apps/desktop-rust/crates/jarvis-mcp/{Cargo.toml,src/lib.rs,src/stdio.rs,src/http.rs}` (MCP client with tool allow/deny lists, timeouts, crash isolation — allows attaching optional Python MCP servers later!)
- Create: `apps/desktop-rust/crates/jarvis-scheduler/{Cargo.toml,src/lib.rs}` (SQLite-persisted cron/interval runner, pause/resume/run-now, missed-run policy, run history)
- Create: `apps/desktop-rust/crates/jarvis-tools/{Cargo.toml,src/lib.rs}` (built-in tools wired to `jarvis-files`, `jarvis-terminal`, `jarvis-sysmon`, `jarvis-apps`, `jarvis-memory`, `jarvis-scheduler`, web search/fetch — every call gated by `PermissionGate`!)
- Create: `apps/desktop-rust/crates/jarvis-agent/{Cargo.toml,src/lib.rs,src/loop_runner.rs,src/subagents.rs,src/server.rs}`

**Interfaces:**
- Produces:
  - `AgentRuntime::run_turn(thread_id, input, mode: ChatMode, cancel) -> Receiver<AgentEvent>` (Hermes-style iterative tool loop, mid-turn interrupts, `max_iterations` safety cap, memory recall/write, skill matching, parallel subagent delegation via `tokio::task`)
  - `AgentRuntime::delegate_subagent(spec) -> SubagentHandle` (surfaced live in Chat → `Agents` sidebar)
  - Optional `start_api_server(addr: SocketAddr, api_key, runtime)` (`GET /health`, `POST /v1/chat/completions` — disabled by default, strictly loopback `127.0.0.1:8642`)

- [ ] **Step 1: Write failing tests** covering multi-step tool loop, `max_iterations` halt, mid-turn cancel, prompt-injection attempting `ShellExec` under `Ask` mode (must pause for approval, never execute), `SKILL.md` load/save/round-trip, MCP mock stdio tool invocation + deny-list blocking, cron schedule next-fire + persistence across restart, subagent parallel completion, and loopback `/health` + auth-gated `/v1/chat/completions`.
- [ ] **Step 2: Run tests — expect FAIL.**
- [ ] **Step 3: Implement all 5 crates cleanly in pure Rust (zero external Hermes Python repo cloned/linked) and wire `AgentRuntime` into `views/chat.rs` (`Chats`, `Work`, `Scheduled Tasks`, `Agents`) and `views/settings.rs` (`Agent & Tools`).**
- [ ] **Step 4: Run full workspace tests + end-to-end synthetic workflow (create scheduled task → fires → runs read-only tool → persists result in SQLite FTS5 → visible in `Scheduled Tasks` & `Chats`).**

---

## Phase 4 — Duplex Voice & Open-Source Skydive Integration

### Task 12: `jarvis-voice` (Duplex Voice Pipeline Wired to Hermes `AgentRuntime`)

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-voice/{Cargo.toml,src/lib.rs,src/audio.rs,src/vad.rs,src/stt.rs,src/tts.rs,src/session.rs}`

**Interfaces:**
- Consumes: `AgentRuntime` (Task 11), `EventBus` (drives Dashboard orb `LISTENING` / `THINKING` / `SPEAKING` / `EXECUTING_TOOL` states in real time!)
- Produces:
  - `SttEngine` trait: Windows `System.Speech` default + pluggable local Whisper (`whisper-rs`/ONNX) or BYO API STT
  - `TtsEngine` trait: Windows `System.Speech` default + pluggable local Piper/Kokoro ONNX or BYO API TTS
  - `VoiceSession`: push-to-talk + optional wake-word, energy/Silero VAD, **automatic barge-in** (speaking cancels current TTS playback + notifies `AgentRuntime`), sentence-chunked streaming TTS so replies start speaking immediately, shared active thread with Chat!

- [ ] **Step 1: Write failing tests** using synthetic in-memory PCM streams verifying VAD speech/silence transitions, barge-in cancelling mock TTS within `< 100 ms`, sentence chunking, missing device/voice clear errors, and shared thread persistence with Chat.
- [ ] **Step 2: Run `cargo test -p jarvis-voice` — expect FAIL.**
- [ ] **Step 3: Implement `jarvis-voice` and connect Dashboard bottom Mic + call controls to live `VoiceSession` driving both the HUD orb and Hermes `AgentRuntime`.**
- [ ] **Step 4: Run synthetic audio tests + opt-in local speech check (`JARVIS_TEST_SPEECH=1`). Note physical mic/speaker check stays manual.**

### Task 13: `jarvis-skydive` (MIT `opensky` / Apache-2.0 `open-skydive` Voice + Screen-Action Loop)

**Files:**
- Create: `apps/desktop-rust/crates/jarvis-skydive/{Cargo.toml,src/lib.rs,src/capture.rs,src/grounding.rs,src/actions.rs,src/overlay.rs,src/controller.rs}`

**Safety & Design Note:** Inspired by MIT `saadkamal/opensky` and Apache-2.0 `Valen-Team/open-skydive` (strictly **no** `chatgpt-web-voice` token interception!). Works with local vision/Ollama models or user-provided API keys (OpenAI/Gemini/Anthropic/custom gateway). **Off by default** until toggled on in `SETTINGS → Voice & Skydive`.

**Interfaces:**
- Produces:
  - `ScreenCapturer::capture_active_or_primary() -> Result<Frame>` (Windows Graphics Capture / GDI fallback, privacy mask for password/excluded windows)
  - `Grounder::locate(frame, uia_tree, instruction) -> Result<Vec<GroundedTarget>>` (Windows UIA tree first for speed/accuracy, vision LLM fallback for canvas/custom UI)
  - `ActionExecutor::execute(action: DesktopAction, gate: &PermissionGate) -> Result<()>` (Click, DoubleClick, Type, Key, Scroll, Annotate) — shows preview highlight in the transparent overlay (`--overlay`), requires confirmation in `Ask` mode, logs every step to `audit_log`, aborts instantly on global kill-switch hotkey (`Ctrl+Alt+Escape` or configurable)!

- [ ] **Step 1: Write failing tests** using synthetic bitmap frames and mock UIA trees verifying action schema validation, coordinate clamping to virtual screen bounds, excluded-window redaction, `ReadOnly`/`Ask` permission blocking, and immediate kill-switch cancellation.
- [ ] **Step 2: Run `cargo test -p jarvis-skydive` — expect FAIL.**
- [ ] **Step 3: Implement `jarvis-skydive` (dry-run annotation mode verified automatically; real OS input dispatch disabled in automated tests!) and wire into `jarvis-agent` tools + `VoiceSession`.**
- [ ] **Step 4: Run unit tests + synthetic dry-run overlay annotation check; document manual opt-in real-desktop smoke checklist.**

---

## Phase 5 — Final Rust Performance Audit, Packaging & Release Gate

### Task 14: Performance, Stability, Security & Packaging Verification

**Files:**
- Modify: `apps/desktop-rust/release/package.ps1` (single `Jarvis.exe` + licenses bundle + SHA-256)
- Update: `docs/native-parity/README.md` (or new `docs/v2-verification/README.md` preserving all prior parity logs untouched!)

- [ ] **Step 1: Static & security audit** — `cargo fmt --check`, `cargo clippy --release --locked --all-targets -- -D warnings`, `cargo deny` / license check confirming **zero GPL/AGPL** crates, secret-leak grep across repo/logs, and full `cargo test --workspace --locked --release -- --include-ignored` (with `JARVIS_TEST_MODEL=1`, `JARVIS_TEST_SPEECH=1`).
- [ ] **Step 2: Startup, memory & idle audit** — verify cold launch `< 500 ms` to interactive shell, warm Apps index `< 50 ms`, idle RAM/CPU footprint, and zero blocking I/O on Iced UI thread.
- [ ] **Step 3: Visual theme matrix (all 3 themes: Emerald, MCU Orange, Arc Blue)** across all tabs (`FILES`, `CHAT` Chats/Work/Scheduled Tasks/Agents, `TERMINAL`, `TASK MANAGER`, `Apps`, `DASHBOARD` + Model popover, `SETTINGS` all 8 sections, `MODULES`, `NOTES`, `GALLERY`, `PHONE`, overlay) — separate from GPU perf checks.
- [ ] **Step 4: GPU cadence & 30-min endurance (unmodified thresholds)** — `1920×1032` & `1280×800` Vulkan `vsync` (`>= 99%` `<= 14.67 ms`, max gap `<= 50 ms`), mixed-route transitions, and `>= 1,800 s` endurance covering tab switching across `FILES`/`TERMINAL`/`TASK MANAGER`/`CHAT`/`DASHBOARD` (flat `gpu_committed`, flat `handles`, `0 B` stderr).
- [ ] **Step 5: Package single `Jarvis-Windows.zip`, verify clean install/upgrade/uninstall/profile retention, confirm `electron.zip` & `source.zip` checksums unchanged, and produce honest final report listing any hardware/external/manual boundaries.**

---

## Execution Order Summary

1. **Phase 1 (Foundation & Theme):** Tasks 1–2 (`jarvis-core`, full-scene Emerald / MCU Orange / Arc Blue + fonts + blur)
2. **Phase 2 (Native Tabs & UI):** Tasks 3–9 (`FILES`, `TERMINAL`, `TASK MANAGER`, `Apps`, ChatGPT-style `CHAT`, `SETTINGS`, Dashboard Model/Thinking popover)
3. **Phase 3 (Hermes Agent):** Tasks 10–11 (`providers`, `memory`, `skills`, `mcp`, `scheduler`, `tools`, `agent`)
4. **Phase 4 (Voice & Skydive):** Tasks 12–13 (`voice`, `skydive`)
5. **Phase 5 (Verification & Ship):** Task 14 (audit, cadence, endurance, package, docs)
