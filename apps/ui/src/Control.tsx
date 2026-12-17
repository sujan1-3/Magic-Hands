import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { Icon } from "./Icon";
import { Providers, loadPrefs, getSpend, changeSpend } from "./Providers";
import { labels, reservation } from "./routing";

export type Picked = { ticket: number; label: string };
export type Draft = { goal: string; target: Picked | undefined; guide: boolean };
type Report = { status: string; steps: string[]; latencies: number[]; modelMs: number[] };
export const denyKey = "mh.windows.exclusions";
export function discardPick() {
  void invoke("discard_pick").catch(() => {});
}
export function Picker({
  target,
  onPick,
  exclusions,
  pointOnly = false,
}: {
  target: Picked | undefined;
  onPick: (p: Picked | undefined) => void;
  exclusions: string;
  pointOnly?: boolean;
}) {
  const [left, count] = useState(0);
  const [error, fail] = useState("");
  const seq = useRef(0);
  useEffect(
    () => () => {
      if (seq.current % 2) {
        seq.current++;
        discardPick();
      }
    },
    [],
  );
  async function pick(point: boolean) {
    if (left) return;
    const id = ++seq.current;
    fail("");
    onPick(undefined);
    count(5);
    const timer = setInterval(() => count((n) => Math.max(n - 1, 1)), 1000);
    try {
      const p = await invoke<Picked>("pick_window", { point, exclusions });
      if (seq.current === id) onPick(p);
    } catch (e) {
      if (seq.current === id) fail(typeof e === "string" ? e : "Could not pick this window.");
    } finally {
      clearInterval(timer);
      if (seq.current === id) {
        seq.current++;
        count(0);
      }
    }
  }
  return (
    <div className="picker">
      {!pointOnly && (
        <button type="button" disabled={!!left} onClick={() => void pick(false)}>
          Pick window
        </button>
      )}
      <button type="button" disabled={!!left} onClick={() => void pick(true)}>
        <Icon name="point" />
        Point in 5s
      </button>
      {target && (
        <button
          type="button"
          onClick={() => {
            discardPick();
            onPick(undefined);
          }}
        >
          Clear target
        </button>
      )}
      <span role="status">
        {left
          ? "Switch to the app and hover your target · " + left + "s"
          : error ||
            target?.label ||
            "Switch to an open app during the countdown, then return here."}
      </span>
    </div>
  );
}
function percentile(ms: number[], p: number) {
  return [...ms].sort((a, b) => a - b)[Math.ceil(ms.length * p) - 1] ?? 0;
}

export function Control({
  initial,
  excluded,
  locked,
  setLocked,
}: {
  initial: Draft | undefined;
  excluded: string;
  locked: boolean;
  setLocked: (v: boolean) => void;
}) {
  const [target, select] = useState<Picked | undefined>(initial?.target);
  const [guide, mode] = useState(initial?.guide ?? true);
  const [goal, edit] = useState(initial?.goal ?? "");
  const [limit, bound] = useState(6);
  const [image, share] = useState(false);
  const [consent, allow] = useState(false);
  const [settings, configure] = useState(false);
  const [prefs, update] = useState(loadPrefs);
  const [error, fail] = useState("");
  const [result, report] = useState<Report | null>(null);
  const c = prefs.bindings.planner;
  const ready = c?.model && c.provider !== "plan";
  const previous = useRef(excluded);
  useEffect(() => {
    if (previous.current !== excluded) {
      select(undefined);
      allow(false);
      discardPick();
      previous.current = excluded;
    }
  }, [excluded]);
  useEffect(() => () => discardPick(), []);
  async function run() {
    if (!c || !target || !consent || locked) return;
    fail("");
    report(null);
    allow(false);
    try {
      const cost = reservation(c, [], getSpend()) * limit;
      if (prefs.caps.some(Boolean)) {
        const spend = getSpend();
        reservation(c, prefs.caps, spend);
        if (prefs.caps.some((v, i) => v && (spend.totals[i] ?? 0) + cost > Number(v)))
          throw Error("Lower the step limit or review your model budget.");
      }
      if (cost > 0) changeSpend(cost);
      setLocked(true);
      select(undefined);
      const data = await invoke<Report>("control_window", {
        request: {
          ticket: target.ticket,
          mode: guide ? "guide" : "do",
          goal,
          limit,
          exclusions: excluded,
          image,
          model: c.model,
          route: { provider: c.provider, endpoint: c.endpoint },
        },
      });
      report(data);
    } catch (e) {
      fail(
        typeof e === "string"
          ? e
          : e instanceof Error
            ? e.message
            : "Session stopped. Inspect your app.",
      );
    } finally {
      setLocked(false);
    }
  }
  return (
    <div className="control">
      <fieldset disabled={locked}>
        <div className="modeChoice">
          <button
            type="button"
            aria-pressed={guide}
            onClick={() => {
              mode(true);
              allow(false);
            }}
          >
            Guide
          </button>
          <button
            type="button"
            aria-pressed={!guide}
            onClick={() => {
              mode(false);
              allow(false);
            }}
          >
            Do
          </button>
          <small>{guide ? "Arrows and notes only" : "Each effect needs native approval"}</small>
        </div>
        <label>
          {initial ? "Voice draft" : "What would you like to do?"}
          <textarea
            rows={2}
            maxLength={400}
            placeholder={
              guide
                ? "Show me where to turn on Bluetooth"
                : "Enter Blue Sky in the project field"
            }
            value={goal}
            onChange={(e) => {
              edit(e.target.value);
              allow(false);
            }}
          />
        </label>
        <div className="controlRow">
          <div>
            <strong>{ready ? c.model : "Choose your planner"}</strong>
            <p>
              {ready
                ? c.provider === "compatible"
                  ? c.endpoint
                  : labels[c.provider]
                : "In Models, choose Planner and save its profile."}
            </p>
          </div>
          <button
            type="button"
            onClick={() => {
              configure(true);
              allow(false);
            }}
          >
            Models
          </button>
        </div>
        <Picker
          target={target}
          exclusions={excluded}
          onPick={(v) => {
            select(v);
            allow(false);
          }}
        />
        <div className="controlRow">
          <label>
            Step limit
            <select
              value={limit}
              onChange={(e) => {
                bound(+e.target.value);
                allow(false);
              }}
            >
              {[1, 3, 6, 9, 12].map((n) => (
                <option key={n}>{n}</option>
              ))}
            </select>
          </label>
          <label className="tick">
            <input
              type="checkbox"
              checked={image}
              disabled={!c?.profile.vision}
              onChange={(e) => {
                share(e.target.checked);
                allow(false);
              }}
            />
            Include a reduced window image on each step. Requires an image model.
          </label>
        </div>
        <label className="tick">
          <input
            type="checkbox"
            checked={consent}
            disabled={!target || !ready || !goal.trim()}
            onChange={(e) => allow(e.target.checked)}
          />
          Send this request and visible control names, states and bounds
          {image ? " plus images" : ""} to the selected planner. Charges may apply.
        </label>
        <p>
          After native approval, switch to the picked window within 12 seconds. Once the border
          appears, move the mouse or press any key to stop.
        </p>
        <button
          type="button"
          className="primary"
          disabled={!consent || !target || !goal.trim() || !ready}
          onClick={() => void run()}
        >
          Review {guide ? "Guide" : "Do"} session
        </button>
      </fieldset>
      {locked && (
        <button
          type="button"
          className="nativeStop"
          onClick={() => void invoke("stop_windows")}
        >
          Stop session
        </button>
      )}
      {error && (
        <div role="alert" className="modelError">
          {error}
        </div>
      )}
      {result && (
        <div className="feedback" role="status">
          <strong>{result.status}</strong>
          <ol>
            {result.steps.map((s, i) => (
              <li key={s + String(result.latencies[i])}>
                {s} · {result.latencies[i]} ms · model {result.modelMs[i]} ms
              </li>
            ))}
          </ol>
          <small>
            p50 {percentile(result.latencies, 0.5)} ms · p95{" "}
            {percentile(result.latencies, 0.95)} ms · excludes approval time
          </small>
        </div>
      )}
      {settings && (
        <Providers
          close={() => {
            configure(false);
            update(loadPrefs());
            share(false);
          }}
          load={() => {
            configure(false);
            update(loadPrefs());
            share(false);
          }}
        />
      )}
    </div>
  );
}
