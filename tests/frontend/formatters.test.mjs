import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const buildDir = process.env.FRONTEND_TEST_BUILD_DIR;
const formatters = await import(pathToFileURL(join(buildDir, "formatters.mjs")));
const status = await import(pathToFileURL(join(buildDir, "status.mjs")));

describe("frontend formatters", () => {
  it("formats short and long durations", () => {
    assert.equal(formatters.formatDuration(1), "1m");
    assert.equal(formatters.formatDuration(59), "1m");
    assert.equal(formatters.formatDuration(3600), "1h");
    assert.equal(formatters.formatDuration(5400), "1h 30m");
  });

  it("formats missing optional time as a local empty state", () => {
    assert.equal(formatters.formatOptionalTime(null), "还没开始");
  });
});

describe("collection status labels", () => {
  it("maps every collection state to reader-facing Chinese copy", () => {
    assert.equal(status.collectionStateText("recording"), "正在本地记录");
    assert.equal(status.collectionStateText("paused"), "已暂停");
    assert.equal(status.collectionStateText("private"), "隐私模式");
    assert.equal(status.collectionStateText("idle"), "空闲中");
    assert.equal(status.collectionStateText("waiting"), "等待第一条记录");
  });
});
