# v0.4-v0.5 MVP Completion Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Complete Nestling through v0.5 with tested v0.4 reminders/privacy behavior, release polish, and maintainable frontend/backend layering.

**Architecture:** Keep the existing Tauri + React app, but extract pure business logic into focused modules before adding tests. Backend commands remain in `src-tauri/src/lib.rs` for now, while reminder and summary logic move into testable Rust modules; frontend formatting/API helpers move out of `src/main.tsx`.

**Tech Stack:** Tauri 2, React 18, TypeScript, Tailwind CSS, Rust, rusqlite, Node's built-in test runner, Cargo tests, GitHub Actions.

---

### Task 1: Frontend Test Harness and Helper Extraction

**Files:**
- Create: `src/lib/formatters.ts`
- Create: `src/lib/status.ts`
- Create: `tests/frontend/formatters.test.mjs`
- Create: `scripts/run-frontend-tests.mjs`
- Modify: `src/main.tsx`
- Modify: `package.json`

- [ ] Extract time, duration, and collection-state formatting helpers from `src/main.tsx`.
- [ ] Add Node-based frontend tests without new dependencies.
- [ ] Add `test:frontend` and `test` scripts.
- [ ] Run `npm.cmd run test:frontend`.

### Task 2: Backend Reminder and Summary Modules

**Files:**
- Create: `src-tauri/src/reminders.rs`
- Create: `src-tauri/src/summaries.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] Move reminder parsing helpers into `reminders.rs`.
- [ ] Move keyword extraction, day labels, and summary text helpers into `summaries.rs`.
- [ ] Add Rust unit tests for one-time reminders, daily reminders, PM parsing, keyword filtering, and day-label wording.
- [ ] Run `cargo test`.

### Task 3: CI for Tests and Builds

**Files:**
- Create: `.github/workflows/ci.yml`
- Modify: `.github/workflows/release.yml`
- Modify: `README.md`

- [ ] Add CI workflow for Windows that runs `npm ci`, frontend tests, frontend build, and `cargo test`.
- [ ] Add `cargo test` to release workflow before Tauri release packaging.
- [ ] Document local verification commands.
- [ ] Run local test commands.

### Task 4: v0.4 UI and Privacy Completion

**Files:**
- Modify: `src/main.tsx`
- Modify: `src/styles.css`
- Modify: `README.md`

- [ ] Ensure reminder create/complete/snooze/ignore flows are visible and clear.
- [ ] Ensure notes, privacy mode, clear history, ignored apps, database path, and records entry are visible.
- [ ] Ensure privacy-mode copy states window titles are not recorded for new activity.
- [ ] Run frontend build/tests.

### Task 5: v0.5 Release Polish

**Files:**
- Modify: `README.md`
- Modify: `src-tauri/tauri.conf.json`
- Modify: `package.json`

- [ ] Confirm app metadata, version, installer config, tray visibility language, and unsigned-build caveat.
- [ ] Confirm release workflow uploads Windows installer artifacts as draft prerelease.
- [ ] Run `npm.cmd run build`, `npm.cmd run test`, `cargo test`, and Tauri package build if available.
- [ ] Audit v0.1-v0.5 acceptance criteria against current files and command output.
