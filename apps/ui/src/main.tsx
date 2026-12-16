import { createRoot } from "react-dom/client";
import { Shell } from "./Shell";
import { connect } from "./engine";
import wasm from "../generated/core";
import "./theme.css";
const root = document.getElementById("root");
if (!root) throw Error("Missing app root");
async function launch() {
  const payload = wasm;
  const engine = await connect(Uint8Array.from(atob(payload), (ch) => ch.charCodeAt(0)));
  const initial = engine.run({ op: "select", id: "clip" });
  if (root) createRoot(root).render(<Shell initial={initial} engine={engine} />);
}
launch().catch(() => {
  root.textContent =
    "Could not start the sandbox. Open the full HTML file in a current browser with WebAssembly enabled.";
});
