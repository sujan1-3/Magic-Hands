export const labels = {
  compatible: "OpenAI compatible · Ollama",
  openai: "OpenAI API",
  anthropic: "Anthropic",
  gemini: "Gemini",
  openrouter: "OpenRouter",
  plan: "ChatGPT plan",
};
export type Provider = keyof typeof labels;
export type Role = "planner" | "actor" | "monitor";
export const flags = {
  vision: "Image input",
  tools: "Tool calls",
  parallelTools: "Parallel tools",
  audioIn: "Realtime audio",
  audioOut: "Audio output",
  video: "Video frames",
  computer: "Native computer use",
  system: "System role",
  sampling: "Sampling",
};
export const numbers = {
  context: "Context tokens",
  maxImages: "Maximum images",
  costIn: "Input USD / 1M",
  costOut: "Output USD / 1M",
};
type NumberKey = keyof typeof numbers;
export type Profile = Record<keyof typeof flags, boolean> & Record<NumberKey, number | null>;
export type Model = { id: string; name: string; profile: Profile };
export type Choice = {
  account?: number;
  provider: Provider;
  endpoint: string;
  model: string;
  profile: Profile;
  updated: string;
};
export type Reply = { script: string; input: number | null; output: number | null };
export type Connection = {
  account?: number;
  accounts?: number[];
  saved: boolean;
  granted?: boolean;
  expires?: number;
};
export type Preferences = {
  bindings: Partial<Record<Role, Choice>>;
  profiles: Record<string, Profile>;
  updated: Record<string, string>;
  caps: string[];
};
export function blank(): Profile {
  return {
    vision: false,
    tools: false,
    parallelTools: false,
    audioIn: false,
    audioOut: false,
    video: false,
    computer: false,
    system: true,
    sampling: false,
    context: null,
    maxImages: null,
    costIn: null,
    costOut: null,
  };
}
export const planRestricted = new Set([
  "audioIn",
  "audioOut",
  "video",
  "computer",
  "system",
  "sampling",
]);
export function restrict(provider: Provider, profile: Profile): Profile {
  if (provider !== "plan") return profile;
  return {
    ...profile,
    system: false,
    audioIn: false,
    audioOut: false,
    video: false,
    computer: false,
    sampling: false,
    costIn: null,
    costOut: null,
  };
}
export const defaultEndpoint = "http://127.0.0.1:11434/v1";
export function initial(provider: Provider = "compatible"): Choice {
  return {
    provider,
    endpoint: provider === "compatible" ? defaultEndpoint : "",
    model: "",
    profile: restrict(provider, blank()),
    updated: "",
  };
}
export function profileId(c: Choice) {
  return JSON.stringify([c.provider, c.endpoint, c.model, c.account ?? 0]);
}
export function estimate(profile: Profile, input: number | null, output: number | null) {
  if (input === null || output === null || profile.costIn === null || profile.costOut === null)
    return null;
  return (input * profile.costIn + output * profile.costOut) / 1e6;
}
export type Spend = { day: string; month: string; totals: number[] };
export function ledger(old?: Spend, now = new Date()): Spend {
  const month = now.getFullYear() + "-" + now.getMonth(),
    day = month + "-" + now.getDate();
  return {
    day,
    month,
    totals: [
      old?.totals[0] ?? 0,
      old?.day === day ? (old.totals[1] ?? 0) : 0,
      old?.month === month ? (old.totals[2] ?? 0) : 0,
    ],
  };
}
export function reservation(c: Choice, caps: string[], spend: Spend) {
  if (c.provider === "plan") return 0;
  // Reserve the full configured context plus the output cap. No silent assumption of free usage.
  const max = c.profile.context;
  const cost = max ? estimate(c.profile, max, 1024) : null;
  for (const [i, cap] of caps.entries()) {
    if (!cap) continue;
    if (
      cost === null ||
      !Number.isFinite(cost) ||
      cost < 0 ||
      !Number.isFinite(Number(cap)) ||
      Number(cap) <= 0
    )
      throw Error("Set the context and both prices before using a USD limit.");
    if ((spend.totals[i] ?? 0) + cost > Number(cap))
      throw Error("Estimated request would exceed a USD limit. No request sent.");
  }
  return cost ?? 0;
}
export function alerts(totals: number[], caps: string[]) {
  return caps
    .flatMap((c, i) => {
      if (!c) return [];
      const pct = ((totals[i] ?? 0) / Number(c)) * 100;
      const threshold = [100, 80, 50].find((t) => pct >= t);
      return threshold ? [`${["Session", "Daily", "Monthly"][i]} at ${threshold}%`] : [];
    })
    .join(" · ");
}
export class Requests {
  private seq = Date.now() * 1000;
  next() {
    return ++this.seq;
  }
  accepts(n: number) {
    return this.seq === n;
  }
}
