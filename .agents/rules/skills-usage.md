# Skills Usage Rules (When & How to Use Skills)

These rules govern how AI agents discover, select, and apply skills in this workspace. The user does **not** need to name skills per prompt.

## General Rules

1. **Progressive disclosure:** Read a skill's `SKILL.md` only when it matches the current task — never preload all skills into context.
2. **Smallest sufficient set:** Pick the smallest skill (or pair) that solves the task. Avoid stacking overlapping workflows.
3. **Project rules win:** Root `AGENTS.md`, `.agents/rules/jarvis-project.md`, and authoritative visual references always override generic skill defaults (especially UI/design skills).
4. **Umbrella routers:** For bundled packs (`ecc`, `understand-anything`, `anthropic-skills`, `openmontage`, `hyperframes`, `marketing-skills`), open the router's `SKILL.md` first, then read **only** the specific `references/skills/<name>/SKILL.md` needed.
5. **Global storage only:** Reusable skills live in `~/.gemini/config/plugins/` (wired through `.agents/skills.json` and `.agents/plugins.json`). Project-specific skills live in `.agents/skills/`.

## Project Skill (`.agents/skills/`)

| Skill | When to Use | How to Use |
|---|---|---|
| `jarvis-native-workflow` | Any J.A.R.V.I.S. build, test, visual capture, GPU cadence run, latency test, packaging, checksum update, or recovery check. | Read `.agents/skills/jarvis-native-workflow/SKILL.md` first; follow its exact commands, fresh `-Trial` naming, and `pwsh` requirements. |

## Category 1 — Writing Code

| Toolkit / Skill | When to Use | How to Use |
|---|---|---|
| `superpowers` (`brainstorming`, `writing-plans`, `test-driven-development`, `systematic-debugging`, `verification-before-completion`, `requesting-code-review`, etc.) | Non-trivial features, multi-step planning, bug root-cause debugging, test-first edits, and pre-claim verification. | Read the matching skill inside the `superpowers` plugin before designing, debugging, or claiming completion. |
| `karpathy-guidelines` | Every code edit or refactor. | Surface assumptions, keep edits minimal/surgical, define concrete verification criteria, and touch no unrelated code. |
| `ponytail` (`ponytail`, `ponytail-review`, `ponytail-audit`, `ponytail-debt`, `ponytail-gain`, `ponytail-help`) | Choosing simple implementations, reviewing diffs for bloat/risk, auditing a repo, or tracking `shortcut:` comments. | Prefer the smallest change that fully solves the task; use `ponytail-review` on diffs and `ponytail-audit` for whole-repo reviews. |
| `agent-skills` (`spec-driven-development`, `planning-and-task-breakdown`, `incremental-implementation`, `debugging-and-error-recovery`, `performance-optimization`, `security-and-hardening`, `context-engineering`, etc.) | Structured SDLC slices, profiling bottlenecks, hardening code, or managing drifting context. | Activate only the single matching SDLC skill (note: `test-driven-development` also exists in `superpowers` — pick one, don't run both). |
| `writing-code-toolkit`: `codebase-design`, `tdd`, `pocock-code-review` | Designing deep module boundaries/seams, test-first vertical slices, or two-axis (standards vs spec) diff review. | Read the specific skill; use `pocock-code-review` for standards-vs-spec reviews and `coderabbit`'s `code-review` for PR/CLI reviews. |
| `writing-code-toolkit`: `ecc` (router) | Rust/TypeScript/Python/React patterns, Windows desktop E2E, verification loops, security reviews, or search-first coding. | Read `ecc/SKILL.md`, then read only the needed reference (e.g., `rust-patterns`, `rust-testing`, `windows-desktop-e2e`, `verification-loop`, `security-review`). |

## Category 2 — Research

| Toolkit / Skill | When to Use | How to Use |
|---|---|---|
| `graphify` | Tracing callers, symbol dependencies, architecture relationships, or change impact on indexed code. | Follow the `graphify` plugin rule before editing unfamiliar or connected modules. |
| `research-toolkit`: `understand-anything` (router) | Onboarding onto a codebase, mapping business domains, explaining diffs structurally, or creating guided tours. | Open `understand-anything/SKILL.md`, then load only the needed `references/skills/<name>/SKILL.md`. |
| `research-toolkit`: `agent-reach` | Read-only fetching/searching across external platforms (Reddit, X, YouTube transcripts, GitHub, stocks, jobs). | Follow `agent-reach/SKILL.md` (English version) for read-only lookups; do not mutate remote accounts. |
| `research-toolkit`: `last30days` | Researching recent discussions, releases, or trends from roughly the last 30 days. | Read `last30days/SKILL.md` when recency matters. |
| `research-toolkit`: `career-ops` | Job descriptions, resume/CV tailoring, ATS scoring, outreach drafts, or application tracking. | Read `career-ops/SKILL.md` and only the matching `references/modes/` or `references/templates/` file. |
| `research-toolkit`: `reverse-engineer-anything` | Structured reverse engineering of artifacts, binaries, formats, or protocols (`morluto/rea`). | Read `reverse-engineer-anything/SKILL.md` and only needed helper refs. |

## Category 3 — Token & Context Management

| Toolkit / Skill | When to Use | How to Use |
|---|---|---|
| `context-workflow-toolkit`: `gsd-plan-phase`, `plan-eng-review` | Explicitly planning one scoped phase or reviewing architecture, data flow, edge cases, and tests before coding. | Use `gsd-plan-phase` for phase breakdown and `plan-eng-review` for pre-implementation engineering critique. |
| `context-workflow-toolkit`: `bmad-project-context`, `bmad-code-review` | Auditing/updating agent instructions or running parallel multi-perspective code reviews. | Use `bmad-project-context` to keep `AGENTS.md`/`.agents/` accurate; `bmad-code-review` when multiple review angles help. |
| `context-workflow-toolkit`: `handoff`, `mem-search` | Long sessions nearing compaction/switching (`handoff`) or recalling prior session observations (`mem-search`). | Generate `HANDOFF.md` cleanly before pausing; search memory in targeted steps before re-investigating. |
| `context-workflow-toolkit`: `headroom` | When Python/TypeScript code sends large tool outputs, logs, or JSON to an LLM and needs token trimming. | Read `headroom/SKILL.md` before adding in-process compression. |
| `context-workflow-toolkit`: `caveman`, `caveman-compress` | **Only** when the user explicitly requests terse caveman replies or memory-file compression. | Do not enable unprompted. |

## Category 4 — Design & Visuals

| Toolkit / Skill | When to Use | How to Use |
|---|---|---|
| `design-visual-toolkit`: `ui-ux-pro-max`, `design-taste-frontend`, `impeccable` | New standalone web UIs/landing pages or explicitly requested UI redesign/polish audits. | **Do not use** to redesign J.A.R.V.I.S. screens governed by visual parity references. |
| `design-visual-toolkit`: `accessibility-engineering` | Auditing interfaces for WCAG 2.2 AA contrast, focus, keyboard navigation, and screen-reader behavior. | Read `accessibility-engineering/SKILL.md` when auditing UI accessibility. |
| `design-visual-toolkit`: `archify`, `diagram-design` | Creating architecture/sequence/flow diagrams (`archify` HTML or `diagram-design` SVG/PNG/HTML). | Pick one based on target format. |
| `design-visual-toolkit`: `ppt-master` | Creating editable PowerPoint decks. | Read `ppt-master/SKILL.md` and only the needed template/script. |

## Category 5 — Writing, Documents & Video

| Toolkit / Skill | When to Use | How to Use |
|---|---|---|
| `writing-video-toolkit`: `anthropic-skills` (router) | Working with PDF, DOCX, PPTX, XLSX, brand guidelines, canvas/algorithmic art, or doc co-authoring. | Open `anthropic-skills/SKILL.md`, then read only the matching `references/skills/<name>/SKILL.md`. |
| `writing-video-toolkit`: `humanizer` | Polishing documentation, reports, or prose to remove AI-sounding phrasing without changing facts. | Apply to final user-facing prose when clarity and natural tone matter. |
| `writing-video-toolkit`: `i-have-adhd` | **Only** when the user asks for ADHD-friendly / action-first output (`disable-model-invocation: true`). | Wait for explicit invocation. |
| `writing-video-toolkit`: `marketing-skills` (router) | Copywriting, SEO, CRO, pricing, ads, analytics, cold email, or launch planning. | Open `marketing-skills/SKILL.md`, then read only the matching sub-skill(s). |
| `writing-video-toolkit`: `openmontage`, `hyperframes` (routers) | Programmatic video production (`openmontage`) or HTML/CSS/JS-to-video motion graphics (`hyperframes`). | Open the router `SKILL.md` and read only the needed workflow reference. External Chrome/FFmpeg/APIs are only required for actual rendering. |
