# Nestling MVP Demo Copy

## One-Minute Narration

Nestling is a local-first desktop companion for personal recall. It keeps a visible tray icon, records only foreground app metadata on this computer, and helps me remember where I left off without scoring productivity.

In this demo, I switch between Code and Chrome. Nestling merges local activity into segments, shows the latest collection state, and lets me pause tracking or hide window titles with privacy mode.

At the end of the day, I click `收尾`. Nestling summarizes the main apps, window-title clues, and the last context. The next morning, it greets me once and tells me where I left off yesterday.

I also create a reminder with natural language. When it is due, Nestling shows a gentle in-app reminder with `稍后`, `完成`, and `忽略`. All data stays local, and I can inspect or delete it at any time.

## Demo Flow

1. Start Nestling with `npm.cmd run tauri:dev`.
2. Accept the first-run privacy notice.
3. Switch between a few apps and show the local collection status.
4. Open Records and show the database/log paths.
5. Create `提醒我 3 点发消息给 Jack`.
6. Show the due reminder panel.
7. Click `收尾` and show the summary.
8. Toggle privacy mode and pause tracking.
9. Show clear-history control.
10. Show the generated Windows installer from `src-tauri/target/release/bundle`.
