-- Demo data for recording a Nestling MVP walkthrough.
-- Import into a disposable development database only.

INSERT INTO activity_segments
  (app_name, process_name, window_title, started_at, ended_at, duration_seconds, is_idle, privacy_mode)
VALUES
  ('Code', 'Code.exe', 'Nestling - src/main.tsx', '2026-07-06T23:20:00Z', '2026-07-06T23:52:00Z', 1920, 0, 0),
  ('Chrome', 'chrome.exe', 'Tauri tray icon docs', '2026-07-06T23:52:00Z', '2026-07-07T00:08:00Z', 960, 0, 0),
  ('Code', 'Code.exe', 'Nestling - reminders.rs', '2026-07-07T00:08:00Z', '2026-07-07T00:42:00Z', 2040, 0, 0),
  ('Idle', 'idle', '', '2026-07-07T00:42:00Z', '2026-07-07T00:52:00Z', 600, 1, 0);

INSERT INTO reminders (task, due_at, recurrence, status, created_at)
VALUES
  ('发消息给 Jack', '2026-07-07T05:00:00Z', 'once', 'pending', '2026-07-07T00:30:00Z'),
  ('站会', '2026-07-07T23:00:00Z', 'daily', 'pending', '2026-07-07T00:31:00Z');

INSERT INTO notes (body, created_at)
VALUES
  ('明天继续检查 v0.5 release workflow', '2026-07-07T00:35:00Z');
