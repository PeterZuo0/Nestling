use chrono::{Datelike, Duration, Local, TimeZone, Timelike, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State, WindowEvent};
use thiserror::Error;

mod platform;
mod reminders;
mod summaries;

#[derive(Debug, Error)]
enum NestlingError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("app data directory is unavailable")]
    MissingAppDataDir,
    #[error("could not understand the reminder time")]
    ReminderTime,
}

impl Serialize for NestlingError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

type Result<T> = std::result::Result<T, NestlingError>;

#[derive(Clone)]
struct AppState {
    db: Arc<Mutex<Connection>>,
    database_path: PathBuf,
    log_path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Settings {
    onboarding_completed: bool,
    tracking_paused: bool,
    privacy_mode: bool,
    ignored_apps: Vec<String>,
    window_x: i32,
    window_y: i32,
    last_morning_greeting_date: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            onboarding_completed: false,
            tracking_paused: false,
            privacy_mode: false,
            ignored_apps: Vec::new(),
            window_x: 80,
            window_y: 80,
            last_morning_greeting_date: String::new(),
        }
    }
}

#[derive(Debug, Serialize)]
struct ActivitySegment {
    id: i64,
    app_name: String,
    process_name: String,
    window_title: String,
    started_at: String,
    ended_at: Option<String>,
    duration_seconds: i64,
    is_idle: bool,
}

#[derive(Debug, Serialize)]
struct Reminder {
    id: i64,
    task: String,
    due_at: String,
    recurrence: String,
    status: String,
}

#[derive(Debug, Serialize)]
struct Note {
    id: i64,
    body: String,
    created_at: String,
}

#[derive(Debug, Serialize, Clone)]
struct DailySummary {
    date: String,
    message: String,
    top_apps: Vec<String>,
    keywords: Vec<String>,
    last_context: Option<String>,
}

#[derive(Debug, Serialize)]
struct CollectionStatus {
    state: String,
    last_collected_at: Option<String>,
    current_app: Option<String>,
    current_process: Option<String>,
    current_title: Option<String>,
    current_segment_seconds: Option<i64>,
    segment_count_today: i64,
    is_idle: bool,
}

#[derive(Debug, Serialize)]
struct AppSnapshot {
    settings: Settings,
    database_path: String,
    log_path: String,
    pet_mood: String,
    collection_status: CollectionStatus,
    morning_greeting: Option<String>,
    morning_summary: Option<DailySummary>,
    today_summary: Option<DailySummary>,
    recent_activity: Vec<ActivitySegment>,
    reminders: Vec<Reminder>,
    due_reminders: Vec<Reminder>,
    notes: Vec<Note>,
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path = app
                .path()
                .app_data_dir()
                .map_err(|_| NestlingError::MissingAppDataDir)?;
            std::fs::create_dir_all(&db_path)?;
            let database_path = db_path.join("nestling.db");
            let log_path = db_path.join("nestling.log");
            let _ = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path);
            let connection = Connection::open(&database_path)?;
            initialize_database(&connection)?;

            let state = AppState {
                db: Arc::new(Mutex::new(connection)),
                database_path,
                log_path,
            };
            if let Some(window) = app.get_webview_window("main") {
                let settings = load_settings(&state.db.lock().expect("db lock"))?;
                let _ = window.set_position(PhysicalPosition::new(settings.window_x, settings.window_y));
            }
            app.manage(state.clone());
            setup_tray(app.handle())?;
            start_activity_collector(app.handle().clone(), state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_snapshot,
            complete_onboarding,
            set_tracking_paused,
            set_privacy_mode,
            save_window_position,
            add_ignored_app,
            create_reminder_from_text,
            update_reminder_status,
            create_note,
            generate_wind_down_summary,
            clear_history
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run Nestling");
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show Nestling", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "toggle_pause", "Pause / Resume Tracking", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &pause, &quit])?;

    TrayIconBuilder::new()
        .tooltip("Nestling is running")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "toggle_pause" => {
                if let Some(state) = app.try_state::<AppState>() {
                    if let Ok(settings) = load_settings(&state.db.lock().expect("db lock")) {
                        let _ = save_setting_bool(
                            &state.db.lock().expect("db lock"),
                            "tracking_paused",
                            !settings.tracking_paused,
                        );
                    }
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn start_activity_collector(app: AppHandle, state: AppState) {
    std::thread::spawn(move || loop {
        if let Err(error) = collect_activity_tick(&state) {
            eprintln!("activity collection failed: {error}");
            append_log(&state, &format!("activity collection failed: {error}"));
        }
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.emit("nestling://activity-tick", ());
        }
        std::thread::sleep(std::time::Duration::from_secs(30));
    });
}

fn append_log(state: &AppState, message: &str) {
    let line = format!("{} {message}\n", Utc::now().to_rfc3339());
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&state.log_path)
        .and_then(|mut file| {
            use std::io::Write;
            file.write_all(line.as_bytes())
        });
}

fn collect_activity_tick(state: &AppState) -> Result<()> {
    let conn = state.db.lock().expect("db lock");
    let settings = load_settings(&conn)?;
    if settings.tracking_paused {
        return Ok(());
    }

    let mut activity = platform::current_activity();
    let app_key = activity.process_name.to_lowercase();
    if settings
        .ignored_apps
        .iter()
        .any(|ignored| ignored.to_lowercase() == app_key)
    {
        return Ok(());
    }

    if settings.privacy_mode {
        activity.window_title.clear();
    }

    upsert_activity_segment(&conn, &activity, settings.privacy_mode)
}

fn initialize_database(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        CREATE TABLE IF NOT EXISTS settings (
          key TEXT PRIMARY KEY,
          value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS activity_segments (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          app_name TEXT NOT NULL,
          process_name TEXT NOT NULL,
          window_title TEXT NOT NULL,
          started_at TEXT NOT NULL,
          ended_at TEXT,
          duration_seconds INTEGER NOT NULL DEFAULT 0,
          is_idle INTEGER NOT NULL DEFAULT 0,
          privacy_mode INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS reminders (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          task TEXT NOT NULL,
          due_at TEXT NOT NULL,
          recurrence TEXT NOT NULL DEFAULT 'once',
          status TEXT NOT NULL DEFAULT 'pending',
          created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS notes (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          body TEXT NOT NULL,
          created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS daily_summaries (
          date TEXT PRIMARY KEY,
          message TEXT NOT NULL,
          top_apps_json TEXT NOT NULL,
          keywords_json TEXT NOT NULL,
          last_context TEXT,
          created_at TEXT NOT NULL
        );
        "#,
    )?;
    ensure_default_settings(conn)
}

fn ensure_default_settings(conn: &Connection) -> Result<()> {
    let defaults = Settings::default();
    save_setting_bool_if_missing(conn, "onboarding_completed", defaults.onboarding_completed)?;
    save_setting_bool_if_missing(conn, "tracking_paused", defaults.tracking_paused)?;
    save_setting_bool_if_missing(conn, "privacy_mode", defaults.privacy_mode)?;
    save_setting_json_if_missing(conn, "ignored_apps", &defaults.ignored_apps)?;
    save_setting_i32_if_missing(conn, "window_x", defaults.window_x)?;
    save_setting_i32_if_missing(conn, "window_y", defaults.window_y)?;
    save_setting_string_if_missing(
        conn,
        "last_morning_greeting_date",
        &defaults.last_morning_greeting_date,
    )?;
    Ok(())
}

fn load_settings(conn: &Connection) -> Result<Settings> {
    let mut settings = Settings::default();
    settings.onboarding_completed = load_setting_bool(conn, "onboarding_completed", false)?;
    settings.tracking_paused = load_setting_bool(conn, "tracking_paused", false)?;
    settings.privacy_mode = load_setting_bool(conn, "privacy_mode", false)?;
    settings.ignored_apps = load_setting_json(conn, "ignored_apps")?.unwrap_or_default();
    settings.window_x = load_setting_i32(conn, "window_x", 80)?;
    settings.window_y = load_setting_i32(conn, "window_y", 80)?;
    settings.last_morning_greeting_date =
        load_setting(conn, "last_morning_greeting_date")?.unwrap_or_default();
    Ok(settings)
}

fn load_setting(conn: &Connection, key: &str) -> Result<Option<String>> {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| row.get(0))
        .optional()
        .map_err(Into::into)
}

fn load_setting_bool(conn: &Connection, key: &str, fallback: bool) -> Result<bool> {
    Ok(load_setting(conn, key)?
        .map(|value| value == "true")
        .unwrap_or(fallback))
}

fn load_setting_i32(conn: &Connection, key: &str, fallback: i32) -> Result<i32> {
    Ok(load_setting(conn, key)?
        .and_then(|value| value.parse().ok())
        .unwrap_or(fallback))
}

fn load_setting_json<T>(conn: &Connection, key: &str) -> Result<Option<T>>
where
    T: for<'de> Deserialize<'de>,
{
    Ok(load_setting(conn, key)?.and_then(|value| serde_json::from_str(&value).ok()))
}

fn save_setting_bool_if_missing(conn: &Connection, key: &str, value: bool) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value.to_string()],
    )?;
    Ok(())
}

fn save_setting_i32_if_missing(conn: &Connection, key: &str, value: i32) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value.to_string()],
    )?;
    Ok(())
}

fn save_setting_string_if_missing(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )?;
    Ok(())
}

fn save_setting_json_if_missing<T: Serialize>(conn: &Connection, key: &str, value: &T) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, serde_json::to_string(value).unwrap_or_else(|_| "[]".to_string())],
    )?;
    Ok(())
}

fn save_setting_bool(conn: &Connection, key: &str, value: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value.to_string()],
    )?;
    Ok(())
}

fn save_setting_string(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

fn save_setting_json<T: Serialize>(conn: &Connection, key: &str, value: &T) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, serde_json::to_string(value).unwrap_or_else(|_| "[]".to_string())],
    )?;
    Ok(())
}

fn upsert_activity_segment(
    conn: &Connection,
    activity: &platform::CollectedActivity,
    privacy_mode: bool,
) -> Result<()> {
    let now = Utc::now();
    let now_text = now.to_rfc3339();
    let last: Option<(i64, String, String, String, bool, String)> = conn
        .query_row(
            "SELECT id, app_name, process_name, window_title, is_idle, started_at
             FROM activity_segments ORDER BY id DESC LIMIT 1",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get::<_, i64>(4)? == 1,
                    row.get(5)?,
                ))
            },
        )
        .optional()?;

    if let Some((id, app_name, process_name, window_title, is_idle, started_at)) = last {
        let same_context = app_name == activity.app_name
            && process_name == activity.process_name
            && window_title == activity.window_title
            && is_idle == activity.is_idle;
        if same_context {
            let started = chrono::DateTime::parse_from_rfc3339(&started_at)
                .map(|value| value.with_timezone(&Utc))
                .unwrap_or(now);
            let duration = now.signed_duration_since(started).num_seconds().max(0);
            conn.execute(
                "UPDATE activity_segments SET ended_at = ?1, duration_seconds = ?2 WHERE id = ?3",
                params![now_text, duration, id],
            )?;
            return Ok(());
        }
    }

    conn.execute(
        "INSERT INTO activity_segments
         (app_name, process_name, window_title, started_at, ended_at, duration_seconds, is_idle, privacy_mode)
         VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7)",
        params![
            activity.app_name,
            activity.process_name,
            activity.window_title,
            now_text,
            now_text,
            if activity.is_idle { 1 } else { 0 },
            if privacy_mode { 1 } else { 0 }
        ],
    )?;
    Ok(())
}

#[tauri::command]
fn get_app_snapshot(state: State<AppState>) -> Result<AppSnapshot> {
    let conn = state.db.lock().expect("db lock");
    let mut settings = load_settings(&conn)?;
    let today = Local::now().date_naive();
    let yesterday = today - Duration::days(1);
    let morning_summary = summary_for_date(&conn, yesterday)?;
    let today_summary = summary_for_date(&conn, today)?;
    let recent_activity = recent_activity(&conn, 14)?;
    let segment_count_today = segment_count_for_date(&conn, today)?;
    let collection_status = build_collection_status(&settings, &recent_activity, segment_count_today);
    let morning_greeting = maybe_mark_morning_greeting(&conn, &mut settings, &morning_summary)?;
    let reminders = load_reminders(&conn, false)?;
    let due_reminders = load_reminders(&conn, true)?;
    let notes = load_notes(&conn)?;
    let pet_mood = if settings.privacy_mode {
        "private"
    } else if settings.tracking_paused {
        "sleeping"
    } else if recent_activity.first().map(|segment| segment.is_idle).unwrap_or(false) {
        "sleeping"
    } else {
        "working"
    };

    Ok(AppSnapshot {
        settings,
        database_path: state.database_path.display().to_string(),
        log_path: state.log_path.display().to_string(),
        pet_mood: pet_mood.to_string(),
        collection_status,
        morning_greeting,
        morning_summary,
        today_summary,
        recent_activity,
        reminders,
        due_reminders,
        notes,
    })
}

#[tauri::command]
fn complete_onboarding(state: State<AppState>) -> Result<()> {
    save_setting_bool(&state.db.lock().expect("db lock"), "onboarding_completed", true)
}

#[tauri::command]
fn set_tracking_paused(state: State<AppState>, paused: bool) -> Result<()> {
    save_setting_bool(&state.db.lock().expect("db lock"), "tracking_paused", paused)
}

#[tauri::command]
fn set_privacy_mode(state: State<AppState>, enabled: bool) -> Result<()> {
    save_setting_bool(&state.db.lock().expect("db lock"), "privacy_mode", enabled)
}

#[tauri::command]
fn save_window_position(state: State<AppState>, x: i32, y: i32) -> Result<()> {
    let conn = state.db.lock().expect("db lock");
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('window_x', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![x.to_string()],
    )?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('window_y', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![y.to_string()],
    )?;
    Ok(())
}

#[tauri::command]
fn add_ignored_app(state: State<AppState>, app: String) -> Result<()> {
    let conn = state.db.lock().expect("db lock");
    let mut settings = load_settings(&conn)?;
    if !settings
        .ignored_apps
        .iter()
        .any(|item| item.eq_ignore_ascii_case(&app))
    {
        settings.ignored_apps.push(app);
        settings.ignored_apps.sort();
        save_setting_json(&conn, "ignored_apps", &settings.ignored_apps)?;
    }
    Ok(())
}

#[tauri::command]
fn create_reminder_from_text(state: State<AppState>, text: String) -> Result<()> {
    let parsed = reminders::parse_reminder(&text).map_err(|_| NestlingError::ReminderTime)?;
    let conn = state.db.lock().expect("db lock");
    conn.execute(
        "INSERT INTO reminders (task, due_at, recurrence, status, created_at)
         VALUES (?1, ?2, ?3, 'pending', ?4)",
        params![
            parsed.task,
            parsed.due_at.to_rfc3339(),
            parsed.recurrence,
            Utc::now().to_rfc3339()
        ],
    )?;
    Ok(())
}

#[tauri::command]
fn update_reminder_status(state: State<AppState>, id: i64, status: String) -> Result<()> {
    let conn = state.db.lock().expect("db lock");
    if status == "snooze" {
        let due_at = (Utc::now() + Duration::minutes(10)).to_rfc3339();
        conn.execute(
            "UPDATE reminders SET due_at = ?1, status = 'pending' WHERE id = ?2",
            params![due_at, id],
        )?;
        return Ok(());
    }

    let recurrence: Option<String> = conn
        .query_row(
            "SELECT recurrence FROM reminders WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .optional()?;
    if status == "done" && recurrence.as_deref() == Some("daily") {
        let due_at = (Utc::now() + Duration::days(1)).to_rfc3339();
        conn.execute(
            "UPDATE reminders SET due_at = ?1, status = 'pending' WHERE id = ?2",
            params![due_at, id],
        )?;
        return Ok(());
    }

    let safe_status = match status.as_str() {
        "done" | "ignored" | "pending" => status,
        _ => "pending".to_string(),
    };
    conn.execute(
        "UPDATE reminders SET status = ?1 WHERE id = ?2",
        params![safe_status, id],
    )?;
    Ok(())
}

#[tauri::command]
fn create_note(state: State<AppState>, body: String) -> Result<()> {
    state.db.lock().expect("db lock").execute(
        "INSERT INTO notes (body, created_at) VALUES (?1, ?2)",
        params![body.trim(), Utc::now().to_rfc3339()],
    )?;
    Ok(())
}

#[tauri::command]
fn generate_wind_down_summary(state: State<AppState>) -> Result<DailySummary> {
    let conn = state.db.lock().expect("db lock");
    let summary = build_summary_for_date(&conn, Local::now().date_naive())?;
    conn.execute(
        "INSERT INTO daily_summaries (date, message, top_apps_json, keywords_json, last_context, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(date) DO UPDATE SET
           message = excluded.message,
           top_apps_json = excluded.top_apps_json,
           keywords_json = excluded.keywords_json,
           last_context = excluded.last_context,
           created_at = excluded.created_at",
        params![
            &summary.date,
            &summary.message,
            serde_json::to_string(&summary.top_apps).unwrap_or_else(|_| "[]".to_string()),
            serde_json::to_string(&summary.keywords).unwrap_or_else(|_| "[]".to_string()),
            summary.last_context.as_deref(),
            Utc::now().to_rfc3339()
        ],
    )?;
    Ok(summary)
}

#[tauri::command]
fn clear_history(state: State<AppState>) -> Result<()> {
    let conn = state.db.lock().expect("db lock");
    conn.execute("DELETE FROM activity_segments", [])?;
    conn.execute("DELETE FROM daily_summaries", [])?;
    conn.execute("DELETE FROM reminders", [])?;
    conn.execute("DELETE FROM notes", [])?;
    Ok(())
}

fn recent_activity(conn: &Connection, limit: i64) -> Result<Vec<ActivitySegment>> {
    let mut stmt = conn.prepare(
        "SELECT id, app_name, process_name, window_title, started_at, ended_at, duration_seconds, is_idle
         FROM activity_segments ORDER BY id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |row| {
        Ok(ActivitySegment {
            id: row.get(0)?,
            app_name: row.get(1)?,
            process_name: row.get(2)?,
            window_title: row.get(3)?,
            started_at: row.get(4)?,
            ended_at: row.get(5)?,
            duration_seconds: row.get(6)?,
            is_idle: row.get::<_, i64>(7)? == 1,
        })
    })?;
    rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
}

fn segment_count_for_date(conn: &Connection, date: chrono::NaiveDate) -> Result<i64> {
    let start = Local
        .with_ymd_and_hms(date.year(), date.month(), date.day(), 0, 0, 0)
        .single()
        .unwrap()
        .with_timezone(&Utc);
    let end = start + Duration::days(1);
    conn.query_row(
        "SELECT COUNT(*) FROM activity_segments WHERE started_at >= ?1 AND started_at < ?2",
        params![start.to_rfc3339(), end.to_rfc3339()],
        |row| row.get(0),
    )
    .map_err(Into::into)
}

fn build_collection_status(
    settings: &Settings,
    recent_activity: &[ActivitySegment],
    segment_count_today: i64,
) -> CollectionStatus {
    let latest = recent_activity.first();
    let is_idle = latest.map(|segment| segment.is_idle).unwrap_or(false);
    let state = if settings.tracking_paused {
        "paused"
    } else if settings.privacy_mode {
        "private"
    } else if is_idle {
        "idle"
    } else if latest.is_some() {
        "recording"
    } else {
        "waiting"
    };

    CollectionStatus {
        state: state.to_string(),
        last_collected_at: latest.and_then(|segment| {
            segment
                .ended_at
                .as_ref()
                .or(Some(&segment.started_at))
                .map(|value| value.to_string())
        }),
        current_app: latest.map(|segment| segment.app_name.clone()),
        current_process: latest.map(|segment| segment.process_name.clone()),
        current_title: latest.map(|segment| segment.window_title.clone()),
        current_segment_seconds: latest.map(|segment| segment.duration_seconds),
        segment_count_today,
        is_idle,
    }
}

fn maybe_mark_morning_greeting(
    conn: &Connection,
    settings: &mut Settings,
    morning_summary: &Option<DailySummary>,
) -> Result<Option<String>> {
    if !settings.onboarding_completed {
        return Ok(None);
    }

    let now = Local::now();
    let hour = now.hour();
    if !(5..12).contains(&hour) {
        return Ok(None);
    }

    let today_key = now.date_naive().to_string();
    if settings.last_morning_greeting_date == today_key {
        return Ok(None);
    }

    save_setting_string(conn, "last_morning_greeting_date", &today_key)?;
    settings.last_morning_greeting_date = today_key;

    Ok(Some(build_morning_greeting(morning_summary)))
}

fn build_morning_greeting(morning_summary: &Option<DailySummary>) -> String {
    if let Some(summary) = morning_summary {
        if !summary.top_apps.is_empty() {
            let apps = summary
                .top_apps
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("、");
            let last = summary
                .last_context
                .as_deref()
                .unwrap_or("最后一个工作上下文");
            return format!("早上好。昨天我记得你主要停在 {apps}，最后停在 {last}。我先帮你把这段放在这里。");
        }
    }

    "早上好。昨天我还没有记到足够的上下文，今天我会继续安静地帮你放好线索。".to_string()
}

fn load_reminders(conn: &Connection, due_only: bool) -> Result<Vec<Reminder>> {
    let sql = if due_only {
        "SELECT id, task, due_at, recurrence, status FROM reminders
         WHERE status = 'pending' AND due_at <= ?1 ORDER BY due_at ASC LIMIT 5"
    } else {
        "SELECT id, task, due_at, recurrence, status FROM reminders
         WHERE status = 'pending' ORDER BY due_at ASC LIMIT 20"
    };
    let now = Utc::now().to_rfc3339();
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([now], |row| {
        Ok(Reminder {
            id: row.get(0)?,
            task: row.get(1)?,
            due_at: row.get(2)?,
            recurrence: row.get(3)?,
            status: row.get(4)?,
        })
    })?;
    rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
}

fn load_notes(conn: &Connection) -> Result<Vec<Note>> {
    let mut stmt =
        conn.prepare("SELECT id, body, created_at FROM notes ORDER BY id DESC LIMIT 10")?;
    let rows = stmt.query_map([], |row| {
        Ok(Note {
            id: row.get(0)?,
            body: row.get(1)?,
            created_at: row.get(2)?,
        })
    })?;
    rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
}

fn summary_for_date(conn: &Connection, date: chrono::NaiveDate) -> Result<Option<DailySummary>> {
    let date_key = date.to_string();
    let cached: Option<DailySummary> = conn
        .query_row(
            "SELECT date, message, top_apps_json, keywords_json, last_context
             FROM daily_summaries WHERE date = ?1",
            [date_key.as_str()],
            |row| {
                let top_apps_json: String = row.get(2)?;
                let keywords_json: String = row.get(3)?;
                Ok(DailySummary {
                    date: row.get(0)?,
                    message: row.get(1)?,
                    top_apps: serde_json::from_str(&top_apps_json).unwrap_or_default(),
                    keywords: serde_json::from_str(&keywords_json).unwrap_or_default(),
                    last_context: row.get(4)?,
                })
            },
        )
        .optional()?;
    if cached.is_some() {
        return Ok(cached);
    }
    build_summary_for_date(conn, date).map(Some)
}

fn build_summary_for_date(conn: &Connection, date: chrono::NaiveDate) -> Result<DailySummary> {
    let start = Local
        .with_ymd_and_hms(date.year(), date.month(), date.day(), 0, 0, 0)
        .single()
        .unwrap()
        .with_timezone(&Utc);
    let end = start + Duration::days(1);
    let mut stmt = conn.prepare(
        "SELECT app_name, process_name, window_title, duration_seconds, is_idle
         FROM activity_segments
         WHERE started_at >= ?1 AND started_at < ?2
         ORDER BY started_at ASC",
    )?;
    let mut rows = stmt.query(params![start.to_rfc3339(), end.to_rfc3339()])?;
    let mut app_seconds: HashMap<String, i64> = HashMap::new();
    let mut keyword_counts: BTreeMap<String, i64> = BTreeMap::new();
    let mut last_context = None;

    while let Some(row) = rows.next()? {
        let app_name: String = row.get(0)?;
        let process_name: String = row.get(1)?;
        let window_title: String = row.get(2)?;
        let duration: i64 = row.get(3)?;
        let is_idle = row.get::<_, i64>(4)? == 1;
        if !is_idle {
            *app_seconds.entry(app_name.clone()).or_default() += duration.max(30);
            last_context = Some(if window_title.is_empty() {
                process_name
            } else {
                format!("{app_name} · {window_title}")
            });
            for keyword in summaries::keywords_from_title(&window_title) {
                *keyword_counts.entry(keyword).or_default() += 1;
            }
        }
    }

    let mut top_apps = app_seconds.into_iter().collect::<Vec<_>>();
    top_apps.sort_by(|a, b| b.1.cmp(&a.1));
    let top_apps = top_apps
        .into_iter()
        .take(5)
        .map(|(app, _)| app)
        .collect::<Vec<_>>();

    let mut keywords = keyword_counts.into_iter().collect::<Vec<_>>();
    keywords.sort_by(|a, b| b.1.cmp(&a.1));
    let keywords = keywords
        .into_iter()
        .take(6)
        .map(|(keyword, _)| keyword)
        .collect::<Vec<_>>();

    let message = summaries::summary_message(date, &top_apps, &keywords, last_context.as_deref());

    Ok(DailySummary {
        date: date.to_string(),
        message,
        top_apps,
        keywords,
        last_context,
    })
}
