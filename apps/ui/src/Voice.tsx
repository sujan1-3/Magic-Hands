import { useEffect, useRef, useState } from "react";
import type { Engine, Session, Task, VoiceDecision } from "./engine";
import { Icon } from "./Icon";
import { hasWindows } from "./WindowsTasks";
import { Listener, type Caption, type Route } from "./speech";
import "./voice.css";

const points = [
  ["clip", "Browser", "Kyoto article"],
  ["note", "Notes", "Packing list"],
  ["search", "search", "Kyoto search"],
  ["scroll", "Browser", "Travel guide"],
] as const;
type Review = Extract<VoiceDecision, { kind: "sandbox" | "windows" }>;
type Props = {
  engine: Engine;
  session: Session;
  close: () => void;
  stop: () => void;
  run: (task: Task, value: string) => void;
  review: (value: string) => void;
};

function voices() {
  return window.speechSynthesis?.getVoices().filter((v) => v.localService) ?? [];
}
export function Voice(props: Props) {
  const { session, engine } = props;
  const current = useRef(props);
  current.current = props;
  const [mode, modeSet] = useState<Route>("local");
  const [language, lang] = useState("en");
  const [cutoff, seconds] = useState(10);
  const [listen, mic] = useState<"hold" | "free" | "off">("off");
  const [line, caption] = useState("");
  const [info, status] = useState(
    hasWindows ? "Ready · microphone off" : "Text rehearsal · microphone off",
  );
  const [point, aim] = useState("");
  const [pending, ask] = useState<Review | null>(null);
  const [choices, list] = useState<SpeechSynthesisVoice[]>([]);
  const [speaker, pick] = useState("");
  const [playing, speaks] = useState(false);
  const [consent, agree] = useState(false);
  const [meter, level] = useState(0);
  const [reply, say] = useState("");
  const worker = useRef<Listener | null>(null);
  const target = useRef("");
  const playback = useRef<SpeechSynthesisUtterance | null>(null);
  const expected = useRef<number | null>(null);
  const root = useRef<HTMLElement>(null);
  const busy = listen !== "off";
  const active = session.status === "running" || session.status === "review";
  const hindi = language === "hi";
  const cancelSpeech = () => {
    if (playback.current) {
      playback.current = null;
      window.speechSynthesis?.cancel();
    }
    speaks(false);
  };
  function speak(text: string) {
    cancelSpeech();
    say(text);
    const voice = choices.find((v) => v.voiceURI === speaker && v.localService);
    if (!voice) return;
    const u = new SpeechSynthesisUtterance(text);
    u.voice = voice;
    u.lang = voice.lang;
    playback.current = u;
    speaks(true);
    u.onend = u.onerror = () => {
      if (playback.current === u) {
        playback.current = null;
        speaks(false);
      }
    };
    window.speechSynthesis.speak(u);
  }
  function shutdown(reason: string, stopTask = false) {
    worker.current?.stop(reason);
    worker.current = null;
    expected.current = null;
    cancelSpeech();
    ask(null);
    aim("");
    target.current = "";
    say("");
    caption("");
    status(reason);
    if (stopTask && ["running", "review"].includes(current.current.session.status))
      current.current.stop();
  }
  const interrupt = useRef(shutdown);
  interrupt.current = shutdown;
  useEffect(() => {
    const blur = () => interrupt.current("Voice off · focus changed.", true);
    const hide = () => {
      if (document.hidden) blur();
    };
    const stopKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") interrupt.current("Stopped.", true);
    };
    const outside = (e: PointerEvent) => {
      if (!root.current?.contains(e.target as Node))
        interrupt.current("Voice off · you took control.");
    };
    const update = () => list(voices());
    if (hasWindows) {
      update();
      window.speechSynthesis?.addEventListener("voiceschanged", update);
    }
    window.addEventListener("keydown", stopKey);
    window.addEventListener("blur", blur);
    window.addEventListener("pagehide", blur);
    document.addEventListener("visibilitychange", hide);
    window.addEventListener("pointerdown", outside, true);
    return () => {
      window.removeEventListener("keydown", stopKey);
      window.removeEventListener("blur", blur);
      window.removeEventListener("pagehide", blur);
      document.removeEventListener("visibilitychange", hide);
      window.removeEventListener("pointerdown", outside, true);
      if (hasWindows) window.speechSynthesis?.removeEventListener("voiceschanged", update);
      interrupt.current("");
    };
  }, []);
  const complete = useRef(speak);
  complete.current = speak;
  useEffect(() => {
    if (expected.current !== session.session) return;
    if (session.status === "done") {
      expected.current = null;
      complete.current(hindi ? "काम पूरा हुआ।" : "Sandbox task complete.");
    } else if (session.status !== "running") {
      expected.current = null;
      complete.current(hindi ? "काम रुक गया।" : "Task paused. Check the sandbox.");
    }
  }, [session.session, session.status, hindi]);
  function execute(plan: Review) {
    ask(null);
    if (plan.kind === "windows") {
      if (hasWindows) {
        shutdown("Review in Windows tasks.");
        current.current.review(plan.proposal);
      }
      return;
    }
    const task = engine.tasks.find((t) => t.id === plan.id);
    if (!task || ["running", "review"].includes(current.current.session.status)) return;
    expected.current = current.current.session.session + 1;
    say(task.title);
    current.current.run(task, plan.value ?? task.sample);
  }
  function decide(result: Caption) {
    const text = result.text.trim();
    const decision = engine.voice(text, target.current, result.confidence);
    target.current = "";
    aim("");
    ask(null);
    if (decision.kind === "stop") {
      shutdown("Stopped by voice.", true);
      return;
    }
    if (decision.kind === "blocked") {
      shutdown("Protected text blocked. No task started.");
      return;
    }
    caption(text);
    const next = worker.current ? "Listening hands-free" : "Microphone off";
    if (decision.kind === "unknown" || (decision.kind === "windows" && !hasWindows)) {
      status(text ? "No matching command · " + next : "No command heard · " + next);
      return;
    }
    if (decision.kind !== "sandbox" && decision.kind !== "windows") return;
    if (decision.kind === "windows" || decision.confirm) {
      worker.current?.stop("");
      ask(decision);
      status("Check the transcript before continuing.");
      return;
    }
    status(next);
    execute(decision);
  }
  function start(handsFree: boolean) {
    if (worker.current || !hasWindows || (mode === "stream" && !consent)) return;
    cancelSpeech();
    say("");
    caption("");
    ask(null);
    target.current = point;
    const newWorker = new Listener(mode, handsFree, cutoff, {
      meter: level,
      status,
      partial: caption,
      onset: () => {
        cancelSpeech();
        say("");
        caption("");
        if (current.current.session.status === "running") {
          expected.current = null;
          current.current.stop();
        }
      },
      closed: (reason) => {
        worker.current = null;
        mic("off");
        if (reason) {
          expected.current = null;
          cancelSpeech();
          status(reason);
          aim("");
          target.current = "";
          caption("");
        }
      },
      final: decide,
    });
    worker.current = newWorker;
    mic(handsFree ? "free" : "hold");
    void newWorker.start();
  }
  const hold = (key: string) => key === " " || key === "Enter";
  const canListen = mode === "local" || consent;
  const name =
    pending?.kind === "sandbox" ? engine.tasks.find((t) => t.id === pending.id)?.title : "";
  return (
    <section className="voice" ref={root} aria-label="Voice commands">
      <div className="voiceMain">
        <div className="voiceRow">
          <span className="voiceKicker">
            {busy ? "MIC ON" : "VOICE"} ·{" "}
            {hasWindows ? (mode === "stream" ? "VOSK" : "WINDOWS") : "REHEARSAL"}
          </span>
          <span role="status">{info}</span>
        </div>
        <div className="voiceBar">
          <span className="voiceOrb" data-live={busy}>
            <Icon name="mic" size={22} />
          </span>
          <input
            aria-label="Voice transcript"
            value={line}
            readOnly={busy}
            maxLength={300}
            placeholder={
              busy ? "Listening…" : hindi ? "लेख सहेजो" : "Say or type “Save an article”"
            }
            onChange={(e) => {
              caption(e.target.value);
              ask(null);
              say("");
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !busy && !active && line.trim())
                decide({ text: line, confidence: 0 });
            }}
          />
          {busy ? (
            <span className="wave" aria-hidden="true">
              {[4, 8, 17, 12, 24, 14, 10, 19, 8, 3].map((h, i) => (
                <i
                  key={h}
                  style={{ height: 3 + (h * meter * 3) / (1 + Math.abs(5 - i) / 6) }}
                />
              ))}
            </span>
          ) : (
            <button
              type="button"
              onClick={() => decide({ text: line, confidence: 0 })}
              disabled={!line.trim() || active}
            >
              Check
            </button>
          )}
          {hasWindows && (
            <button
              className="primary hold"
              type="button"
              disabled={!canListen || listen === "free"}
              aria-pressed={listen === "hold"}
              onPointerDown={(e) => {
                if (e.button === 0) {
                  e.currentTarget.setPointerCapture(e.pointerId);
                  start(false);
                }
              }}
              onPointerUp={() => {
                if (listen === "hold") void worker.current?.finish();
              }}
              onPointerCancel={() => shutdown("Talk cancelled.")}
              onBlur={() => {
                if (listen === "hold") shutdown("Talk cancelled.");
              }}
              onContextMenu={(e) => e.preventDefault()}
              onKeyDown={(e) => {
                if (hold(e.key)) {
                  e.preventDefault();
                  if (!e.repeat) start(false);
                }
              }}
              onKeyUp={(e) => {
                if (hold(e.key) && listen === "hold") void worker.current?.finish();
              }}
            >
              {listen === "hold" ? "Release to finish" : "Hold to talk"}
            </button>
          )}
          {hasWindows && (
            <button
              type="button"
              aria-pressed={listen === "free"}
              disabled={listen === "hold" || !canListen}
              onClick={() => (listen === "free" ? shutdown("Microphone off.") : start(true))}
            >
              {listen === "free" ? "Mic off" : "Hands-free"}
            </button>
          )}
          {(busy || playing || active) && (
            <button
              type="button"
              className="voiceStop"
              onClick={() => shutdown("Stopped.", true)}
            >
              Stop
            </button>
          )}
        </div>
        {pending && (
          <div className="voiceReview">
            <span>
              {pending.kind === "windows"
                ? pending.proposal
                : name + (pending.value ? " · " + pending.value : "")}
            </span>
            <button
              type="button"
              onClick={() => {
                ask(null);
                caption("");
                status("Discarded.");
              }}
            >
              Discard
            </button>
            <button
              type="button"
              className="primary"
              disabled={active}
              onClick={() => execute(pending)}
            >
              {pending.kind === "windows" ? "Review Windows draft" : "Confirm sandbox task"}
            </button>
          </div>
        )}
        <div className="voiceRow points">
          <span>Point to</span>
          {points.map(([id, icon, title]) => (
            <button
              type="button"
              key={id}
              disabled={busy || active}
              aria-pressed={point === id}
              onClick={() => {
                target.current = point === id ? "" : id;
                aim(target.current);
                ask(null);
                caption("");
                say("");
                status(target.current ? "Say “Run this” for " + title + "." : "Point cleared.");
              }}
            >
              <Icon name={icon} size={15} />
              {title}
            </button>
          ))}
        </div>
        <p aria-live="polite">
          {reply ||
            (point
              ? "Target applies to your next command only."
              : hasWindows
                ? "Try “Write a note” or “Search the web”. Say “Stop” while listening."
                : "Try “Save an article” or select a target and type “Run this”. Live speech requires the Windows build.")}
        </p>
      </div>
      <div className="voiceOptions">
        <div className="voiceRow">
          <h2>{hasWindows ? "Speech settings" : "Try a command"}</h2>
          <button type="button" aria-label="Close voice" onClick={props.close}>
            <Icon name="close" size={16} />
          </button>
        </div>
        {hasWindows ? (
          <fieldset disabled={busy}>
            <label>
              Recognition
              <select
                value={mode}
                onChange={(e) => {
                  modeSet(e.target.value as Route);
                  lang("en");
                  agree(false);
                  shutdown("Microphone off.");
                }}
              >
                <option value="local">Windows · offline</option>
                <option value="stream">Vosk · realtime</option>
              </select>
            </label>
            <label>
              Speech language
              <select
                value={language}
                disabled={mode === "local"}
                onChange={(e) => {
                  lang(e.target.value);
                  agree(false);
                  shutdown("Microphone off.");
                }}
              >
                <option value="en">English (US)</option>
                <option value="hi">हिन्दी · Hindi</option>
              </select>
            </label>
            <label>
              Spoken replies
              <select
                value={speaker}
                onChange={(e) => {
                  cancelSpeech();
                  pick(e.target.value);
                }}
              >
                <option value="">Captions only</option>
                {choices.map((v) => (
                  <option key={v.voiceURI} value={v.voiceURI}>
                    {v.name} · {v.lang}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Idle cutoff
              <select value={cutoff} onChange={(e) => seconds(Number(e.target.value))}>
                {[5, 10, 20, 30].map((n) => (
                  <option key={n} value={n}>
                    {n} seconds
                  </option>
                ))}
              </select>
            </label>
            {mode === "stream" && (
              <label className="allowAudio">
                <input
                  type="checkbox"
                  checked={consent}
                  onChange={(e) => agree(e.target.checked)}
                />
                Send speech to my Vosk server at 127.0.0.1:2700. Load the matching language
                model first.
              </label>
            )}
          </fieldset>
        ) : (
          <div className="voiceSamples">
            {["Save an article", "Write a note", "Read further"].map((text) => (
              <button
                key={text}
                type="button"
                disabled={active}
                onClick={() => {
                  target.current = "";
                  decide({ text, confidence: 0 });
                }}
              >
                {text}
                <Icon name="arrow" size={15} />
              </button>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
