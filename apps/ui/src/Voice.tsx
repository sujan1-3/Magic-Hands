import { useEffect, useRef, useState } from "react";
import type { Engine, Session, Task } from "./engine";
import { Icon } from "./Icon";
import { hasWindows } from "./WindowsTasks";
import { Dictation } from "./Dictation";
import type { Draft } from "./Control";
import "./voice.css";

type Props = {
  engine: Engine;
  session: Session;
  close: () => void;
  stop: () => void;
  run: (task: Task, value: string) => void;
  review: (draft: Draft) => void;
};
export function Voice(props: Props) {
  return hasWindows ? (
    <Dictation close={props.close} stop={props.stop} review={props.review} />
  ) : (
    <Rehearse {...props} />
  );
}
// No microphone, target ticket or native commands on the web or Android.
function Rehearse({ session, engine, close, stop, run }: Props) {
  const [line, caption] = useState("");
  const [point, aim] = useState("");
  const [status, say] = useState("Text rehearsal · microphone off");
  const [pending, ask] = useState<{ task: Task; value: string } | null>(null);
  const root = useRef<HTMLElement>(null);
  const active = ["running", "review"].includes(session.status);
  useEffect(() => {
    const clear = () => {
      ask(null);
      aim("");
      caption("");
      say("Draft cleared.");
    };
    const outside = (e: PointerEvent) => {
      if (!root.current?.contains(e.target as Node)) clear();
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape") clear();
    };
    window.addEventListener("blur", clear);
    window.addEventListener("pointerdown", outside, true);
    window.addEventListener("keydown", esc);
    return () => {
      window.removeEventListener("blur", clear);
      window.removeEventListener("pointerdown", outside, true);
      window.removeEventListener("keydown", esc);
    };
  }, []);
  function check(text: string, target: string) {
    const d = engine.voice(text, target, 0);
    caption(text);
    ask(null);
    aim("");
    if (d.kind === "stop") {
      stop();
      say("Stopped.");
      return;
    }
    if (d.kind === "sandbox") {
      const task = engine.tasks.find((t) => t.id === d.id);
      if (task) {
        ask({ task, value: d.value ?? task.sample });
        say("Check your sandbox task.");
        return;
      }
    }
    say("No matching sandbox command.");
  }
  return (
    <section className="voice" ref={root} aria-label="Voice commands">
      <div className="voiceMain">
        <div className="voiceRow">
          <span className="voiceKicker">VOICE · REHEARSAL</span>
          <span role="status">{status}</span>
        </div>
        <div className="voiceBar">
          <span className="voiceOrb">
            <Icon name="mic" size={22} />
          </span>
          <input
            aria-label="Voice transcript"
            value={line}
            maxLength={300}
            placeholder="Type “Save an article”"
            onChange={(e) => {
              caption(e.target.value);
              ask(null);
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !active) check(line, point);
            }}
          />
          <button
            type="button"
            disabled={active || !line.trim()}
            onClick={() => check(line, point)}
          >
            Check
          </button>
        </div>
        {pending && (
          <div className="voiceReview">
            <span>
              {pending.task.title} · {pending.value}
            </span>
            <button type="button" onClick={() => ask(null)}>
              Discard
            </button>
            <button
              type="button"
              disabled={active}
              className="primary"
              onClick={() => {
                ask(null);
                say("Started in sandbox.");
                run(pending.task, pending.value);
              }}
            >
              Confirm sandbox task
            </button>
          </div>
        )}
        <div className="voiceRow points">
          <span>Point to</span>
          {(
            [
              ["clip", "Kyoto article"],
              ["note", "Packing list"],
              ["search", "Kyoto search"],
              ["scroll", "Travel guide"],
            ] as const
          ).map(([id, title]) => (
            <button
              type="button"
              key={id}
              disabled={active}
              aria-pressed={point === id}
              onClick={() => {
                ask(null);
                caption("");
                aim(point === id ? "" : id);
              }}
            >
              {title}
            </button>
          ))}
        </div>
        <p>
          {point
            ? "Type “Run this” for your next command."
            : "Try a command or select a target and type “Run this”. Live speech requires the Windows build."}
        </p>
      </div>
      <div className="voiceOptions">
        <div className="voiceRow">
          <h2>Try a command</h2>
          <button type="button" aria-label="Close voice" onClick={close}>
            <Icon name="close" />
          </button>
        </div>
        <div className="voiceSamples">
          {["Save an article", "Write a note", "Read further"].map((text) => (
            <button type="button" key={text} disabled={active} onClick={() => check(text, "")}>
              {text}
              <Icon name="arrow" />
            </button>
          ))}
        </div>
      </div>
    </section>
  );
}
