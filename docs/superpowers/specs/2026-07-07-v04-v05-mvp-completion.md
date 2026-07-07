# v0.4-v0.5 MVP Completion Spec

## Goal

Complete Nestling through v0.5 as a Windows-installable local-first MVP while honoring the project boundaries in `AGENTS.md`.

## Scope

- v0.4 reminders, notes, privacy, data review, and data deletion must be reliable and testable.
- v0.5 release polish must make the project understandable, buildable, and releasable through GitHub Releases.
- Frontend and backend code must be split into focused layers before adding more behavior.
- Every feature touched by this completion pass must have automated test coverage that CI can run.

## Acceptance Criteria

- A user can create one-time reminders from natural language such as `提醒我 3 点发消息给 Jack`.
- A user can create daily reminders from natural language such as `每天 9 点站会`.
- Due reminders appear in the app and support complete, snooze, and ignore.
- Notes can be created and listed locally.
- Privacy mode prevents new window-title writes while preserving app/process context.
- Users can pause tracking, inspect local records, see the database path, and delete local history.
- README documents privacy, development, data paths, Windows antivirus notes, release flow, and v0.4/v0.5 verification.
- GitHub Actions has a CI workflow that runs frontend build/tests and Rust tests before release packaging.
- Release workflow still builds Windows installer artifacts for GitHub Releases.
- `npm.cmd run build`, frontend tests, and `cargo test` pass locally.

## Out of Scope

- LLM-dependent reminders or summaries.
- Cloud sync, team monitoring, browser URL plugins, embedding memory, Live2D/VRM, voice, or automatic computer control.
- Code signing. Early builds may remain unsigned, but the warning must be documented.

## Architecture Requirements

- Frontend business helpers move out of `src/main.tsx`.
- Frontend Tauri API calls are centralized behind a small client module.
- Rust reminder and summary business logic move out of the Tauri command file.
- Rust tests cover reminder parsing, summary wording, and privacy-sensitive helper behavior where feasible.
- SQL access may remain SQLite/rusqlite for MVP, but core pure functions must be testable without Tauri runtime.
