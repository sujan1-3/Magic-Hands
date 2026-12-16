import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import test from "node:test";

test("offline preview needs no scripts, external styles or remote assets", () => {
  const html = readFileSync("docs/preview.html", "utf8");
  assert.match(html, /<summary>What can this build do\?<\/summary>/);
  assert.match(html, /default-src 'none'/);
  assert.doesNotMatch(html, /<script|<iframe|<link[^>]*stylesheet|(?:src|href)="(?!data:)/i);
});

test("local Markdown links resolve in a clean checkout", () => {
  for (const folder of [".", "docs", "docs/decisions", "apps/android", "sandbox"]) {
    for (const name of readdirSync(folder).filter((f) => f.endsWith(".md"))) {
      const file = join(folder, name);
      for (const match of readFileSync(file, "utf8").matchAll(/\]\(([^)# ]+)/g)) {
        const target = match[1];
        if (!/^https?:/.test(target)) {
          assert.ok(
            existsSync(resolve(dirname(file), target)),
            `${file} links to missing ${target}`,
          );
        }
      }
    }
  }
});
