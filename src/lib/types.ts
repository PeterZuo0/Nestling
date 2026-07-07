export type PetMood = "idle" | "working" | "sleeping" | "private";

export type Settings = {
  onboarding_completed: boolean;
  tracking_paused: boolean;
  privacy_mode: boolean;
  ignored_apps: string[];
  window_x: number;
  window_y: number;
  last_morning_greeting_date: string;
};

export type ActivitySegment = {
  id: number;
  app_name: string;
  process_name: string;
  window_title: string;
  started_at: string;
  ended_at: string | null;
  duration_seconds: number;
  is_idle: boolean;
};

export type Reminder = {
  id: number;
  task: string;
  due_at: string;
  recurrence: "once" | "daily";
  status: "pending" | "done" | "ignored";
};

export type Note = {
  id: number;
  body: string;
  created_at: string;
};

export type DailySummary = {
  date: string;
  message: string;
  top_apps: string[];
  keywords: string[];
  last_context: string | null;
};

export type CollectionStatus = {
  state: "recording" | "paused" | "private" | "idle" | "waiting";
  last_collected_at: string | null;
  current_app: string | null;
  current_process: string | null;
  current_title: string | null;
  current_segment_seconds: number | null;
  segment_count_today: number;
  is_idle: boolean;
};

export type AppSnapshot = {
  settings: Settings;
  database_path: string;
  log_path: string;
  pet_mood: PetMood;
  collection_status: CollectionStatus;
  morning_greeting: string | null;
  morning_summary: DailySummary | null;
  today_summary: DailySummary | null;
  recent_activity: ActivitySegment[];
  reminders: Reminder[];
  due_reminders: Reminder[];
  notes: Note[];
};
