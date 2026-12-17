import { useState, useEffect, useRef } from "react";
import { Picker, denyKey, discardPick, type Draft, type Picked } from "./Control";
import { Listener, type Route, type Caption } from "./speech";
import { Icon } from "./Icon";
import { changeSpend, getSpend, loadPrefs } from "./Providers";

const routes = {
  local: "Windows · offline",
  whisper: "Whisper · local",
  stream: "Vosk · realtime",
  openai: "OpenAI Realtime",
  gemini: "Gemini Live",
};
function localVoices() {
  return window.speechSynthesis?.getVoices().filter((v) => v.localService) ?? [];
}
function isStop(text: string) {
  return /^(stop|cancel|रुको|बंद करो)[.!?।]*$/iu.test(text.trim());
}
export function Dictation({
  close,
  stop,
  review,
}: {
  close: () => void;
  stop: () => void;
  review: (draft: Draft) => void;
}) {
  const [engine, route] = useState<Route>("local");
  const [model, choose] = useState("");
  const [rate, price] = useState("");
  const [cost, total] = useState(0);
  const [allow, agree] = useState(false);
  const [idle, cutoff] = useState(10);
  const [speaker, select] = useState("");
  const [voices, list] = useState(localVoices);
  const [mode, listen] = useState<"hold" | "free" | "off">("off");
  const [line, edit] = useState("");
  const [partial, preview] = useState("");
  const [info, say] = useState("Ready · microphone off");
  const [audio, playing] = useState(false);
  const [meter, level] = useState(0);
  const [target, pick] = useState<Picked>();
  const [guide, setGuide] = useState(true);
  const [language, lang] = useState("en");
  const active = useRef<Listener | null>(null);
  const talking = useRef<SpeechSynthesisUtterance | null>(null);
  const panel = useRef<HTMLElement>(null);
  const transferred = useRef(false);
  const currentTarget = useRef(target);
  const usedPoint = useRef(false);
  currentTarget.current = target;
  const busy = mode !== "off";
  const cloud = engine === "gemini" || engine === "openai";
  const ready =
    engine === "local" ||
    (allow && (!cloud || (model.trim() && Number.isFinite(+rate) && +rate > 0)));
  const quiet = () => {
    if (talking.current) {
      talking.current = null;
      window.speechSynthesis?.cancel();
    }
    playing(false);
  };
  function stopMic(message: string) {
    active.current?.stop(message);
    active.current = null;
    listen("off");
    quiet();
    preview("");
    say(message);
  }
  function clear(message: string) {
    stopMic(message);
    edit("");
    pick(undefined);
    discardPick();
  }
  const interrupt = useRef(clear);
  interrupt.current = clear;
  const halt = useRef(stopMic);
  halt.current = stopMic;
  useEffect(() => {
    const update = () => list(localVoices());
    const blur = () => {
      if (active.current || talking.current) interrupt.current("Voice off · focus changed.");
    };
    const hide = () => {
      if (document.hidden) blur();
    };
    const outside = (e: PointerEvent) => {
      if (!panel.current?.contains(e.target as Node))
        interrupt.current("Voice off · you took control.");
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape") interrupt.current("Stopped.");
    };
    window.speechSynthesis?.addEventListener("voiceschanged", update);
    window.addEventListener("keydown", esc);
    window.addEventListener("blur", blur);
    window.addEventListener("pagehide", blur);
    window.addEventListener("pointerdown", outside, true);
    document.addEventListener("visibilitychange", hide);
    return () => {
      window.speechSynthesis?.removeEventListener("voiceschanged", update);
      window.removeEventListener("keydown", esc);
      window.removeEventListener("blur", blur);
      window.removeEventListener("pagehide", blur);
      window.removeEventListener("pointerdown", outside, true);
      document.removeEventListener("visibilitychange", hide);
      halt.current("");
      if (!transferred.current && currentTarget.current) discardPick();
    };
  }, []);
  function finish(result: Caption) {
    const text = result.text.trim();
    preview("");
    if (isStop(text)) {
      clear("Stopped by voice.");
      stop();
      return;
    }
    if (!text) {
      say("No command heard.");
      return;
    }
    edit(text);
    say("Edit the final caption before continuing.");
    if (/^show me|^guide me|^what is|^how (do|can|to)/i.test(text)) setGuide(true);
    const selected = voices.find((v) => v.voiceURI === speaker && v.localService);
    if (!selected) return;
    quiet();
    const u = new SpeechSynthesisUtterance(
      language === "hi" ? "अपना अनुरोध जाँचें।" : "Review your request.",
    );
    u.lang = selected.lang;
    u.voice = selected;
    talking.current = u;
    playing(true);
    u.onend = u.onerror = () => {
      if (talking.current === u) {
        talking.current = null;
        playing(false);
      }
    };
    window.speechSynthesis.speak(u);
  }
  function start(free: boolean) {
    if (active.current || !ready) return;
    quiet();
    edit("");
    preview("");
    if (cloud) {
      const spending = getSpend();
      const reserve = (Number(rate) * 15) / 60;
      if (
        loadPrefs().caps.some((c, i) => c && (spending.totals[i] ?? 0) + reserve > Number(c))
      ) {
        say("Audio estimate exceeds a spending limit.");
        return;
      }
    }
    const worker = new Listener(
      engine,
      free,
      idle,
      {
        status: say,
        meter: level,
        partial: preview,
        final: finish,
        billed: (n) => {
          const usd = (n / 16000 / 60) * Number(rate);
          const spending = getSpend();
          if (loadPrefs().caps.some((c, i) => c && (spending.totals[i] ?? 0) + usd > Number(c)))
            throw "Audio spending limit reached.";
          total((v) => v + usd);
          changeSpend(usd);
        },
        onset: () => {
          if (currentTarget.current && usedPoint.current) {
            pick(undefined);
            discardPick();
          }
          usedPoint.current = !!currentTarget.current;
          quiet();
          edit("");
          preview("");
        },
        closed: (reason) => {
          active.current = null;
          listen("off");
          preview("");
          if (reason) {
            quiet();
            say(reason);
          }
        },
      },
      model.trim(),
      allow,
    );
    active.current = worker;
    listen(free ? "free" : "hold");
    void worker.start();
  }
  const hold = (key: string) => key === " " || key === "Enter";
  const release = () => {
    if (mode === "hold") void active.current?.finish();
  };
  function transfer() {
    if (!line.trim() || partial || isStop(line)) return;
    stopMic("Review in Windows tasks.");
    transferred.current = true;
    review({ goal: line.trim(), target, guide });
  }
  return (
    <section className="voice" aria-label="Voice commands" ref={panel}>
      <div className="voiceMain">
        <div className="voiceRow">
          <span className="voiceKicker">
            {busy ? "MIC ON" : "DICTATION"} · {routes[engine]}
          </span>
          <span role="status">{info}</span>
        </div>
        <div className="voiceBar">
          <span className="voiceOrb" data-live={busy}>
            <Icon name="mic" size={22} />
          </span>
          <input
            aria-label="Voice transcript"
            maxLength={500}
            value={partial || line}
            readOnly={!!partial || mode === "hold"}
            placeholder={busy ? "Listening…" : "Say or type a request"}
            onFocus={() => {
              if (mode === "free") stopMic("Edit your request.");
            }}
            onChange={(e) => edit(e.target.value)}
          />
          {busy && <meter aria-label="Microphone level" value={meter} min={0} max={1} />}
          <button
            type="button"
            className="primary hold"
            disabled={!ready || mode === "free"}
            aria-pressed={mode === "hold"}
            onPointerDown={(e) => {
              if (e.button === 0) {
                e.currentTarget.setPointerCapture(e.pointerId);
                start(false);
              }
            }}
            onPointerUp={release}
            onPointerCancel={() => stopMic("Talk cancelled.")}
            onBlur={() => {
              if (mode === "hold") stopMic("Talk cancelled.");
            }}
            onContextMenu={(e) => e.preventDefault()}
            onKeyDown={(e) => {
              if (hold(e.key)) {
                e.preventDefault();
                if (!e.repeat) start(false);
              }
            }}
            onKeyUp={(e) => {
              if (hold(e.key)) release();
            }}
          >
            {mode === "hold" ? "Release to finish" : "Hold to talk"}
          </button>
          <button
            type="button"
            disabled={!ready || mode === "hold"}
            aria-pressed={mode === "free"}
            onClick={() => (mode === "free" ? stopMic("Microphone off.") : start(true))}
          >
            {mode === "free" ? "Mic off" : "Hands-free"}
          </button>
          {(busy || audio) && (
            <button type="button" className="voiceStop" onClick={() => clear("Stopped.")}>
              Stop
            </button>
          )}
        </div>
        <div className="modeChoice">
          <button type="button" aria-pressed={guide} onClick={() => setGuide(true)}>
            Guide
          </button>
          <button type="button" aria-pressed={!guide} onClick={() => setGuide(false)}>
            Do
          </button>
          <button
            type="button"
            className="primary"
            disabled={!line.trim() || !!partial || isStop(line) || mode === "hold"}
            onClick={transfer}
          >
            Review request
          </button>
        </div>
        <fieldset disabled={busy} className="aimVoice">
          <Picker
            pointOnly
            target={target}
            exclusions={localStorage.getItem(denyKey) ?? ""}
            onPick={(v) => {
              usedPoint.current = false;
              pick(v);
              edit("");
            }}
          />
        </fieldset>
        <p>
          Try “Show me how to turn on Bluetooth”. Only a reviewed caption goes to the planner.
          Say “Stop” while listening. Voice cannot approve actions.
        </p>
      </div>
      <div className="voiceOptions">
        <div className="voiceRow">
          <h2>Speech settings</h2>
          <button type="button" aria-label="Close voice" onClick={close}>
            <Icon name="close" />
          </button>
        </div>
        <fieldset disabled={busy}>
          <label>
            Recognition
            <select
              value={engine}
              onChange={(e) => {
                route(e.target.value as Route);
                agree(false);
                choose("");
                price("");
                lang("en");
                quiet();
                say("Microphone off.");
              }}
            >
              {Object.entries(routes).map(([id, name]) => (
                <option key={id} value={id}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <label>
            Idle cutoff
            <select value={idle} onChange={(e) => cutoff(+e.target.value)}>
              {[5, 10, 20, 30].map((n) => (
                <option key={n} value={n}>
                  {n} seconds
                </option>
              ))}
            </select>
          </label>
          <label>
            Spoken replies
            <select
              value={speaker}
              onChange={(e) => {
                quiet();
                select(e.target.value);
              }}
            >
              <option value="">Captions only</option>
              {voices.map((v) => (
                <option value={v.voiceURI} key={v.voiceURI}>
                  {v.name} · {v.lang}
                </option>
              ))}
            </select>
          </label>
          <label>
            Reply language
            <select value={language} onChange={(e) => lang(e.target.value)}>
              <option value="en">English</option>
              <option value="hi">हिन्दी · Hindi</option>
            </select>
          </label>
          {cloud && (
            <>
              <label>
                Realtime model ID
                <input
                  value={model}
                  onChange={(e) => {
                    choose(e.target.value);
                    agree(false);
                  }}
                />
              </label>
              <label>
                Est. USD / audio min
                <input
                  type="number"
                  min="0.000001"
                  step="any"
                  value={rate}
                  onChange={(e) => {
                    price(e.target.value);
                    agree(false);
                  }}
                />
              </label>
            </>
          )}
          {engine !== "local" && (
            <label className="allowAudio">
              <input
                type="checkbox"
                checked={allow}
                onChange={(e) => agree(e.target.checked)}
              />
              {cloud
                ? "Send speech to " +
                  routes[engine] +
                  " with my API key saved in Models. Output and token charges may be extra."
                : "Send speech to my " +
                  (engine === "whisper"
                    ? "Whisper server at 127.0.0.1:2701."
                    : "Vosk server at 127.0.0.1:2700.")}
            </label>
          )}
        </fieldset>
        {(cloud || cost > 0) && (
          <p aria-live="polite">Audio estimate · ${cost.toFixed(5)} USD this panel</p>
        )}
      </div>
    </section>
  );
}
