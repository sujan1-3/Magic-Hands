import { Voice } from "./Voice";
import { WindowsTasks, hasWindows } from "./WindowsTasks";
import type { Draft } from "./Control";
import { Providers } from "./Providers";
import "./providers.css";
import { useEffect, useState, useCallback, useRef } from "react";
import type { Engine, Session, Dispatch, Review, Action, Task } from "./engine";
import { VirtualDesktop } from "./VirtualDesktop";
import { Icon } from "./Icon";
import { events, states } from "./en";
import mark from "../public/mark.svg?inline";

function Approval({ review, dispatch }: { review: Review; dispatch: Dispatch }) {
  const [edit, set] = useState(false);
  const [value, change] = useState(review.edit ?? "");
  const ticket = review.ticket;
  return (
    <section className="approval">
      <h3>Review this action</h3>
      <p>{review.effect}</p>
      {edit ? (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            dispatch({ op: "edit", ticket, value });
          }}
        >
          <label>
            Revised text
            <input
              required
              maxLength={512}
              value={value}
              onChange={(e) => change(e.target.value)}
            />
          </label>
          <div className="row">
            <button className="primary" type="submit">
              Check edit
            </button>
            <button type="button" onClick={() => set(false)}>
              Cancel
            </button>
          </div>
        </form>
      ) : (
        <div className="row">
          <button
            type="button"
            className="primary"
            onClick={() => dispatch({ op: "approve", ticket })}
          >
            Approve once
          </button>
          {review.edit !== null && (
            <button type="button" onClick={() => set(true)}>
              Edit
            </button>
          )}
          <button type="button" onClick={() => dispatch({ op: "deny", ticket })}>
            Deny
          </button>
        </div>
      )}
    </section>
  );
}
function Monitor({
  s,
  dispatch,
  close,
}: {
  s: Session;
  dispatch: Dispatch;
  close: () => void;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const [caps, set] = useState(s.usage.caps);
  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);
  const data =
    "data:application/json;charset=utf-8," +
    encodeURIComponent(JSON.stringify(s.audit, null, 2));
  return (
    <dialog ref={ref} onCancel={close} aria-label="Usage and audit">
      <div className="subhead">
        <h2>Usage & audit</h2>
        <button type="button" onClick={close} aria-label="Close">
          <Icon name="close" />
        </button>
      </div>
      <p>
        One credit per proposal, including Done. Each credit represents $0.001 in this
        simulation. No actual charges.
      </p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          dispatch({ op: "limits", caps });
          close();
        }}
      >
        <div className="caps">
          {["Session", "Daily", "Monthly"].map((key, i) => (
            <label key={key}>
              {key} limit
              <input
                required
                type="number"
                min="1"
                max="100000"
                value={caps[i] || ""}
                onChange={(e) =>
                  set(caps.map((v, j) => (i === j ? Number(e.target.value) : v)))
                }
              />
              <small>{s.usage.spent[i]} used</small>
            </label>
          ))}
        </div>
        <button className="primary" type="submit">
          Apply limits
        </button>
      </form>
      <div className="subhead">
        <h3>Audit log</h3>
        <div className="row">
          <a href={data} download="magichands-audit.json">
            Export JSON
          </a>
          <button type="button" onClick={() => dispatch({ op: "clear" })}>
            Clear
          </button>
        </div>
      </div>
      <p>Last 256 events in memory. Closing the page clears all usage and logs.</p>
      <ol className="audit">
        {[...s.audit].reverse().map((e) => (
          <li key={e.seq}>
            <small>
              #{e.session} · {e.ms} ms · {events[e.kind]}
            </small>
            {e.text}
          </li>
        ))}
      </ol>
    </dialog>
  );
}
function Timeline({ s }: { s: Session }) {
  const history = s.audit.filter(
    (e) => e.session === s.session && e.kind !== "policy" && s.status !== "idle",
  );
  const feed = useRef<HTMLOListElement>(null);
  useEffect(() => {
    if (feed.current && history.length) feed.current.scrollTop = feed.current.scrollHeight;
  }, [history.length]);
  return (
    <section className="timeline">
      <div className="subhead">
        <h2>Activity</h2>
        <span>
          {s.step} / {s.total} steps
        </span>
      </div>
      <progress aria-label="Task progress" value={s.step} max={s.total || 1} />
      {history.length ? (
        <ol ref={feed}>
          {history.map((e) => (
            <li key={e.seq} className={e.kind}>
              <span className="dot">
                {e.kind === "verified" && <Icon name="check" size={11} />}
              </span>
              <div>
                <small>{events[e.kind]}</small>
                {e.text}
              </div>
            </li>
          ))}
        </ol>
      ) : (
        <div className="empty">
          <Icon name="activity" size={28} />
          <strong>Watch the agent work</strong>
          <p>Run a task to see each verified step. You can stop it at any time.</p>
        </div>
      )}
      <div role="status" className="now">
        {s.label || s.reason || (s.status === "idle" ? "Waiting for a task" : states[s.status])}
      </div>
      <footer>
        <span>~{s.usage.tokens} tokens</span>
        <span>${((s.usage.spent[0] ?? 0) / 1000).toFixed(3)} simulated</span>
      </footer>
    </section>
  );
}
function pricingDate() {
  const now = new Date();
  return { day: now.getDate(), month: now.getFullYear() * 12 + now.getMonth() };
}
export function Shell({ engine, initial }: { engine: Engine; initial: Session }) {
  const [s, set] = useState(initial);
  const [query, search] = useState("");
  const [input, change] = useState("");
  const [speed, pace] = useState(310);
  const [voice, openVoice] = useState(false);
  const [draft, propose] = useState<Draft>();
  const [windows, openWindows] = useState(false);
  const [models, openModels] = useState(false);
  const [monitor, show] = useState(false);
  const [error, fail] = useState(false);
  const dispatch = useCallback(
    (cmd: Action) => {
      try {
        set(engine.run(cmd));
      } catch {
        fail(true);
      }
    },
    [engine],
  );
  const running = s.status === "running",
    active = running || s.status === "review";
  const paused = s.status === "paused" || s.status === "limit";
  const capped = s.usage.spent.some((n, i) => n >= (s.usage.caps[i] ?? 0));
  const task = engine.tasks.find((t) => t.id === s.task);
  const match = query.trim() ? engine.suggest(query) : null;
  const suggested = engine.tasks.find((t) => t.id === match);
  const select = (t: Task) => {
    search("");
    change(t.sample);
    dispatch({ op: "select", id: t.id });
  };
  useEffect(() => {
    if (!running || error) return;
    const timer = setTimeout(() => dispatch({ op: "tick", epoch: s.epoch }), speed);
    return () => clearTimeout(timer);
  }, [dispatch, s, running, speed, error]);
  useEffect(() => {
    if (!active) return;
    const stop = () => dispatch({ op: "stop" });
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") stop();
    };
    const hide = () => {
      if (document.hidden) stop();
    };
    const takeover = (event: Event) => {
      if (!running) return;
      const el = event.target;
      if (el instanceof Element && el.closest(".bar, .top, dialog")) return;
      stop();
    };
    window.addEventListener("pointerdown", takeover, true);
    window.addEventListener("keydown", takeover, true);
    window.addEventListener("keydown", key);
    window.addEventListener("blur", stop);
    document.addEventListener("visibilitychange", hide);
    return () => {
      window.removeEventListener("pointerdown", takeover, true);
      window.removeEventListener("keydown", takeover, true);
      window.removeEventListener("keydown", key);
      window.removeEventListener("blur", stop);
      document.removeEventListener("visibilitychange", hide);
    };
  }, [dispatch, active, running]);
  if (error || !task)
    return <p role="alert">Sandbox stopped. Reload to start a new session.</p>;
  const run = () => {
    if (active) dispatch({ op: "stop" });
    else if (paused) dispatch({ op: "resume" });
    else dispatch({ op: "start", id: task.id, input, ...pricingDate() });
  };
  return (
    <div className="workspace" data-state={s.status}>
      <header className="top">
        <div className="brand">
          <img src={mark} width="36" height="36" alt="" />
          MagicHands<span>Sandbox</span>
        </div>
        <div className="row">
          <button
            type="button"
            className="voiceToggle"
            aria-pressed={voice}
            onClick={() => openVoice(!voice)}
          >
            <Icon name="mic" />
            Voice
          </button>
          {hasWindows && (
            <button
              type="button"
              className="primary"
              onClick={() => {
                if (active) dispatch({ op: "stop" });
                propose(undefined);
                openWindows(true);
              }}
            >
              <Icon name="play" />
              Windows tasks
            </button>
          )}
          <button
            className="modelToggle"
            type="button"
            onClick={() => {
              if (active) dispatch({ op: "stop" });
              openModels(true);
            }}
          >
            <Icon name="Settings" />
            Models
          </button>
          <span className="offline">
            <i />
            Local sandbox
          </span>
          <button
            type="button"
            onClick={() => {
              if (active) dispatch({ op: "stop" });
              show(true);
            }}
          >
            <Icon name="activity" />
            Usage & audit
          </button>
        </div>
      </header>
      {voice && !windows && !models && !monitor && (
        <Voice
          engine={engine}
          session={s}
          close={() => openVoice(false)}
          stop={() => dispatch({ op: "stop" })}
          run={(t, value) => {
            search("");
            change(value);
            dispatch({ op: "start", id: t.id, input: value, ...pricingDate() });
          }}
          review={(value) => {
            propose(value);
            openVoice(false);
            openWindows(true);
          }}
        />
      )}
      <div className="layout">
        <aside>
          <h2>
            Task library <small>{engine.tasks.length}</small>
          </h2>
          <form
            className="request"
            onSubmit={(e) => {
              e.preventDefault();
              if (suggested) select(suggested);
            }}
          >
            <Icon name="search" size={16} />
            <input
              disabled={active}
              placeholder="Describe a task…"
              aria-label="Describe a task"
              value={query}
              onChange={(e) => search(e.target.value)}
              maxLength={250}
            />
          </form>
          {query.trim() && (
            <div className="suggestion">
              {suggested ? (
                <button type="button" onClick={() => select(suggested)}>
                  Try {suggested.title} <Icon name="arrow" />
                </button>
              ) : (
                <p>No local match. Choose a task below.</p>
              )}
            </div>
          )}
          <select
            className="mobile"
            aria-label="Pick a task"
            value={task.id}
            disabled={active}
            onChange={(e) => {
              const t = engine.tasks.find((t) => t.id === e.target.value);
              if (t) select(t);
            }}
          >
            {engine.tasks.map((t) => (
              <option key={t.id} value={t.id}>
                {t.title}
              </option>
            ))}
          </select>
          <nav aria-label="Sandbox tasks">
            {engine.tasks.map((t) => (
              <button
                type="button"
                key={t.id}
                disabled={active}
                aria-pressed={task.id === t.id}
                onClick={() => select(t)}
              >
                <Icon
                  name={t.id === "custom" ? "code" : t.id === "password" ? "lock" : t.app}
                  size={17}
                />
                {t.title}
                {t.id === task.id && <span className="activeMark" />}
              </button>
            ))}
          </nav>
        </aside>
        <div className="stage">
          <div className="intro">
            <div className="row">
              <div className="kicker">
                {task.id === "custom" ? "SANDBOX SCRIPT" : "SCRIPTED AGENT"}
              </div>
              <span className="state">{states[s.status]}</span>
            </div>
            <h1>{task.title}</h1>
            <p>{task.prompt}</p>
          </div>
          {task.field && (
            <label className="field" htmlFor="task-input">
              {task.field}
              {task.id === "custom" ? (
                <textarea
                  id="task-input"
                  disabled={active || paused}
                  rows={5}
                  maxLength={8192}
                  value={input}
                  onChange={(e) => change(e.target.value)}
                />
              ) : (
                <input
                  id="task-input"
                  disabled={active || paused}
                  maxLength={512}
                  value={input}
                  onChange={(e) => change(e.target.value)}
                />
              )}
            </label>
          )}
          <div className="bar">
            <button
              type="button"
              className={active ? "primary stop" : "primary"}
              onClick={run}
              disabled={paused ? capped : !active && !!task.field && !input.trim()}
            >
              <Icon name={active ? "stop" : "play"} size={16} />
              {active
                ? "Stop"
                : paused
                  ? "Resume"
                  : s.status === "idle"
                    ? "Run task"
                    : "Run again"}
            </button>
            <button
              type="button"
              onClick={() => {
                change(task.sample);
                dispatch({ op: "reset" });
              }}
              aria-label="Reset task"
            >
              <Icon name="reset" size={16} />
              <span>Reset</span>
            </button>
            <select
              aria-label="Playback speed"
              value={speed}
              onChange={(e) => pace(Number(e.target.value))}
            >
              {[
                [620, "0.5×"],
                [310, "1×"],
                [155, "2×"],
                [40, "8×"],
              ].map(([v, label]) => (
                <option value={v} key={v}>
                  {label} speed
                </option>
              ))}
            </select>
          </div>
          {s.review && <Approval review={s.review} key={s.review.ticket} dispatch={dispatch} />}
          {s.status === "limit" && (
            <button type="button" className="notice" onClick={() => show(true)}>
              Budget reached · Adjust limits
            </button>
          )}
          <div className="canvas">
            <VirtualDesktop s={s} key={`${s.session}-${s.task}-${s.status === "idle"}`} />
            <Timeline s={s} />
          </div>
          <p className="footnote">
            <Icon name="lock" size={14} />
            Sandbox tasks stay virtual. Only explicit model requests can send task text.
          </p>
        </div>
      </div>
      {windows && <WindowsTasks initial={draft} close={() => openWindows(false)} />}
      {models && (
        <Providers
          close={() => openModels(false)}
          load={(script) => {
            const custom = engine.tasks.find((t) => t.id === "custom");
            if (!custom) return;
            select(custom);
            change(script);
            openModels(false);
          }}
        />
      )}
      {monitor && <Monitor s={s} dispatch={dispatch} close={() => show(false)} />}
    </div>
  );
}
