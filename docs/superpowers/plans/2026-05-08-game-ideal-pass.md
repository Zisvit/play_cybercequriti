# Game Ideal Pass Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the TUI game feel polished and replayable: richer gameplay loop, reactive story/evidence, better endings, custom story mode that works end-to-end, and stronger UI.

**Architecture:** Keep the existing Rust workspace (`game-core` logic, `game` ratatui UI). Add small explicit state (`Evidence/Journal`, story metadata, saveable settings) in core/app, render it in the terminal side panel and status bar, and extend shell/canned responses to react to evidence. Avoid new dependencies.

**Tech Stack:** Rust, ratatui, crossterm, serde/serde_json, existing custom shell/VFS.

---

### Task 1: Story metadata + robust custom story loading

**Files:**
- Modify: `crates/core/src/story.rs`
- Modify: `crates/game/src/app.rs`
- Test: `crates/core/src/story.rs`

- [ ] Add `name` and `tagline` optional fields to `StoryData/Story` with defaults.
- [ ] Validate custom story: 5 acts, ids 1-5, non-empty titles/objectives.
- [ ] Add tests for valid load, invalid act count, invalid id.
- [ ] Show story name in setup/status.

### Task 2: Evidence / journal gameplay state

**Files:**
- Modify: `crates/core/src/progression.rs`
- Modify: `crates/game/src/app.rs`
- Modify: `crates/core/src/shell.rs`
- Test: `crates/core/src/progression.rs`

- [ ] Add `evidence: Vec<String>`/flags (logs_seen, config_seen, prompt_seen, mirror_seen, patch_seen) to progression or app state; serialize-safe minimal.
- [ ] Add shell commands: `journal`, `evidence`, `status`, `scan`.
- [ ] `scan` prints a short atmospheric system scan and unlocks hint; `status` shows act/trust/evidence.
- [ ] Record evidence on key actions (cat config/log/prompt, open web pages).
- [ ] Tests for evidence registration.

### Task 3: Better endings and choice flow

**Files:**
- Modify: `crates/game/src/app.rs`
- Modify: `crates/game/src/render.rs`
- Modify: `crates/core/src/shell.rs`

- [ ] Track `game_over: Option<String>` and show ending screen overlay/panel.
- [ ] `choose 1|2|3` only in act 5; sets ending text, locks dangerous actions, allows restart with `restart`.
- [ ] Add `restart` command to reset state.
- [ ] Ending screen shows summary (act reached, evidence, trust/autonomy).

### Task 4: Reactive AI/friend/canned responses

**Files:**
- Modify: `crates/core/src/canned.rs`
- Modify: `crates/core/data/canned/replies.json`
- Modify: `crates/game/src/app.rs`

- [ ] Canned replies consider keywords/evidence (token/config/mirror/logs/patch).
- [ ] Friend gives contextual hints based on missing evidence.
- [ ] AI gets more tense/glitchy lines at high trust/autonomy.

### Task 5: UI polish

**Files:**
- Modify: `crates/game/src/render.rs`
- Modify: `crates/game/src/main.rs`

- [ ] Terminal side panel shows evidence checklist + objective + controls.
- [ ] Add ending overlay.
- [ ] Setup screen shows story name/tagline when custom loaded/previewed.
- [ ] Status bar shows evidence count and ending state.
- [ ] Add `?` help overlay toggle.

### Task 6: Persist settings/story choice

**Files:**
- Modify: `crates/core/src/save.rs`
- Modify: `crates/game/src/app.rs`
- Modify: `crates/game/src/settings.rs`

- [ ] Save/load backend, difficulty, metrics, story mode/path.
- [ ] Auto-load save on startup (but still show setup screen; prefill values).

### Task 7: Verification

**Files:**
- No code changes required

- [ ] Run `cargo test -q`
- [ ] Run `cargo clippy -q`
- [ ] Run `timeout 20 cargo run -q -p play-cybercequriti -- --selftest`
- [ ] Manual smoke notes in final response.
