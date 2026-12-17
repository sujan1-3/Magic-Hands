import { invoke } from "@tauri-apps/api/core";

export type Route = "local" | "stream" | "whisper" | "openai" | "gemini";
export type Caption = { text: string; confidence: number };
type Feedback = {
  status: (value: string) => void;
  meter: (value: number) => void;
  onset: () => void;
  partial: (value: string) => void;
  final: (value: Caption) => void;
  closed: (reason: string) => void;
  billed: (samples: number) => void;
};
const rate = 16000;
const maxSamples = rate * 14;

// Require two consecutive voiced frames. Keep a short lead-in so we retain
// initial consonants without streaming idle-room audio to a service.
export class Gate {
  private lead: Int16Array[] = [];
  private voiced = 0;
  private quiet = 0;
  private total = 0;
  private floor = 0.003;
  active = false;
  push(pcm: Int16Array) {
    let power = 0;
    for (const n of pcm) power += (n / 32768) ** 2;
    const rms = Math.sqrt(power / pcm.length);
    const loud = rms > Math.max(0.012, Math.min(0.055, this.floor * 3.5));
    const level = Math.min(1, rms * 11);
    const first = !this.active;
    if (!this.active) {
      if (!loud) this.floor = 0.92 * this.floor + 0.08 * rms;
      this.lead.push(pcm);
      if (this.lead.length > 5) this.lead.shift();
      this.voiced = loud ? this.voiced + 1 : 0;
      if (this.voiced < 2)
        return { level, first: false, frames: [], done: false, limit: false };
      this.active = true;
    }
    this.quiet = loud ? 0 : this.quiet + pcm.length;
    const frames = first ? this.lead : [pcm];
    this.lead = [];
    for (const frame of frames) this.total += frame.length;
    return {
      level,
      first,
      frames,
      done: this.quiet >= rate * 0.7,
      limit: this.total >= maxSamples,
    };
  }
}

export class Listener {
  private route: Route;
  private handsFree: boolean;
  private seconds: number;
  private ui: Feedback;
  private gate = new Gate();
  private stream?: MediaStream;
  private context?: AudioContext;
  private node?: AudioWorkletNode;
  private timer?: ReturnType<typeof setTimeout>;
  private hardLimit?: ReturnType<typeof setTimeout>;
  private running = true;
  private processing = false;
  private sequence = Promise.resolve();
  private first = true;
  private turn = "";
  private samples: number[] = [];
  private config: { engine: Route; model: string; consent: boolean };
  constructor(
    route: Route,
    handsFree: boolean,
    seconds: number,
    ui: Feedback,
    model: string,
    consent: boolean,
  ) {
    this.route = route;
    this.config = { engine: route, model, consent };
    this.handsFree = handsFree;
    this.seconds = seconds;
    this.ui = ui;
  }
  async start() {
    this.ui.status("Requesting microphone…");
    this.timer = setTimeout(() => this.stop("Microphone request timed out."), 15000);
    try {
      if (!navigator.mediaDevices?.getUserMedia)
        throw "Microphone capture is unavailable here.";
      const stream = await navigator.mediaDevices.getUserMedia({
        audio: { echoCancellation: true, noiseSuppression: true, channelCount: 1 },
        video: false,
      });
      if (!this.running) {
        for (const t of stream.getTracks()) t.stop();
        return;
      }
      this.stream = stream;
      for (const t of stream.getAudioTracks()) {
        t.onended = () => this.stop("Microphone disconnected.");
        t.onmute = () => this.stop("Microphone muted.");
      }
      const context = new AudioContext({ sampleRate: rate });
      this.context = context;
      await context.resume();
      if (!this.running) return;
      await context.audioWorklet.addModule("/voice-pcm.js");
      if (!this.running) return;
      if (context.sampleRate !== rate) throw "Microphone format unsupported.";
      const node = new AudioWorkletNode(context, "voice-pcm", { numberOfOutputs: 0 });
      this.node = node;
      node.onprocessorerror = () => this.stop("Audio capture stopped.");
      node.port.onmessage = (event: MessageEvent<Int16Array>) => this.accept(event.data);
      context.createMediaStreamSource(stream).connect(node);
      this.ui.status(this.handsFree ? "Listening hands-free" : "Listening · release to finish");
      this.arm();
    } catch (e) {
      this.stop(
        e instanceof DOMException && e.name === "NotAllowedError"
          ? "Microphone access denied. Try typing instead."
          : typeof e === "string"
            ? e
            : "Cannot start microphone. Check Windows audio permissions.",
      );
    }
  }
  private arm() {
    clearTimeout(this.timer);
    this.timer = setTimeout(
      () => this.stop("Microphone off after silence."),
      1000 * this.seconds,
    );
  }
  private accept(pcm: Int16Array) {
    if (!this.running || this.processing) return;
    const part = this.gate.push(pcm);
    this.ui.meter(part.level);
    if (part.limit) {
      this.stop("Command too long. Try a shorter phrase.");
      return;
    }
    if (part.first) {
      this.ui.onset();
      this.turn = crypto.randomUUID();
      this.ui.status("Hearing speech…");
      this.hardLimit = setTimeout(() => this.stop("Voice turn timed out."), 20000);
    }
    if (!part.frames.length) return;
    if (part.level > 0.13) this.arm();
    for (const frame of part.frames) {
      for (const n of frame) this.samples.push(n);
    }
    if (this.route !== "local" && this.samples.length >= 3072) this.enqueue();
    if (this.handsFree && part.done) this.finish();
  }
  private enqueue() {
    const pcm = this.samples;
    this.samples = [];
    if (!pcm.length) return;
    const first = this.first;
    this.first = false;
    this.sequence = this.sequence
      .then(async () => {
        if (!this.running) return;
        if (this.route === "gemini" || this.route === "openai") this.ui.billed(pcm.length);
        const result = await invoke<Caption>("speech_stream", {
          id: this.turn,
          first,
          pcm,
          config: this.config,
        });
        if (this.running && result.text) this.ui.partial(result.text);
      })
      .catch((err: unknown) => this.problem(err));
  }
  private problem(err: unknown) {
    this.stop(typeof err === "string" ? err : "Speech recognition failed. Try again.");
  }
  async finish() {
    if (!this.running || this.processing) return;
    if (!this.gate.active) {
      this.stop("No speech detected. Try again.");
      return;
    }
    this.processing = true;
    // A slow decoder must not extend live capture past the silence cutoff.
    if (!this.handsFree) clearTimeout(this.timer);
    this.ui.meter(0);
    this.ui.status("Recognizing…");
    if (!this.handsFree) this.releaseMic();
    try {
      let result: Caption;
      if (this.route !== "local") {
        this.enqueue();
        await this.sequence;
        if (!this.running) return;
        result = await invoke<Caption>("speech_stream", {
          id: this.turn,
          config: this.config,
          first: false,
          pcm: [],
        });
      } else {
        result = await invoke<Caption>("speech_local", { pcm: this.samples });
      }
      if (!this.running) return;
      clearTimeout(this.hardLimit);
      this.samples = [];
      this.turn = "";
      this.first = true;
      this.gate = new Gate();
      this.processing = false;
      if (!this.handsFree) this.stop("");
      this.ui.final(result);
    } catch (err) {
      this.problem(err);
    }
  }
  private releaseMic() {
    for (const t of this.stream?.getTracks() ?? []) {
      t.onended = null;
      t.onmute = null;
      t.stop();
    }
    this.stream = undefined;
    this.node?.port.close();
    this.node?.disconnect();
    this.node = undefined;
    void this.context?.close().catch(() => {});
    this.context = undefined;
  }
  stop(reason = "Microphone off.") {
    if (!this.running) return;
    this.running = false;
    clearTimeout(this.timer);
    clearTimeout(this.hardLimit);
    this.releaseMic();
    this.samples = [];
    this.gate = new Gate();
    if (this.route !== "local" && this.turn)
      void invoke("speech_cancel", { id: this.turn }).catch(() => {});
    this.ui.meter(0);
    this.ui.closed(reason);
  }
}
