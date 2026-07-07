export type CollectionState = "recording" | "paused" | "private" | "idle" | "waiting";

export function collectionStateText(state: CollectionState) {
  const labels: Record<CollectionState, string> = {
    recording: "正在本地记录",
    paused: "已暂停",
    private: "隐私模式",
    idle: "空闲中",
    waiting: "等待第一条记录",
  };
  return labels[state];
}
