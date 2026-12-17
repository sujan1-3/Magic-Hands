import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const read = (path) => readFileSync(path, "utf8").replaceAll("\r\n", "\n");
const lock = JSON.parse(read("package-lock.json"));
const targets = [
  "x86_64-pc-windows-msvc",
  "x86_64-pc-windows-gnu",
  "aarch64-linux-android",
  "wasm32-unknown-unknown",
];
const metadata = JSON.parse(
  execFileSync(
    "cargo",
    [
      "metadata",
      "--locked",
      "--format-version",
      "1",
      ...targets.flatMap((t) => ["--filter-platform", t]),
    ],
    { encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
  ),
);
const records = new Map();
function add(kind, name, version, license, url) {
  if (!license) throw new Error(`Review the missing license for ${name}`);
  const purl = `pkg:${kind}/${name.replace("@", "%40")}@${version}`;
  records.set(purl, {
    type: "library",
    name,
    version,
    purl,
    licenses: [{ expression: license.replace(/\s*\/\s*/g, " OR ") }],
    externalReferences: [{ type: "distribution", url }],
  });
}
for (const [path, item] of Object.entries(lock.packages)) {
  if (path)
    add("npm", path.split("node_modules/").at(-1), item.version, item.license, item.resolved);
}
for (const p of metadata.packages) {
  if (p.source)
    add(
      "cargo",
      p.name,
      p.version,
      p.license,
      `https://crates.io/api/v1/crates/${p.name}/${p.version}/download`,
    );
}
const components = [...records.keys()].sort().map((key) => records.get(key));
const scope =
  "M3 source inventory for the npm lock (including optional tooling) and Cargo Windows x64, Android ARM64 and WebAssembly targets. Generated Gradle, SDK and runtime artifacts need separate release review.";
const bom = {
  bomFormat: "CycloneDX",
  specVersion: "1.6",
  version: 1,
  metadata: {
    component: {
      type: "application",
      name: "MagicHands",
      version: lock.version,
      description: scope,
    },
  },
  components,
};
writeFileSync("docs/sbom.cdx.json", `${JSON.stringify(bom, null, 2)}\n`);
const notices = [
  "MagicHands | Third-party source inventory",
  "",
  scope,
  "Upstream packages retain their own licenses. Exact source archives are linked below.",
  "MPL-2.0 source and changes must remain available as applicable. See https://mozilla.org/MPL/2.0/.",
  "",
  ...components.map(
    (c) => `${c.purl}  ${c.licenses[0].expression}  ${c.externalReferences[0].url}`,
  ),
];
const ui = [
  "React, React DOM and Scheduler",
  ...new Set(
    ["react", "react-dom", "scheduler"].map((name) =>
      read(`node_modules/${name}/LICENSE`).trimEnd(),
    ),
  ),
  "",
  "Tauri JavaScript API",
  read("node_modules/@tauri-apps/api/LICENSE-MIT").trimEnd(),
  "",
  "Inter Variable",
  read("node_modules/@fontsource-variable/inter/LICENSE").trimEnd(),
  "",
];
writeFileSync("apps/ui/public/licenses.txt", ui.join("\n"));
writeFileSync("THIRD_PARTY_NOTICES", [...notices, "", ...ui].join("\n"));
console.log(`Inventoried ${components.length} packages`);
