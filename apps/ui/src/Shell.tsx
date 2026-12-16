import { en as strings } from "./en";

export function Shell() {
  return (
    <>
      <header>
        <span>{strings.stage}</span>
        <span className="status">{strings.status}</span>
      </header>
      <section aria-labelledby="title">
        <img src="/mark.svg" width="92" height="92" alt="" />
        <h1 id="title">{strings.name}</h1>
        <p>{strings.description}</p>
        <details>
          <summary>{strings.details}</summary>
          <p>{strings.note}</p>
        </details>
      </section>
    </>
  );
}
