import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { connect } from "../apps/ui/src/engine.ts";
import { Gate } from "../apps/ui/src/speech.ts";

test("speech gate retains a short lead-in and emits nothing while idle", () => {
  const gate = new Gate();
  const quiet = new Int16Array(1024);
  const loud = new Int16Array(1024).fill(2700);
  for (let n = 0; n < 500; n++) assert.equal(gate.push(quiet).frames.length, 0);
  assert.equal(gate.push(loud).first, false);
  assert.equal(gate.push(quiet).frames.length, 0);
  gate.push(loud);
  const start = gate.push(loud);
  assert.equal(start.first, true);
  assert.equal(start.frames.length, 5);
  for (let n = 0; n < 10; n++) assert.equal(gate.push(quiet).done, false);
  assert.equal(gate.push(quiet).done, true);
});
test("continuous input reaches a hard per-turn limit", () => {
  const gate = new Gate();
  const audio = new Int16Array(1024).fill(4200);
  let limit = false;
  for (let n = 0; n < 225; n++) if (gate.push(audio).limit) limit = true;
  assert.ok(limit);
});
test("voice preparation is read-only and confidence cannot authorize a device", async () => {
  const e = await connect(readFileSync("apps/ui/generated/core.wasm"));
  const before = e.run({ op: "snapshot" });
  assert.equal(e.voice("run this", "", 100).kind, "unknown");
  assert.equal(e.voice("run this", "clip", 100).id, "clip");
  assert.equal(e.voice("save this", "note", 99).kind, "unknown");
  assert.equal(e.voice("stop", "search", 0).kind, "stop");
  assert.equal(e.voice("save an article", "", 84).confirm, true);
  assert.equal(e.voice("save an article", "", 100.1).confirm, true);
  assert.equal(e.voice("windows note Bring tea", "", 100).kind, "windows");
  assert.equal(e.voice("windows run app", "", 100).kind, "unknown");
  assert.equal(e.voice("approve", "", 100).kind, "unknown");
  assert.deepEqual(e.run({ op: "snapshot" }), before);
});
