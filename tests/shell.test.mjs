import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";

const config = JSON.parse(readFileSync("apps/desktop/tauri.conf.json", "utf8"));

test("the shared view explains the offline build without fake controls", async () => {
  const server = await createServer({
    root: resolve("apps/ui"),
    server: { middlewareMode: true, hmr: false, watch: null },
    optimizeDeps: { noDiscovery: true },
  });
  try {
    const { Shell } = await server.ssrLoadModule("/src/Shell.tsx");
    const html = renderToStaticMarkup(createElement(Shell));
    assert.match(html, /<h1[^>]*>MagicHands<\/h1>/);
    assert.match(html, /Offline/);
    assert.match(html, /<summary>What can this build do\?<\/summary>/);
    assert.doesNotMatch(html, /<button|<input|https?:\/\//);
  } finally {
    await server.close();
  }
});

test("Tauri points at the shared frontend and ships the preview icons", () => {
  assert.equal(resolve("apps/desktop", config.build.frontendDist), resolve("apps/ui/dist"));
  assert.equal(config.version, JSON.parse(readFileSync("package.json", "utf8")).version);
  for (const icon of config.bundle.icon) {
    assert.ok(existsSync(resolve("apps/desktop", icon)), icon);
  }
});

test("M0 declares no device capability and no production web connections", () => {
  assert.deepEqual(config.app.security.capabilities, []);
  assert.match(config.app.security.csp, /(?:^|;\s*)connect-src 'none'(?:;|$)/);
  assert.equal(config.app.withGlobalTauri ?? false, false);
  assert.equal(config.bundle.active, false);
});
