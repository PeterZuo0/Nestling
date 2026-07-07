import React, { useEffect, useMemo, useRef, useState } from "react";
import ReactDOM from "react-dom/client";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import {
  Activity,
  Bell,
  BookOpen,
  Clock3,
  Database,
  Eye,
  EyeOff,
  Pause,
  Play,
  Radio,
  Shield,
  Sparkles,
  Trash2,
} from "lucide-react";
import { formatDuration, formatOptionalTime, formatTime } from "./lib/formatters";
import { collectionStateText } from "./lib/status";
import type { AppSnapshot, DailySummary, PetMood, Reminder } from "./lib/types";
import * as api from "./lib/api";
import "./styles.css";

gsap.registerPlugin(useGSAP, ScrollTrigger);

const DEFAULT_SNAPSHOT: AppSnapshot = {
  settings: {
    onboarding_completed: false,
    tracking_paused: false,
    privacy_mode: false,
    ignored_apps: [],
    window_x: 80,
    window_y: 80,
    last_morning_greeting_date: "",
  },
  database_path: "",
  log_path: "",
  pet_mood: "idle",
  collection_status: {
    state: "waiting",
    last_collected_at: null,
    current_app: null,
    current_process: null,
    current_title: null,
    current_segment_seconds: null,
    segment_count_today: 0,
    is_idle: false,
  },
  morning_greeting: null,
  morning_summary: null,
  today_summary: null,
  recent_activity: [],
  reminders: [],
  due_reminders: [],
  notes: [],
};

function useSnapshot() {
  const [snapshot, setSnapshot] = useState<AppSnapshot>(DEFAULT_SNAPSHOT);
  const [error, setError] = useState<string | null>(null);

  async function refresh() {
    try {
      const next = await api.getAppSnapshot();
      setSnapshot(next);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  useEffect(() => {
    refresh();
    const timer = window.setInterval(refresh, 10_000);
    let unlisten: (() => void) | undefined;
    listen("nestling://activity-tick", refresh).then((dispose) => {
      unlisten = dispose;
    });
    return () => {
      window.clearInterval(timer);
      if (unlisten) unlisten();
    };
  }, []);

  return { snapshot, error, refresh };
}

function PetSprite({ mood }: { mood: PetMood }) {
  return (
    <div className={`pet-sprite pet-${mood}`} aria-label={`Nestling is ${mood}`}>
      <div className="ear ear-left" />
      <div className="ear ear-right" />
      <div className="face">
        <span className="eye eye-left" />
        <span className="eye eye-right" />
        <span className="mouth" />
      </div>
      <div className="body">
        <span className="wing wing-left" />
        <span className="wing wing-right" />
      </div>
      <div className="feet">
        <span />
        <span />
      </div>
      {mood === "private" ? <Shield className="pet-prop" size={22} /> : null}
      {mood === "working" ? <BookOpen className="pet-prop" size={22} /> : null}
    </div>
  );
}

function SummaryCard({ title, summary }: { title: string; summary: DailySummary | null }) {
  if (!summary) {
    return (
      <section className="panel">
        <h2>{title}</h2>
        <p className="muted">还没有足够的本地记录。等 Nestling 陪你工作一会儿后，这里会出现温柔的回顾。</p>
      </section>
    );
  }

  return (
    <section className="panel">
      <h2>{title}</h2>
      <p className="summary-text">{summary.message}</p>
      {summary.last_context ? (
        <div className="summary-meta">
          <span>最后停在</span>
          <strong>{summary.last_context}</strong>
        </div>
      ) : null}
      {summary.top_apps.length > 0 ? (
        <div className="tag-group">
          <span>主要 app</span>
          <div className="tag-row">
            {summary.top_apps.slice(0, 4).map((app) => (
              <span key={app}>{app}</span>
            ))}
          </div>
        </div>
      ) : null}
      {summary.keywords.length > 0 ? (
        <div className="tag-group">
          <span>窗口线索</span>
          <div className="tag-row">
            {summary.keywords.slice(0, 4).map((keyword) => (
              <span key={keyword}>{keyword}</span>
            ))}
          </div>
        </div>
      ) : null}
    </section>
  );
}

function CollectionStatusPanel({ snapshot }: { snapshot: AppSnapshot }) {
  const status = snapshot.collection_status;
  const titleText = snapshot.settings.privacy_mode
    ? "隐私模式下不显示窗口标题"
    : status.current_title || status.current_process || "还没有窗口记录";

  return (
    <section className="panel live-panel">
      <div className="panel-heading-row">
        <h2>本地采集状态</h2>
        <span className={`live-pill live-${status.state}`}>
          <Radio size={13} />
          {collectionStateText(status.state)}
        </span>
      </div>

      <div className="live-current">
        <div className="live-icon">
          <Activity size={20} />
        </div>
        <div>
          <strong>{status.current_app || "等待活动"}</strong>
          <span>{titleText}</span>
        </div>
      </div>

      <div className="metric-grid">
        <div>
          <span>今日记录段</span>
          <strong>{status.segment_count_today}</strong>
        </div>
        <div>
          <span>当前段时长</span>
          <strong>{status.current_segment_seconds ? formatDuration(status.current_segment_seconds) : "0m"}</strong>
        </div>
        <div>
          <span>最近采集</span>
          <strong>{formatOptionalTime(status.last_collected_at)}</strong>
        </div>
      </div>
    </section>
  );
}

function DueReminderPanel({
  reminders,
  onUpdate,
}: {
  reminders: Reminder[];
  onUpdate: (id: number, status: Reminder["status"] | "snooze") => Promise<void>;
}) {
  if (reminders.length === 0) return null;
  const reminder = reminders[0];

  return (
    <section className="panel due-panel" role="alert" aria-live="polite">
      <div>
        <span className="due-eyebrow">到时间啦</span>
        <h2>{reminder.task}</h2>
        <p className="muted">
          {formatTime(reminder.due_at)} · {reminder.recurrence === "daily" ? "每天" : "一次"}
        </p>
      </div>
      <div className="due-actions">
        <button onClick={() => onUpdate(reminder.id, "snooze")}>稍后</button>
        <button onClick={() => onUpdate(reminder.id, "done")}>完成</button>
        <button onClick={() => onUpdate(reminder.id, "ignored")}>忽略</button>
      </div>
    </section>
  );
}

function Onboarding({
  open,
  onAccept,
}: {
  open: boolean;
  onAccept: () => Promise<void>;
}) {
  if (!open) return null;

  return (
    <section className="panel onboarding-panel">
      <div className="onboarding-icon">
        <Shield size={34} />
      </div>
      <h1>Nestling 会安静地陪你，但不会偷偷监控你。</h1>
      <p>
        它会在本机记录前台 app、窗口标题、活跃/空闲状态和提醒备忘，用来生成早报和收尾总结。
        它不会记录键盘输入、截图、聊天正文或浏览器 URL。
      </p>
      <p>
        托盘图标会始终可见。你可以随时暂停追踪、开启隐私模式、查看记录或删除历史。
      </p>
      <button className="primary-button" onClick={onAccept}>
        我知道了，开始陪伴
      </button>
    </section>
  );
}

function App() {
  const { snapshot, error, refresh } = useSnapshot();
  const [reminderText, setReminderText] = useState("");
  const [noteText, setNoteText] = useState("");
  const [ignoredApp, setIgnoredApp] = useState("");
  const [activeView, setActiveView] = useState<"home" | "records" | "privacy">("home");
  const [message, setMessage] = useState<string | null>(null);
  const [sessionGreeting, setSessionGreeting] = useState<string | null>(null);
  const shellRef = useRef<HTMLElement | null>(null);
  const workspaceRef = useRef<HTMLElement | null>(null);

  useGSAP(
    () => {
      const panels = gsap.utils.toArray<HTMLElement>(".panel");
      gsap.fromTo(
        ".pet-stage",
        { opacity: 0, scale: 0.94, y: 18 },
        { opacity: 1, scale: 1, y: 0, duration: 0.72, ease: "power3.out" },
      );
      gsap.fromTo(
        panels,
        { opacity: 0, y: 28, scale: 0.98 },
        {
          opacity: 1,
          y: 0,
          scale: 1,
          duration: 0.64,
          stagger: 0.07,
          ease: "power3.out",
        },
      );

      panels.forEach((panel) => {
        gsap.fromTo(
          panel,
          { filter: "brightness(0.82)", scale: 0.985 },
          {
            filter: "brightness(1)",
            scale: 1,
            scrollTrigger: {
              trigger: panel,
              scroller: workspaceRef.current,
              start: "top bottom-=24",
              end: "bottom top+=24",
              scrub: true,
            },
          },
        );
      });
    },
    { scope: shellRef, dependencies: [activeView] },
  );

  useEffect(() => {
    const appWindow = getCurrentWindow();
    let unlisten: (() => void) | undefined;
    appWindow.onMoved(({ payload }) => {
      api.saveWindowPosition(payload.x, payload.y).catch(() => undefined);
    }).then((dispose) => {
      unlisten = dispose;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  useEffect(() => {
    if (snapshot.morning_greeting) {
      setSessionGreeting(snapshot.morning_greeting);
    }
  }, [snapshot.morning_greeting]);

  const bubbleText = useMemo(() => {
    if (snapshot.due_reminders.length > 0) {
      return `到时间啦。你让我提醒你：${snapshot.due_reminders[0].task}`;
    }
    if (sessionGreeting) {
      return sessionGreeting;
    }
    if (snapshot.settings.privacy_mode) {
      return "隐私模式开着，我会少记一点，只安静陪你。";
    }
    if (snapshot.settings.tracking_paused) {
      return "追踪暂停了。我还在这里，但不会记录新的活动。";
    }
    return snapshot.morning_summary?.message ?? "早上好，你来啦。今天我也在这里陪你。";
  }, [snapshot, sessionGreeting]);

  async function run(action: () => Promise<unknown>, success?: string) {
    try {
      await action();
      if (success) setMessage(success);
      await refresh();
    } catch (err) {
      setMessage(err instanceof Error ? err.message : String(err));
    }
  }

  async function completeOnboarding() {
    await run(api.completeOnboarding, "Nestling 已准备好。");
  }

  async function togglePaused() {
    await run(
      () => api.setTrackingPaused(!snapshot.settings.tracking_paused),
      snapshot.settings.tracking_paused ? "已继续本地记录。" : "已暂停本地记录。",
    );
  }

  async function togglePrivacy() {
    await run(
      () => api.setPrivacyMode(!snapshot.settings.privacy_mode),
      snapshot.settings.privacy_mode ? "隐私模式已关闭。" : "隐私模式已开启。",
    );
  }

  async function addReminder() {
    const text = reminderText.trim();
    if (!text) return;
    await run(() => api.createReminderFromText(text), "我帮你记好提醒了。");
    setReminderText("");
  }

  async function addNote() {
    const body = noteText.trim();
    if (!body) return;
    await run(() => api.createNote(body), "我帮你记好了。");
    setNoteText("");
  }

  async function addIgnoredApp() {
    const app = ignoredApp.trim();
    if (!app) return;
    await run(() => api.addIgnoredApp(app), "这个 app 之后不会被记录。");
    setIgnoredApp("");
  }

  async function windDown() {
    await run(api.generateWindDownSummary, "今天已经帮你收好了。");
  }

  async function updateReminder(id: number, status: Reminder["status"] | "snooze") {
    await run(() => api.updateReminderStatus(id, status));
  }

  async function clearHistory() {
    await run(api.clearHistory, "本地历史已经删除。");
  }

  return (
    <main className="app-shell" ref={shellRef}>
      <header className="app-nav" data-tauri-drag-region>
        <div className="brand-lockup">
          <span className="brand-mark" />
          <div>
            <strong>Nestling</strong>
            <span>Local companion</span>
          </div>
        </div>
        <div className="nav-status">
          <span className={snapshot.settings.tracking_paused ? "status-dot paused" : "status-dot"} />
          {snapshot.settings.tracking_paused ? "Paused" : snapshot.settings.privacy_mode ? "Private" : "Watching locally"}
        </div>
      </header>

      <section className="pet-stage" data-tauri-drag-region>
        <div className="pet-orbit pet-orbit-one" />
        <div className="pet-orbit pet-orbit-two" />
        <div className="bubble">
          <Sparkles size={16} />
          <span>{bubbleText}</span>
        </div>
        <PetSprite mood={snapshot.pet_mood} />
        <nav className="quick-actions">
          <button title="Home" onClick={() => setActiveView("home")}>
            <Sparkles size={17} />
          </button>
          <button title="Records" onClick={() => setActiveView("records")}>
            <Database size={17} />
          </button>
          <button title="Privacy" onClick={() => setActiveView("privacy")}>
            <Shield size={17} />
          </button>
          <button title={snapshot.settings.tracking_paused ? "Resume tracking" : "Pause tracking"} onClick={togglePaused}>
            {snapshot.settings.tracking_paused ? <Play size={17} /> : <Pause size={17} />}
          </button>
        </nav>
      </section>

      <section className="workspace" ref={workspaceRef}>
        <Onboarding open={!snapshot.settings.onboarding_completed} onAccept={completeOnboarding} />
        {message ? <div className="toast">{message}</div> : null}
        {error ? <div className="error">{error}</div> : null}

        {activeView === "home" ? (
          <div className="home-grid">
            <DueReminderPanel reminders={snapshot.due_reminders} onUpdate={updateReminder} />
            <CollectionStatusPanel snapshot={snapshot} />
            <SummaryCard title="早上回来时" summary={snapshot.morning_summary} />
            <SummaryCard title="今天收尾" summary={snapshot.today_summary} />

            <section className="panel split-panel spotlight-panel">
              <div>
                <h2>帮我收尾</h2>
                <p className="muted">生成一个只总结、不评价的本地今日回顾。</p>
              </div>
              <button className="primary-button" onClick={windDown}>
                <Clock3 size={17} />
                收尾
              </button>
            </section>

            <section className="panel command-panel">
              <h2>提醒</h2>
              <div className="input-row">
                <input
                  value={reminderText}
                  onChange={(event) => setReminderText(event.target.value)}
                  onKeyDown={(event) => event.key === "Enter" && addReminder()}
                  placeholder="提醒我 3 点发消息给 Jack"
                />
                <button onClick={addReminder}>
                  <Bell size={17} />
                  记下
                </button>
              </div>
              <div className="list">
                {snapshot.reminders.slice(0, 5).map((reminder) => (
                  <article key={reminder.id} className="list-row">
                    <div>
                      <strong>{reminder.task}</strong>
                      <span>
                        {formatTime(reminder.due_at)} · {reminder.recurrence === "daily" ? "每天" : "一次"}
                      </span>
                    </div>
                    <div className="row-actions">
                      <button onClick={() => updateReminder(reminder.id, "snooze")}>稍后</button>
                      <button onClick={() => updateReminder(reminder.id, "done")}>完成</button>
                      <button onClick={() => updateReminder(reminder.id, "ignored")}>忽略</button>
                    </div>
                  </article>
                ))}
              </div>
            </section>

            <section className="panel command-panel">
              <h2>备忘</h2>
              <div className="input-row">
                <input
                  value={noteText}
                  onChange={(event) => setNoteText(event.target.value)}
                  onKeyDown={(event) => event.key === "Enter" && addNote()}
                  placeholder="帮我记一下：明天继续看 ActivityWatch"
                />
                <button onClick={addNote}>
                  <BookOpen size={17} />
                  保存
                </button>
              </div>
              <div className="list">
                {snapshot.notes.slice(0, 3).map((note) => (
                  <article key={note.id} className="list-row compact">
                    <strong>{note.body}</strong>
                    <span>{formatTime(note.created_at)}</span>
                  </article>
                ))}
              </div>
            </section>
          </div>
        ) : null}

        {activeView === "records" ? (
          <section className="panel">
            <h2>本地记录</h2>
            <p className="muted break-all">数据库：{snapshot.database_path}</p>
            <p className="muted break-all">日志：{snapshot.log_path}</p>
            <div className="list timeline">
              {snapshot.recent_activity.map((segment) => (
                <article key={segment.id} className="list-row">
                  <div>
                    <strong>{segment.is_idle ? "Idle" : segment.app_name}</strong>
                    <span>
                      {segment.window_title || segment.process_name || "No title"} · {formatDuration(segment.duration_seconds)}
                    </span>
                  </div>
                  <span>{formatTime(segment.started_at)}</span>
                </article>
              ))}
            </div>
          </section>
        ) : null}

        {activeView === "privacy" ? (
          <>
            <section className="panel">
              <h2>隐私和信任</h2>
              <div className="privacy-grid">
                <button className="privacy-action" onClick={togglePaused}>
                  {snapshot.settings.tracking_paused ? <Play size={18} /> : <Pause size={18} />}
                  <span>{snapshot.settings.tracking_paused ? "继续追踪" : "暂停追踪"}</span>
                </button>
                <button className="privacy-action" onClick={togglePrivacy}>
                  {snapshot.settings.privacy_mode ? <Eye size={18} /> : <EyeOff size={18} />}
                  <span>{snapshot.settings.privacy_mode ? "关闭隐私模式" : "开启隐私模式"}</span>
                </button>
                <button className="privacy-action danger" onClick={clearHistory}>
                  <Trash2 size={18} />
                  <span>删除历史</span>
                </button>
              </div>
            </section>

            <section className="panel">
              <h2>忽略 app</h2>
              <div className="input-row">
                <input
                  value={ignoredApp}
                  onChange={(event) => setIgnoredApp(event.target.value)}
                  onKeyDown={(event) => event.key === "Enter" && addIgnoredApp()}
                  placeholder="Slack.exe"
                />
                <button onClick={addIgnoredApp}>加入</button>
              </div>
              <div className="tag-row">
                {snapshot.settings.ignored_apps.map((app) => (
                  <span key={app}>{app}</span>
                ))}
              </div>
            </section>
          </>
        ) : null}
      </section>
    </main>
  );
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
