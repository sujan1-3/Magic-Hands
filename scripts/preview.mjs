import { createHash } from "node:crypto";
import { readFileSync, readdirSync } from "node:fs";
import { writeFileSync } from "node:fs";
const read = (p) => readFileSync(p, "utf8").replaceAll("\r\n", "\n");
const src = [
  "apps/ui/src",
  "apps/ui/public",
  "crates/core/src",
  "crates/sandbox-web/src",
].flatMap((dir) => readdirSync(dir).map((n) => dir + "/" + n));
const hash = createHash("sha256");
for (const name of [
  ...src,
  "apps/ui/vite.config.ts",
  "apps/ui/index.html",
  "scripts/core.mjs",
  "scripts/preview.mjs",
  "Cargo.lock",
  "package-lock.json",
].sort())
  hash.update(name).update(read(name));
const stamp = `<!-- MagicHands sources ${hash.digest("hex")} -->`;
if (process.argv.includes("--check")) {
  const html = read("docs/preview.html");
  if (!html.includes(stamp))
    throw Error("Run npm run preview:export and commit docs/preview.html");
} else {
  const root = "apps/ui/dist";
  const assets = readdirSync(root + "/assets");
  function asset(suffix) {
    const files = assets.filter((f) => f.endsWith(suffix));
    if (files.length !== 1) throw Error("Expected a single bundle for " + suffix);
    return read(root + "/assets/" + files[0]);
  }
  const css = asset(".css"),
    js = asset(".js").replaceAll(/<\/script/gi, "<\\/script");
  if (css.includes("url(/") || js.includes('"/mark.svg"'))
    throw Error("Preview must embed all assets");
  const csp =
    "default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:; script-src 'wasm-unsafe-eval' 'sha256-" +
    createHash("sha256").update(js).digest("base64") +
    "'; base-uri 'none'; form-action 'none'";
  const html = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="${csp}">
<title>MagicHands · Task sandbox</title>
<style>${css}</style>
</head>
<body>
<main id="root"><p>Loading the local sandbox…</p></main>
<script type="module">${js}</script>
${stamp}
<!--
${read("apps/ui/public/licenses.txt").replaceAll("--", "—")}
-->
</body></html>
`;
  writeFileSync("docs/preview.html", html);
}
