import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { Providers } from "./Providers";
import { Icon } from "./Icon";
import "./windows.css";

export const hasWindows =
  isTauri() &&
  location.hostname === "tauri.localhost" &&
  !location.port &&
  /Windows NT/.test(navigator.userAgent);

const examples = [
  [
    "Notes",
    "Notepad",
    "Write and save a new note",
    "note Bring tea",
    "Write a note in Notepad saying Bring tea.",
  ],
  [
    "Files",
    "File Explorer",
    "Rename a fresh Draft.txt",
    "rename Trip notes",
    "Rename Draft.txt to Trip notes.txt in File Explorer.",
  ],
  [
    "Browser",
    "Microsoft Edge",
    "Search Bing in a new window",
    "search Kyoto gardens",
    "Search the web for Kyoto gardens.",
  ],
  [
    "Settings",
    "Settings",
    "Change Windows appearance",
    "appearance dark",
    "Change Windows appearance to dark mode.",
  ],
] as const;
const denyKey = "mh.windows.exclusions";
export function WindowsTasks({ close, initial }: { close: () => void; initial: string }) {
  const ref = useRef<HTMLDialogElement>(null);
  const [proposal, edit] = useState<string>(initial || examples[0][3]);
  const [prompt, ask] = useState<string>(initial || examples[0][4]);
  const [planning, plan] = useState(false);
  const [capture, allow] = useState(false);
  const [denied, exclude] = useState(() => localStorage.getItem(denyKey) ?? "");
  const [result, report] = useState("");
  const [busy, running] = useState(false);
  const [error, fail] = useState(false);
  const [source, origin] = useState(initial ? "Voice draft" : "Example");
  const key = proposal.trim().split(" ")[0]?.toLowerCase();
  const selected = examples.find((t) => t[3].startsWith(key + " "));
  const files = key === "note" || key === "rename";
  useEffect(() => {
    const el = ref.current;
    el?.showModal();
    return () => el?.close();
  }, []);
  function change(value: string, label: string) {
    edit(value);
    origin(label);
    report("");
    fail(false);
    allow(false);
  }
  async function run() {
    if (busy || !selected) return;
    running(true);
    fail(false);
    report(
      "Review the Windows confirmation. Move the mouse or press any key to stop during execution.",
    );
    try {
      const message = await invoke<string>("windows_task", {
        proposal,
        exclusions: denied,
        capture: files && capture,
      });
      report(message);
    } catch (e) {
      fail(true);
      report(typeof e === "string" ? e : "Task stopped. Check the target window.");
    } finally {
      running(false);
    }
  }
  function stop() {
    void invoke("stop_windows").catch(() => {});
  }
  return (
    <dialog
      ref={ref}
      className="models nativeTasks"
      aria-label="Windows tasks"
      onCancel={(e) => {
        e.preventDefault();
        if (busy) stop();
        else close();
      }}
    >
      <div className="subhead">
        <h2>Windows tasks</h2>
        <button type="button" disabled={busy} onClick={close} aria-label="Close Windows tasks">
          <Icon name="close" />
        </button>
      </div>
      <div className="deviceNotice">
        <span className="kicker">THIS PC</span>
        <p>These actions use real apps. Each run needs your approval.</p>
      </div>
      <fieldset disabled={busy}>
        <div className="winGrid">
          {examples.map(([icon, app, description, sample, request]) => (
            <button
              type="button"
              key={app}
              aria-pressed={selected?.[1] === app}
              onClick={() => {
                change(sample, "Example");
                ask(request);
              }}
            >
              <Icon name={icon} />
              <span>
                {app}
                <small>{description}</small>
              </span>
            </button>
          ))}
        </div>
        <div className="winRequest">
          <label>
            Describe a task for AI
            <input
              type="text"
              maxLength={400}
              value={prompt}
              onChange={(e) => {
                ask(e.target.value);
                change("", "Awaiting plan");
              }}
            />
          </label>
          <button type="button" disabled={!prompt.trim()} onClick={() => plan(true)}>
            <Icon name="arrow" />
            Plan with AI
          </button>
        </div>
        <div className="reviewWin">
          <label>
            {source} · Action to review
            <input
              value={proposal}
              maxLength={512}
              spellCheck={false}
              onChange={(e) => change(e.target.value, "Edited")}
            />
          </label>
          <p>
            {key === "note"
              ? "A new text file will be saved under the local MagicHands task folder."
              : key === "rename"
                ? "Only a new draft in the local MagicHands task folder will be renamed."
                : key === "search"
                  ? "The query will be sent to Bing and may appear in browser history."
                  : key === "appearance"
                    ? "Choose appearance dark or appearance light. This changes your actual Windows theme."
                    : "Start with note, rename, search or appearance."}
          </p>
          {files && (
            <label className="tick">
              <input
                type="checkbox"
                checked={capture}
                onChange={(e) => allow(e.target.checked)}
              />
              Compare local window images and try OCR. Visible tabs may be included.
            </label>
          )}
          <details>
            <summary>Excluded apps</summary>
            <label>
              App names, separated by commas
              <input
                placeholder="Example: Notepad, msedge.exe"
                value={denied}
                onChange={(e) => {
                  localStorage.setItem(denyKey, e.target.value);
                  exclude(e.target.value);
                }}
              />
            </label>
          </details>
        </div>
      </fieldset>
      {result && (
        <div className={error ? "modelError" : "feedback"} role="status">
          {result}
        </div>
      )}
      <div className="winActions">
        <p>
          Move the mouse or press any key to stop. <br />
          Esc twice · Ctrl + Shift + Space
        </p>
        {busy ? (
          <button type="button" className="nativeStop" onClick={stop}>
            <Icon name="stop" />
            Stop
          </button>
        ) : (
          <button type="button" className="primary" disabled={!selected} onClick={run}>
            <Icon name="play" />
            Review &amp; run
          </button>
        )}
      </div>
      {planning && (
        <Providers
          windowsPrompt={prompt}
          close={() => plan(false)}
          load={(s) => {
            change(s, "AI proposal");
            plan(false);
          }}
        />
      )}
    </dialog>
  );
}
