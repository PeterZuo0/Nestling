# Nestling

Nestling is a local-first AI desktop companion pet. It remembers your workday context, reminds you gently, and helps you pick up where you left off without scoring, judging, or supervising your productivity.

## MVP Roadmap Implemented

This repository implements the five-step MVP route:

- `v0.1` desktop pet shell: Tauri, React, Tailwind, visible desktop window, tray, draggable UI, basic pet states, persisted settings.
- `v0.2` local activity logging: Windows foreground window/process/title collection, active/idle state, SQLite activity segments, live collection status, pause tracking, ignored apps, first-run collection notice.
- `v0.3` morning recap and wind-down: local template summaries for yesterday/today, last context detection, common app/title keyword extraction, manual wind-down.
- `v0.4` reminders and privacy: rule-based reminder parsing, one-time and daily reminders, due reminders, memo notes, privacy mode, local record viewer, clear history.
- `v0.5` release guardrails: anti-surveillance README, visible tray requirement, no silent mode, clear data paths, onboarding, error handling, package scripts.

Post-MVP items intentionally excluded: sqlite-vec, long-term memory embeddings, Ollama, browser URL extensions, music preferences, Live2D/VRM, voice, cloud sync, and automatic computer control.

## Privacy Position

Nestling is designed for personal, voluntary self-use. It is not suitable for, and should not be used for, deployment on someone else's computer without their informed consent.

Nestling records only local activity metadata needed for context recall:

- foreground app/process name
- foreground window title, unless privacy mode is enabled
- active/idle state
- start/end timestamps for activity segments
- reminders, notes, and generated local summaries

Nestling does not record keystrokes, screenshots, chat message bodies, browser URLs, or screen contents. The tray icon is intentionally always visible and there is no hidden or silent running mode.

You can pause tracking, enable privacy mode, ignore apps, inspect local records, and delete local history from the app.

## Windows Defender / Antivirus Notes

Foreground-window collection can look suspicious to heuristic antivirus systems because it reads active window titles and process names. That behavior is used only for local personal context recall. If Windows Defender or another antivirus flags a development build, review the source code, build it yourself, and add the app to your local trust list only if you are comfortable with the behavior described above.

## Development

Prerequisites:

- Node.js 20+
- Rust stable
- Tauri prerequisites for Windows

Install and run:

```powershell
npm install
npm run tauri:dev
```

Useful checks:

```powershell
npm run test
npm run build
cd src-tauri
cargo test
cd ..
npm run tauri:build
```

During development, launch the real desktop app rather than only the Vite page:

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
npm.cmd run tauri:dev
```

To verify `v0.2`, keep Nestling open, switch between a few desktop windows, then check the home screen's local collection status and the records panel. The status should show the latest app/title, today's segment count, and the last local collection time. Pause tracking should stop new activity writes, and privacy mode should keep window titles hidden.

To verify `v0.3`, collect activity for a while, then click `收尾` on the home screen. The today summary should mention the main apps, window-title keywords, and the last context without judging productivity. On the next morning's first launch, Nestling shows a one-time greeting based on yesterday's local summary. This works without any API key or LLM connection.

To verify `v0.4`, create reminders such as `提醒我 3 点发消息给 Jack` and `每天 9 点站会`. Due reminders appear in a highlighted in-app reminder panel with `稍后`, `完成`, and `忽略`. Notes, ignored apps, privacy mode, pause tracking, local records, and clear-history controls are available in the app. Privacy mode keeps new window titles out of activity records.

To verify `v0.5`, run the CI-equivalent local checks:

```powershell
npm.cmd run test
npm.cmd run build
cd src-tauri
cargo test
cd ..
npm.cmd run tauri:build
```

The `CI` workflow runs frontend tests, frontend build, and Rust tests on pushes and pull requests. The `Release` workflow repeats those checks before producing draft Windows release assets.

## GitHub Release

Windows downloads are published through GitHub Releases. A release is created by pushing a version tag:

```powershell
git tag v0.5.0
git push origin v0.5.0
```

The `Release` workflow builds the Windows Tauri installer on `windows-latest` and uploads the generated installer assets to a draft prerelease. Review the draft release notes, confirm the privacy language, then publish the release manually from GitHub.

Early builds are unsigned. That means Windows SmartScreen or antivirus tools may warn before installation. This is expected until code signing is added.

Demo release materials live in `docs/demo`:

- `demo-data.sql` for a disposable demo database
- `demo-copy.md` for walkthrough narration and flow
- `screenshots/*.svg` for lightweight demo screenshot assets
- `screenshots/README.md` for the replacement shot list before a public release

## Local Data

Nestling stores its SQLite database and log file under the platform app-data directory as `nestling.db` and `nestling.log`. On Windows development builds this is typically under:

```text
%APPDATA%\com.peterz.nestling\nestling.db
%APPDATA%\com.peterz.nestling\nestling.log
```

The app exposes the effective database and log paths in the local records panel.
