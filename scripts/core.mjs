import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { resolve } from "node:path";
const target = "wasm32-unknown-unknown";
const roots = [
  homedir(),
  process.env.CARGO_HOME,
  process.env.RUSTUP_HOME,
  process.cwd(),
].filter(Boolean);
const flags = roots.map((path, i) => `--remap-path-prefix=${path}=/build/${i}`);
execFileSync(
  "cargo",
  ["build", "--locked", "--release", "--target", target, "-p", "magichands-sandbox-web"],
  { stdio: "inherit", env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") } },
);
const { target_directory } = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps", "--locked"], {
    encoding: "utf8",
  }),
);
const bytes = readFileSync(
  resolve(target_directory, target, "release", "magichands_sandbox_web.wasm"),
);
if (
  roots.some((path) => bytes.includes(path)) ||
  WebAssembly.Module.imports(new WebAssembly.Module(bytes)).length
)
  throw Error("Unexpected local path or host import in sandbox");
mkdirSync("apps/ui/generated", { recursive: true });
writeFileSync("apps/ui/generated/core.wasm", bytes);
writeFileSync("apps/ui/generated/core.ts", `export default "${bytes.toString("base64")}";\n`);
