import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import { connect } from "../apps/ui/src/engine.ts";

const config = JSON.parse(readFileSync("apps/desktop/tauri.conf.json", "utf8"));
const html = readFileSync("docs/preview.html", "utf8");
const payload = html.match(/AGFzbQE[A-Za-z0-9+/=]{50000,}/)?.[0];
assert.ok(payload, "Embedded sandbox module");
const modules = [
  ["published", Buffer.from(payload, "base64")],
  ["current", readFileSync("apps/ui/generated/core.wasm")],
];
for (const [name, bytes] of modules) {
  test(name + " WebAssembly has zero imports and runs all tasks", async () => {
    assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)), []);
    const { tasks, run, suggest } = await connect(bytes);
    assert.equal(tasks.length, 12);
    assert.equal(suggest("Please archive my file"), "archive");
    for (const t of tasks) {
      let s = run({ op: "start", id: t.id, input: t.sample, day: 1, month: 1 });
      for (let i = 0; i < 120; i++) {
        if (s.status === "review") {
          assert.ok(["mail", "theme", "delete"].includes(t.id));
          s = run({ op: "approve", ticket: s.review.ticket });
        } else if (s.status === "running") s = run({ op: "tick", epoch: s.epoch });
        else break;
      }
      assert.equal(s.status, t.id === "password" ? "blocked" : "done", t.id);
      if (t.id === "clip") assert.ok(s.desk.saved && s.desk.note.includes("Kyoto"));
      if (t.id === "mail") assert.ok(s.desk.sent);
    }
  });
}
test("Tauri shares assets and grants no generic webview permissions", () => {
  assert.equal(resolve("apps/desktop", config.build.frontendDist), resolve("apps/ui/dist"));
  assert.equal(config.version, JSON.parse(readFileSync("package.json", "utf8")).version);
  for (const icon of config.bundle.icon) assert.ok(existsSync(resolve("apps/desktop", icon)));
  assert.deepEqual(config.app.security.capabilities, []);
  assert.match(
    config.app.security.csp,
    /connect-src ipc: http:\/\/ipc\.localhost https:\/\/ipc\.localhost;/,
  );
  assert.match(config.app.security.csp, /script-src 'self' 'wasm-unsafe-eval'/);
  assert.equal(config.app.withGlobalTauri ?? false, false);
  assert.equal(config.bundle.active, false);
});
