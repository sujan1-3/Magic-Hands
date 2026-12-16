import { readFileSync, writeFileSync } from "node:fs";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";

const read = (path) => readFileSync(path, "utf8").replaceAll("\r\n", "\n");
const base64 = (path) => readFileSync(path).toString("base64");
const server = await createServer({
  root: "apps/ui",
  server: { middlewareMode: true, hmr: false, watch: null },
  optimizeDeps: { noDiscovery: true },
});
try {
  const { Shell } = await server.ssrLoadModule("/src/Shell.tsx");
  const logo = Buffer.from(read("apps/ui/public/mark.svg")).toString("base64");
  const font = base64(
    "node_modules/@fontsource-variable/inter/files/inter-latin-wght-normal.woff2",
  );
  const body = renderToStaticMarkup(createElement(Shell)).replaceAll(
    "/mark.svg",
    `data:image/svg+xml;base64,${logo}`,
  );
  const html = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; font-src data:; style-src 'unsafe-inline'; base-uri 'none'">
<title>MagicHands · Offline preview</title>
<style>
@font-face{font-family:"Inter Variable";font-weight:100 900;src:url(data:font/woff2;base64,${font}) format("woff2")}
${read("apps/ui/src/theme.css")}
</style>
</head>
<body>
<main id="root">${body}</main>
<!--
${read("apps/ui/public/licenses.txt").replaceAll("--", "—")}
-->
</body></html>
`;
  if (process.argv.includes("--check")) {
    if (read("docs/preview.html") !== html)
      throw new Error("Run npm run preview:export and commit docs/preview.html");
  } else {
    writeFileSync("docs/preview.html", html);
  }
} finally {
  await server.close();
}
