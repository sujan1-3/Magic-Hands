import { useState } from "react";
import type { App, Desktop, Session } from "./engine";
import { appNames } from "./en";
import { Icon } from "./Icon";

function Kyoto() {
  return (
    <svg
      className="scene"
      viewBox="0 0 760 210"
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
          <stop stopColor="#f1bc9d" />
          <stop offset=".82" stopColor="#ffdfae" />
        </linearGradient>
        <linearGradient id="hill" x1="0" y1="0" x2="0" y2="1">
          <stop stopColor="#8473ad" />
          <stop offset="1" stopColor="#514477" />
        </linearGradient>
      </defs>
      <path fill="url(#sky)" d="M0 0h760v210H0z" />
      <circle cx="490" cy="78" r="47" fill="#fff2c7" />
      <path
        fill="#ffe5c5"
        d="M18 72h373l-164-4-48-6-59 6zM450 86l165-9 137 9zM128 96l105-9 181 9z"
      />
      <path
        fill="#c594a4"
        d="M0 144l150-45 42 13 98-31 102 26 37 11 65-16 24 7 93-19 149 40v80H0"
      />
      <path fill="url(#hill)" d="M60 168Q272 133 348 43h22q103 91 230 110v57H60z" />
      <path fill="#fff0dc" d="M296 87l52-44h22l56 44-50-22 16 19-36-21-26 21 5-14z" />
      <path fill="#796391" d="M0 86l120 24 106 40 69 12 65-19 45 8 93-19 96-8 166-17v103H0z" />
      <path fill="#56416d" d="M0 122q121 2 211 37l141 20 140-18 113-18 155-39v106H0z" />
      <path fill="#312746" d="M0 154l204 29 124 27H0zm318 56 157-30 88-10 197-38v78z" />
      <g transform="translate(579 18)" fill="#352746">
        <path d="M-2 38L0 0l2 38zm-4-13h12v4H-6z" />
        {[0, 1, 2, 3, 4].map((i) => (
          <g key={i} transform={`translate(0 ${37 + i * 23}) scale(${0.65 + i * 0.12} 1)`}>
            <path d="M-28 17h56v28h-56z" />
            <path fill="#ed8b61" d="M-22 21h9v7h-9zm18 0h8v7h-8zm17 0h9v7h-9z" />
            <path d="M-51 12Q-22 13 0-6q19 19 51 18l-14 7h-74z" />
          </g>
        ))}
      </g>
      <g fill="#382643">
        <path d="M0 0q95 8 127 70-17-25-78-35L0 26zm0 59q78-31 199-12Q47 37 0 90z" />
      </g>
      {[
        [4, 12, 39],
        [42, 14, 24],
        [57, 10, 22],
        [85, 32, 23],
        [98, 9, 22],
        [114, 35, 17],
        [135, 53, 15],
        [155, 43, 14],
        [179, 45, 10],
        [14, 62, 32],
        [37, 56, 21],
        [69, 42, 18],
        [87, 61, 11],
        [123, 21, 11],
        [197, 48, 8],
        [717, 184, 43],
        [751, 156, 30],
        [687, 193, 34],
        [654, 206, 21],
      ].map(([x = 0, y = 0, r = 0]) => (
        <g key={x} transform={`translate(${x} ${y})`} fill={x % 2 ? "#d96179" : "#ea7e86"}>
          <circle r={r} />
          <circle cx={r * 0.4} cy={-r * 0.6} r={r * 0.61} fill="#ffa08f" />
          <circle cx={-r * 0.5} cy={r * 0.65} r={r * 0.58} />
        </g>
      ))}
      <path
        stroke="#664762"
        strokeWidth="2"
        fill="none"
        d="M427 42q6-2 10 4 4-7 11-7m-37-8q6-2 9 3 3-6 9-6M202 67q5-2 8 3 3-5 7-4"
      />
    </svg>
  );
}

function Surface({ desk: d, app, focus }: { desk: Desktop; app: App; focus: string }) {
  const mark = (id: string) => (focus === id ? "target" : "");
  switch (app) {
    case "Browser":
      return (
        <>
          <div className="address">
            <Icon name="lock" size={13} /> fieldnotes.test / kyoto
          </div>
          {(d.query || focus === "@query" || focus === "@search") && (
            <div className="searchResult">
              <span className={mark("@query")}>{d.query || "Search the travel index"}</span>
              <b className={mark("@search")}>
                {d.searched
                  ? /kyoto|japan|spring|travel|market/i.test(d.query)
                    ? "1 result"
                    : "0 results"
                  : "Search"}
              </b>
            </div>
          )}
          {d.searched && !/kyoto|japan|spring|travel|market/i.test(d.query) ? (
            <p className="empty">No matching local articles.</p>
          ) : (
            <div className={mark("@article")}>
              <Kyoto />
              <div className="article">
                <div className="kicker">FIELD NOTES &nbsp; / &nbsp; JAPAN</div>
                <h2>{d.scroll ? "Local tips" : "Kyoto in spring"}</h2>
                <p>
                  {d.scroll
                    ? "Start early to catch the morning light. Bring cash for small stalls at Nishiki Market."
                    : "Walk the Philosopher’s Path, visit Kiyomizu-dera and finish at Nishiki Market."}
                </p>
                <span className={`virtual ${mark("@copy")}`}>
                  <Icon size={14} name={d.copied ? "check" : "copy"} />
                  {d.copied ? "Tips copied" : "Copy travel tips"}
                </span>
              </div>
            </div>
          )}
        </>
      );
    case "Notes":
      return (
        <div className="sheet">
          <div className="mini">
            <strong>My notes</strong>
            <span className={`virtual ${mark("@save")}`}>{d.saved ? "✓ Saved" : "Save"}</span>
          </div>
          <div className="paper">
            <div className="kicker">TRAVEL JOURNAL</div>
            <h2>Kyoto plans</h2>
            <p className={mark("@note")}>{d.note || "Start writing…"}</p>
            {d.copied && !d.note && (
              <span className={`virtual ${mark("@paste")}`}>Paste travel tips</span>
            )}
          </div>
        </div>
      );
    case "Mail":
      return (
        <div className="sheet">
          <div className="mini">
            <strong>{d.sent ? "Sent mail" : "New message"}</strong>
            <span className={`virtual ${mark("@send")}`}>{d.sent ? "✓ Sent" : "Send"}</span>
          </div>
          <p>
            To &nbsp; <strong>Dana &lt;dana@example.test&gt;</strong>
          </p>
          <h2>Kyoto plans</h2>
          <p className={`draft ${mark("@body")}`}>{d.body || "Write a message…"}</p>
        </div>
      );
    case "Files":
      return (
        <div className="sheet">
          <div className="kicker">WORKSPACE / {d.archived ? "ARCHIVE" : "DOCUMENTS"}</div>
          <h2>{d.archived ? "Archive" : "Documents"}</h2>
          {!d.deleted ? (
            <>
              <div className={`file ${mark("@name")}`}>
                <Icon name="Notes" />
                {d.renamed || d.file}
              </div>
              <div className="actions">
                {["Rename", "Archive", "Delete"].map((x) => (
                  <span key={x} className={`virtual ${mark(`@${x.toLowerCase()}`)}`}>
                    {x}
                  </span>
                ))}
              </div>
            </>
          ) : (
            <p>Draft deleted. This folder is empty.</p>
          )}
        </div>
      );
    case "Settings":
      return (
        <div className="sheet">
          <div className="kicker">PREFERENCES</div>
          <h2>Desktop settings</h2>
          <div className={`file ${mark("@theme")}`}>
            Appearance <b>{d.dark ? "Dark" : "Light"}</b>
          </div>
          <div className="file">
            <Icon name="lock" />
            Protected field <b>Locked</b>
          </div>
          <p>Protected fields always require manual input.</p>
        </div>
      );
  }
}

export function VirtualDesktop({ s }: { s: Session }) {
  const [inspect, set] = useState<App | null>(null);
  const active = s.status === "running" || s.status === "review";
  const app = active ? s.desk.app : (inspect ?? s.desk.app);
  const focus = app === s.desk.app ? s.cue || s.desk.marker : "";
  return (
    <section className="desktop" aria-label="Virtual desktop">
      <div className="subhead">
        <h2>Virtual desktop</h2>
        <span className="pill">Simulated</span>
      </div>
      <div className="dock">
        {appNames.map((name) => (
          <button
            className={name}
            type="button"
            key={name}
            onClick={() => set(name)}
            disabled={active}
            aria-pressed={app === name}
            aria-label={name}
          >
            <Icon name={name} size={16} />
            <span>{name}</span>
          </button>
        ))}
      </div>
      <div className={`surface ${s.desk.dark ? "night" : ""}`}>
        <Surface desk={s.desk} app={app} focus={focus} />
        {s.desk.message && app === s.desk.app && <div className="tip">{s.desk.message}</div>}
      </div>
    </section>
  );
}
