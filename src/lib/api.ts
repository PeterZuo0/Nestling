import { invoke } from "@tauri-apps/api/core";
import type { AppSnapshot, Reminder } from "./types";

export function getAppSnapshot() {
  return invoke<AppSnapshot>("get_app_snapshot");
}

export function completeOnboarding() {
  return invoke("complete_onboarding");
}

export function setTrackingPaused(paused: boolean) {
  return invoke("set_tracking_paused", { paused });
}

export function setPrivacyMode(enabled: boolean) {
  return invoke("set_privacy_mode", { enabled });
}

export function saveWindowPosition(x: number, y: number) {
  return invoke("save_window_position", { x, y });
}

export function addIgnoredApp(app: string) {
  return invoke("add_ignored_app", { app });
}

export function createReminderFromText(text: string) {
  return invoke("create_reminder_from_text", { text });
}

export function updateReminderStatus(id: number, status: Reminder["status"] | "snooze") {
  return invoke("update_reminder_status", { id, status });
}

export function createNote(body: string) {
  return invoke("create_note", { body });
}

export function generateWindDownSummary() {
  return invoke("generate_wind_down_summary");
}

export function clearHistory() {
  return invoke("clear_history");
}
