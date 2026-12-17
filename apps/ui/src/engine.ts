export type App = "Notes" | "Files" | "Mail" | "Browser" | "Settings";
export type Task = {
  id: string;
  title: string;
  prompt: string;
  app: App;
  field: string;
  sample: string;
};
export type Desktop = {
  app: App;
  revision: number;
  ready: boolean;
  note: string;
  saved: boolean;
  file: string;
  renamed: string;
  archived: boolean;
  deleted: boolean;
  body: string;
  sent: boolean;
  dark: boolean;
  query: string;
  searched: boolean;
  copied: boolean;
  scroll: number;
  marker: string;
  message: string;
};
export type Review = { ticket: number; effect: string; edit: string | null };
export type Session = {
  status:
    | "idle"
    | "running"
    | "review"
    | "paused"
    | "limit"
    | "blocked"
    | "denied"
    | "error"
    | "done";
  desk: Desktop;
  task: string;
  session: number;
  epoch: number;
  step: number;
  total: number;
  review: Review | null;
  cue: string;
  label: string;
  reason: string;
  usage: { spent: number[]; caps: number[]; tokens: number };
  audit: { seq: number; ms: number; kind: string; text: string; session: number }[];
};
export type Action =
  | { op: "start"; id: string; input: string; day: number; month: number }
  | { op: "select"; id: string }
  | { op: "tick"; epoch: number }
  | { op: "resume" | "stop" | "reset" | "clear" }
  | { op: "approve" | "deny"; ticket: number }
  | { op: "edit"; ticket: number; value: string }
  | { op: "limits"; caps: number[] };
export type VoiceDecision =
  | { kind: "unknown" | "blocked" | "stop" }
  | { kind: "windows"; proposal: string }
  | { kind: "sandbox"; id: string; value: string | null; confirm: boolean };
export type Dispatch = (action: Action) => void;

export async function connect(bytes: Uint8Array<ArrayBuffer>) {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const api = instance.exports as {
    memory: WebAssembly.Memory;
    input_ptr: () => number;
    output_ptr: () => number;
    run: (n: number) => number;
  };
  const encoder = new TextEncoder(),
    decoder = new TextDecoder();
  function call<T>(data: object): T {
    const input = encoder.encode(JSON.stringify(data));
    if (input.length > 65536) throw Error("Request too large");
    const ptr = api.input_ptr();
    new Uint8Array(api.memory.buffer, ptr, input.length).set(input);
    const len = api.run(input.length);
    if (!len) throw Error("Invalid sandbox request");
    return JSON.parse(decoder.decode(new Uint8Array(api.memory.buffer, api.output_ptr(), len)));
  }
  return {
    tasks: call<Task[]>({ op: "catalog" }),
    voice: (text: string, point: string, confidence: number) =>
      call<VoiceDecision>({ op: "voice", text, point, confidence }),
    suggest: (text: string) => call<{ id: string | null }>({ op: "suggest", text }).id,
    run: (action: Action) => call<Session>(action),
  };
}
export type Engine = Awaited<ReturnType<typeof connect>>;
