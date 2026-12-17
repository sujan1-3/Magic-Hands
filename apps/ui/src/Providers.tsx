import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { Icon } from "./Icon";
import {
  alerts,
  blank,
  defaultEndpoint,
  estimate,
  flags,
  initial,
  labels,
  ledger,
  numbers,
  planRestricted,
  profileId,
  Requests,
  reservation,
  restrict,
  type Choice,
  type Connection,
  type Model,
  type Preferences,
  type Profile,
  type Provider,
  type Reply,
  type Role,
  type Spend,
} from "./routing";

const ids = Object.keys(labels) as Provider[];
const roles: Role[] = ["planner", "actor", "monitor"];
const requests = new Requests();
const prefKey = "mh.m2.preferences";
const spendKey = "mh.m2.usage";
function read<T>(key: string): T | undefined {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null") ?? undefined;
  } catch {
    return undefined;
  }
}
export function loadPrefs(): Preferences {
  return (
    read<Preferences>(prefKey) ?? {
      bindings: {},
      profiles: {},
      updated: {},
      caps: ["", "", ""],
    }
  );
}
export function getSpend(): Spend {
  const spent = ledger(read<Spend>(spendKey));
  spent.totals[0] = Number(sessionStorage.getItem(spendKey) ?? 0);
  return spent;
}
export function changeSpend(delta: number) {
  const spent = getSpend();
  spent.totals = spent.totals.map((x) => Math.max(0, x + delta));
  localStorage.setItem(spendKey, JSON.stringify(spent));
  sessionStorage.setItem(spendKey, String(spent.totals[0]));
  return spent;
}
const route = (c: Choice) => ({ provider: c.provider, endpoint: c.endpoint });
function Receipt({ answer, price }: { answer: Reply; price: string }) {
  return (
    <p className="receipt">
      {answer.input ?? "?"} tokens in · {answer.output ?? "?"} out · {price}
    </p>
  );
}
function Offline({ load }: { load: (s: string) => void }) {
  return (
    <section className="offlineInfo">
      <div className="kicker">OFFLINE PREVIEW</div>
      <h3>Run a sample model reply</h3>
      <p>
        Provider requests and credential storage are disabled in this preview. Load a sample
        action script to see how the sandbox checks a model response.
      </p>
      <button
        type="button"
        className="primary"
        onClick={() =>
          load(
            'open app "Notes"\nwait ready 500\ntype @note "Bring tea"\nclick @save "Save note"\ndone',
          )
        }
      >
        Load sample into editor
      </button>
      <h3>Use your own model</h3>
      <p>
        Open the Windows or Android build and choose <strong>Models</strong>. Select a provider,
        save a key or connect a local endpoint, then choose <strong>Discover models</strong>.
        Review the generated script before running it.
      </p>
      <p>
        For Ollama, use a running local server and an installed text model. An Android phone’s
        loopback address refers to the phone itself.
      </p>
    </section>
  );
}
const emptyConnection: Connection = { saved: false };
function Live({
  load,
  windowsPrompt,
}: {
  load: (script: string) => void;
  windowsPrompt?: string | undefined;
}) {
  const [prefs, setPrefs] = useState(loadPrefs);
  const [role, assign] = useState<Role>("planner");
  const [c, set] = useState<Choice>(() => prefs.bindings.planner ?? initial());
  const [models, list] = useState<Model[]>([]);
  const [secret, enter] = useState("");
  const [connection, auth] = useState<Connection>(emptyConnection);
  const [prompt, ask] = useState(
    windowsPrompt ??
      "Write a note saying Bring tea and save it. Use exactly the example action lines, including done.",
  );
  const [busy, wait] = useState("");
  const [error, fail] = useState("");
  const [message, say] = useState("");
  const [reply, answer] = useState<Reply | null>(null);
  const resultPanel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (reply) resultPanel.current?.scrollIntoView({ block: "nearest" });
  }, [reply]);
  const [cost, price] = useState("");
  const [spent, meter] = useState(getSpend);
  const [blocked, block] = useState(false);
  const [enabled, allow] = useState(false);
  const plan = c.provider === "plan";
  const compatible = c.provider === "compatible";
  const profile = c.profile;
  const catalogOk = !plan || models.some((m) => m.id === c.model);
  const ready =
    catalogOk && !!c.model && (compatible || connection.saved) && (!plan || connection.granted);
  const cancel = () => {
    const seq = requests.next();
    void invoke("cancel_provider", { seq }).catch(() => {});
    wait("");
    allow(false);
  };
  function switchTo(next: Choice) {
    cancel();
    set(next);
    enter("");
    if (
      c.provider !== next.provider ||
      c.endpoint !== next.endpoint ||
      c.account !== next.account
    )
      auth(emptyConnection);
    list([]);
    fail("");
    say("");
    answer(null);
    block(false);
  }
  useEffect(() => {
    if (!isTauri()) return;
    const seq = requests.next();
    void invoke<Connection>("provider_request", {
      seq,
      selected: c.account ?? 0,
      route: { provider: c.provider, endpoint: c.endpoint },
      request: { op: "status" },
    })
      .then((a) => {
        if (requests.accepts(seq)) auth(a);
      })
      .catch(() => {});
  }, [c.provider, c.endpoint, c.account]);
  useEffect(
    () => () => {
      void invoke("cancel_provider", { seq: requests.next() }).catch(() => {});
    },
    [],
  );
  function choose(id: string, items = models) {
    const ref = items.find((m) => m.id === id),
      key = profileId({ ...c, model: id });
    const profile = restrict(c.provider, prefs.profiles[key] ?? ref?.profile ?? blank());
    set({ ...c, model: id, profile, updated: prefs.updated[key] ?? "" });
    answer(null);
    allow(false);
    fail("");
    say("");
    block(false);
  }
  function patch(p: Partial<Profile>) {
    set({ ...c, profile: restrict(c.provider, { ...profile, ...p }) });
    allow(false);
  }
  function remember() {
    if (compatible) {
      const url = new URL(c.endpoint);
      if (
        url.password ||
        url.username ||
        url.search ||
        url.hash ||
        !(
          url.protocol === "https:" ||
          (url.protocol === "http:" &&
            ["127.0.0.1", "localhost", "[::1]"].includes(url.hostname))
        )
      )
        throw Error("Use a clean HTTPS or loopback API base.");
    }
    const updated = new Date().toISOString(),
      key = profileId(c);
    const next = {
      ...prefs,
      bindings: { ...prefs.bindings, [role]: { ...c, updated } },
      profiles: { ...prefs.profiles, [key]: profile },
      updated: { ...prefs.updated, [key]: updated },
    };
    localStorage.setItem(prefKey, JSON.stringify(next));
    setPrefs(next);
    set({ ...c, updated });
  }
  async function send(op: string) {
    const seq = requests.next();
    const call = <T,>(request: object) =>
      invoke<T>("provider_request", {
        seq,
        route: route(c),
        selected: c.account ?? 0,
        request,
      });
    wait(op);
    fail("");
    say("");
    allow(false);
    answer(null);
    try {
      if (op === "bind") {
        remember();
        say("Profile and role saved on this device.");
        return;
      }
      if (op === "generate") {
        if (!ready || !enabled || blocked) return;
        remember();
        const amount = reservation(c, prefs.caps, getSpend());
        meter(changeSpend(amount));
        const result = await call<Reply>({
          op,
          role: windowsPrompt ? "windows" : role,
          model: c.model,
          prompt,
          profile,
        });
        if (!requests.accepts(seq)) return;
        const actual = plan ? null : estimate(profile, result.input, result.output);
        if (actual !== null) meter(changeSpend(actual - amount));
        price(
          plan ? "ChatGPT plan" : actual === null ? "Cost unknown" : `~$${actual.toFixed(6)}`,
        );
        answer(result);
      } else if (op === "discover") {
        const items = await call<Model[]>({ op });
        if (!requests.accepts(seq)) return;
        list(items);
        choose(items.find((m) => m.id === c.model)?.id ?? items[0]?.id ?? "", items);
        say(
          items.length
            ? `${items.length} model${items.length === 1 ? "" : "s"} found.`
            : "No eligible models found.",
        );
      } else {
        const request = op === "save" ? { op, key: secret } : { op };
        enter("");
        const state = await call<Connection>(request);
        if (!requests.accepts(seq)) return;
        auth(state);
        list([]);
        set({
          ...c,
          account: state.account,
          model: "",
          profile: restrict(c.provider, blank()),
          updated: "",
        });
        say(
          state.saved
            ? plan
              ? state.granted
                ? "Plan access granted. Discover your models."
                : "Identity only. Plan access is disabled."
              : "Key saved in the OS credential store."
            : "Credentials cleared.",
        );
      }
    } catch (e) {
      if (!requests.accepts(seq)) return;
      const msg =
        typeof e === "string" ? e : e instanceof Error ? e.message : "Operation failed.";
      if (plan && msg.includes("usage limit")) block(true);
      if (op === "signout") auth({ saved: false, accounts: connection.accounts });
      fail(msg);
    } finally {
      if (requests.accepts(seq)) wait("");
    }
  }
  return (
    <section className="live">
      <p className="modelHint">
        {windowsPrompt
          ? "Only your task and the supported Windows actions go to the planner. You will review the proposed action next."
          : "The provider receives your task and sandbox instructions. Actions stay on the virtual desktop."}
      </p>
      <div className="routeGrid">
        <label>
          Role
          <select
            disabled={!!windowsPrompt}
            value={role}
            onChange={(e) => {
              const r = e.target.value as Role;
              assign(r);
              switchTo(prefs.bindings[r] ?? c);
            }}
          >
            {roles.map((r) => (
              <option key={r} value={r}>
                {r[0]?.toUpperCase()}
                {r.slice(1)}
              </option>
            ))}
          </select>
        </label>
        <label>
          Provider
          <select
            value={c.provider}
            onChange={(e) => {
              const id = e.target.value as Provider;
              switchTo(initial(id));
            }}
          >
            {ids.map((id) => (
              <option key={id} value={id}>
                {labels[id]}
              </option>
            ))}
          </select>
        </label>
      </div>
      {compatible && (
        <label>
          API base URL
          <input
            type="url"
            autoComplete="off"
            value={c.endpoint}
            placeholder={defaultEndpoint}
            onChange={(e) => switchTo({ ...initial(), endpoint: e.target.value })}
          />
        </label>
      )}
      {plan ? (
        <div className="login">
          <label>
            ChatGPT account
            <select
              value={c.account ?? 0}
              onChange={(event) =>
                switchTo({ ...initial("plan"), account: Number(event.target.value) })
              }
            >
              <option value={0}>Add a new account</option>
              {(connection.accounts ?? (c.account ? [c.account] : [])).map((id) => (
                <option key={id} value={id}>
                  Account {id}
                </option>
              ))}
            </select>
          </label>
          <p>
            {connection.saved
              ? connection.granted
                ? "Connected to the selected ChatGPT workspace."
                : "Signed in for identity only."
              : "The system browser will ask for identity and plan access. Eligibility depends on your account and workspace."}
          </p>
          <div className="row">
            <button
              className="chat"
              type="button"
              disabled={!!busy}
              onClick={() => send("signin")}
            >
              Continue with ChatGPT
            </button>
            {connection.saved && (
              <button type="button" disabled={!!busy} onClick={() => send("signout")}>
                Sign out
              </button>
            )}
          </div>
        </div>
      ) : (
        <div className="credential">
          <label>
            API key {compatible ? "· optional" : ""}
            <input
              type="password"
              autoComplete="off"
              spellCheck={false}
              value={secret}
              onChange={(e) => enter(e.target.value)}
              placeholder={
                connection.saved
                  ? "Saved · enter to replace"
                  : "Kept in the OS credential store"
              }
            />
          </label>
          <button
            type="button"
            disabled={!!busy || !secret.trim()}
            onClick={() => send("save")}
          >
            Save key
          </button>
          {connection.saved && (
            <button type="button" disabled={!!busy} onClick={() => send("forget")}>
              Forget
            </button>
          )}
        </div>
      )}
      <div className="credential">
        <label htmlFor="selected-model">
          Model
          {plan ? (
            <select
              id="selected-model"
              value={c.model}
              disabled={!!busy}
              onChange={(e) => choose(e.target.value)}
            >
              <option value="">Choose an eligible model</option>
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ))}
            </select>
          ) : (
            <input
              id="selected-model"
              value={c.model}
              list="catalog"
              autoComplete="off"
              disabled={!!busy}
              onChange={(e) => choose(e.target.value)}
              placeholder="Discover or enter model ID"
            />
          )}
        </label>
        <datalist id="catalog">
          {models.map((m) => (
            <option key={m.id} value={m.id}>
              {m.name}
            </option>
          ))}
        </datalist>
        <button
          type="button"
          disabled={!!busy || !!secret || (plan && !connection.granted)}
          onClick={() => send("discover")}
        >
          Discover models
        </button>
      </div>
      <details>
        <summary>Capabilities & estimated costs</summary>
        <p>
          Text-only planning. Media and tools describe model support for future modes. Prices
          are user estimates. Last saved{" "}
          {c.updated ? new Date(c.updated).toLocaleString() : "never"}.
        </p>
        <fieldset disabled={!!busy}>
          <div className="checks">
            {(Object.keys(flags) as (keyof typeof flags)[]).map((k) => (
              <label className="tick" key={k}>
                <input
                  type="checkbox"
                  disabled={plan && planRestricted.has(k)}
                  checked={profile[k]}
                  onChange={(e) => patch({ [k]: e.target.checked })}
                />
                {flags[k]}
              </label>
            ))}
          </div>
          <div className="metrics">
            {(Object.keys(numbers) as (keyof typeof numbers)[]).map((k) => (
              <label key={k}>
                {numbers[k]}
                <input
                  type="number"
                  min={0}
                  step={k.startsWith("cost") ? "any" : 1}
                  disabled={plan && k.startsWith("cost")}
                  placeholder="Unknown"
                  value={profile[k] ?? ""}
                  onChange={(e) =>
                    patch({
                      [k]: e.target.value === "" ? null : Math.max(0, Number(e.target.value)),
                    })
                  }
                />
              </label>
            ))}
          </div>
          <p>
            Optional estimated USD caps. These use your prices and full context size plus 1,024
            output tokens. Cancelled or failed requests retain their reservation. The ChatGPT
            plan uses separate limits.
          </p>
          <div className="metrics">
            {["Session", "Daily", "Monthly"].map((label, i) => (
              <label key={label}>
                {label} USD
                <input
                  type="number"
                  min="0"
                  step="any"
                  placeholder="No cap"
                  value={prefs.caps[i]}
                  onChange={(e) => {
                    allow(false);
                    setPrefs({
                      ...prefs,
                      caps: prefs.caps.map((v, j) => (i === j ? e.target.value : v)),
                    });
                  }}
                />
                <small>${spent.totals[i]?.toFixed(5)} recorded</small>
              </label>
            ))}
          </div>
          <div className="row">
            <button type="button" onClick={() => send("bind")} disabled={!c.model}>
              Save profile for {role}
            </button>
            {prefs.bindings[role] && (
              <button
                type="button"
                onClick={() => {
                  const bindings = { ...prefs.bindings };
                  delete bindings[role];
                  const next = { ...prefs, bindings };
                  localStorage.setItem(prefKey, JSON.stringify(next));
                  setPrefs(next);
                  switchTo(initial());
                  say("Role reset. Credentials and cost history are unchanged.");
                }}
              >
                Reset {role} route
              </button>
            )}
          </div>
        </fieldset>
      </details>
      <label>
        {role === "monitor"
          ? "Proposal to check"
          : role === "actor"
            ? "Task and draft to revise"
            : "What should the agent do?"}
        <textarea
          rows={3}
          value={prompt}
          maxLength={2000}
          disabled={!!busy}
          onChange={(e) => {
            ask(e.target.value);
            answer(null);
            allow(false);
          }}
        />
      </label>
      <label className="tick">
        <input
          type="checkbox"
          checked={enabled}
          disabled={!!busy || !ready}
          onChange={(e) => allow(e.target.checked)}
        />
        Send this text to {compatible ? c.endpoint : labels[c.provider]}{" "}
        {plan && c.account ? `· Account ${c.account} ` : ""}
        {c.model && `· ${c.model}`}.{" "}
        {plan ? "Uses plan allowance." : "Provider charges may apply."}
      </label>
      <div className="row">
        <button
          type="button"
          className="primary"
          onClick={() => send("generate")}
          disabled={!enabled || !!busy || !ready || !!secret || blocked || !prompt.trim()}
        >
          {role === "monitor" ? "Check proposal" : "Generate plan"}
        </button>
        {busy && (
          <button type="button" onClick={cancel}>
            Cancel request
          </button>
        )}
      </div>
      <div role="status" className="feedback">
        {busy ? (busy === "signin" ? "Waiting for browser sign-in…" : "Working…") : message}{" "}
        {alerts(spent.totals, prefs.caps)}
      </div>
      {error && (
        <div role="alert" className="modelError">
          {error}
          {plan && (
            <button type="button" onClick={() => switchTo(initial("openai"))}>
              Choose OpenAI API instead
            </button>
          )}
        </div>
      )}
      {reply && (
        <div className="result" ref={resultPanel}>
          <h3>{role === "monitor" ? "Advisory decision" : "Review the proposed steps"}</h3>
          <pre>{reply.script}</pre>
          <Receipt answer={reply} price={cost} />
          {role !== "monitor" && (
            <button type="button" className="primary" onClick={() => load(reply.script)}>
              {windowsPrompt ? "Review Windows action" : "Load into sandbox"}
            </button>
          )}
        </div>
      )}
    </section>
  );
}
export function Providers({
  close,
  load,
  windowsPrompt,
}: {
  close: () => void;
  load: (s: string) => void;
  windowsPrompt?: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const native =
    isTauri() &&
    ["tauri.localhost", "localhost"].includes(location.hostname) &&
    location.port === "";
  useEffect(() => {
    const el = ref.current;
    el?.showModal();
    return () => el?.close();
  }, []);
  return (
    <dialog className="models" ref={ref} onCancel={close} aria-label="Model providers">
      <div className="subhead">
        <h2>{windowsPrompt ? "Plan a Windows task" : "Model providers"}</h2>
        <button aria-label="Close models" type="button" onClick={close}>
          <Icon name="close" />
        </button>
      </div>
      {native ? <Live load={load} windowsPrompt={windowsPrompt} /> : <Offline load={load} />}
    </dialog>
  );
}
