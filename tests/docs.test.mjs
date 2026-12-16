import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import test from "node:test";

test("offline preview pins a single bundled script and no external assets", () => {
  const html = readFileSync("docs/preview.html", "utf8").replaceAll("\r\n", "\n");
  const js = html.match(/<script type="module">([\s\S]*?)<\/script>/)?.[1];
  assert.ok(js);
  const digest = createHash("sha256").update(js).digest("base64");
  assert.ok(html.includes("sha256-" + digest));
  const markup = html.replace(js, "");
  assert.equal(markup.match(/<script\b/g)?.length, 1);
  assert.match(html, /default-src 'none'/);
  assert.doesNotMatch(markup, /<iframe|<script[^>]+src=|<link[^>]*stylesheet/i);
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
