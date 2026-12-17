# Try a model in MagicHands

Model connections work in the [packaged Windows and Android builds](getting-started.md#try-a-ci-build).
The downloaded HTML, Vite and Tauri development previews offer a sample response only.
**Models** is separate from the task library search, which always matches local templates.

For [Windows control](windows.md), select **Planner → Capabilities & estimated costs → Save profile for planner**. Supervised control sends the goal, previous steps and a fresh tree of the chosen window to this provider after consent. A reduced image requires a vision profile and explicit opt-in. The ChatGPT plan route is unavailable here. **Four examples → Plan with AI** uses a separate text-only request. The main **Models** button still generates virtual scripts.

[Voice](voice.md) can use local Windows speech, Whisper or Vosk independently of the planner. OpenAI Realtime and Gemini Live each require a matching developer key, model ID, estimated price and separate audio consent.

## Start with Ollama on Windows

1. Install [Ollama](https://ollama.com/download/windows). Start it and use `ollama list` to see installed models. If the list is empty, choose a small instruction model from the [library](https://ollama.com/library) and run `ollama pull <model-name>` with its actual name. Download size and memory requirements vary.
2. Open MagicHands, choose **Models** and leave **Planner** and **OpenAI compatible · Ollama** selected. The default base is `http://127.0.0.1:11434/v1`. Leave the optional API key empty for local Ollama.
3. Click **Discover models**. Pick an installed text model. On a server with several models, type the exact ID or use the suggestions. Select a locally installed model if you want inference to stay on the device. A server on loopback can itself use a cloud service.
4. Keep the sample task or try “Save a note that says Pack a raincoat.” Check the destination beside **Send this text**. Tick the checkbox, then choose **Generate plan**.
5. Read the steps and usage. Choose **Load into sandbox**, optionally edit the script, then click **Run task**. Look for the saved note in the virtual Notes tab. A successful plan for the default task looks like this.

```text
open app "Notes"
wait ready 500
type @note "Bring tea"
click @save "Save note"
done
```

A model can make mistakes. The adapter adds a visible readiness wait when a model opens an app and immediately tries to interact. It rejects malformed, partial or oversized plans. A valid script can still be blocked during execution. See the [sandbox commands](../sandbox/README.md) for valid targets and review rules. If a small model returns prose, request only the example lines or choose another model.

On Android, loopback reaches the phone. For a connected development device, `adb reverse tcp:11434 tcp:11434` forwards that port to the development machine. Remove the forward after testing with `adb reverse --remove tcp:11434`. Alternatively use a trusted HTTPS service. Never put a key in the URL.

## Switch providers

Use **Models → Provider** at any time between runs. During generation, switching cancels the pending operation and discards stale replies. The service may have started processing and charging already. There is no automatic cross-provider retry. For a paid API, enter your own developer key in **API key**, click **Save key**, discover a model, check its pricing and explicitly consent to the next request. Use **Forget** on that route to remove the key. The same compatible endpoint must be selected to forget its key.

| Route | Contract and constraints |
| --- | --- |
| OpenAI API | [Responses](https://developers.openai.com/api/docs/quickstart) with streaming enabled and storage disabled via `store: false`. Requires a developer key and a Responses-compatible text model. |
| Anthropic | [Messages](https://platform.claude.com/docs/en/api/messages/create) with an API key. Use developer access under the [authentication terms](https://code.claude.com/docs/en/legal-and-compliance). |
| Gemini | [generateContent](https://ai.google.dev/api/generate-content) with a [developer key](https://ai.google.dev/gemini-api/docs/api-key). Discovery filters incompatible methods when advertised. |
| OpenRouter | [Chat Completions](https://openrouter.ai/docs/api/reference/overview). Review upstream routing, privacy and price before use. |
| OpenAI compatible | [Ollama compatibility](https://docs.ollama.com/api/openai-compatibility) or another Chat Completions server. Enter the API base including its version path. HTTPS is required outside loopback. Redirects and system proxies are disabled. |
| ChatGPT plan | Optional direct [open-source sign-in](https://developers.openai.com/siwc/token-sharing-open-source/sign-in). Requires an eligible account, workspace and grant. See below. |

## ChatGPT plan preview

Choose **ChatGPT plan → Continue with ChatGPT** to open the system browser. Review the requested permissions and return to the app. The initial authorization requests dynamic registration. Subsequent authorizations reuse the issued client ID and per-install host binding. Choose the saved account number to reauthorize or use **Add a new account** for a separate registration. Each account keeps its own grant. Only its number is displayed. A mismatched identity is rejected. Authorization uses a short-lived loopback listener, PKCE S256, state and nonce. Never paste a cookie or a session token.

An identity-only grant permits no inference. The app requests `openid profile email offline_access resource.invoke chatgpt.tokens.use.direct`, checks actual grants and verifies the ID token. It serializes [refresh and token replacement](https://developers.openai.com/siwc/token-sharing-open-source/token-reference). **Sign out** attempts remote revocation, clears local tokens and retains the registration for the same profile. If revocation fails, review [connected sessions](https://developers.openai.com/siwc/token-sharing-open-source/profiles-and-sessions).

Choose **Discover models** after signing in. Only [visible account models](https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference) are selectable. The native client rechecks eligibility and sends only model, instructions, input array, stream enabled and store disabled. No system messages, sampling, previous response IDs, hosted computer tools, media or output limit fields are sent on this route. See [preview restrictions](https://developers.openai.com/siwc/token-sharing-open-source/preview-limitations).

A [plan limit or stream failure](https://developers.openai.com/siwc/token-sharing-open-source/errors-and-recovery) drops the partial output. Wait or select **Choose OpenAI API instead**, configure a separate key and model, then approve the new paid request. No switch spends money by itself. This integration has protocol tests. Live account eligibility, browser authorization and renewal still need testing with a participating account.

## Profiles and costs

- **Planner** drafts a script. **Actor** revises a task and draft you paste. **Monitor** checks a proposal and returns an advisory allow/block answer. Each role uses its own saved route. Only a reviewed script can be loaded, and the sandbox always applies its own rules.
- Expand **Capabilities & estimated costs**. Check the inferred settings and use **Save profile** after edits. The registry stores a local profile per provider, base and model. The system-role flag affects compatible chat requests. Other modality flags describe the model for future work. The provider receives text only. Overrides cannot add plan permissions. **Reset planner route** restores the default connection while keeping keys and estimates.
- Enter USD prices per million input and output tokens and context size. The model panel reports provider token counts when supplied. Unknown prices stay unknown. The task footer tracks the separate simulated run.
- Optional estimated session, day and month budgets reserve the configured context plus 1,024 output tokens before a request. A cap with missing prices or context stops the request. Thresholds are 50%, 80% and 100%. A successful usage report reconciles the reservation. Failed, cancelled or unmetered requests keep it. Plan limits are separate. These local estimates depend on accurate inputs and do not enforce account-wide billing. Use provider-side spending controls too.

## Run the tests

`cargo test --locked -p magichands-providers` runs offline. [Protocol fixtures](../crates/providers/tests/fixtures/contracts.json) use synthetic catalogs and replies for all six adapters. The [local Ollama capture](../crates/providers/tests/fixtures/ollama.json) keeps the nonpersonal sample reply and token counts. No live credentials, OAuth traffic or hosted customer responses are checked in.

For the optional live test, configure Ollama as above. Replace the model name with one from your local list. Run in a fresh PowerShell from the repo root.

```powershell
$env:MAGICHANDS_LIVE = "1"
$env:MAGICHANDS_PROVIDER = "compatible"
$env:MAGICHANDS_ENDPOINT = "http://127.0.0.1:11434/v1"
$env:MAGICHANDS_MODEL = "<installed-model-name>"
cargo test --locked -p magichands-providers --test live -- --ignored --nocapture
```

The [smoke test](../crates/providers/tests/live.rs) verifies discovery, generation, parsing and the saved note. For a hosted test, choose `openai`, `anthropic`, `gemini` or `openrouter` and supply the key on standard input via a trusted secret manager. A keyed compatible endpoint also needs `MAGICHANDS_READ_STDIN=1`. Live tests can incur charges. They do not use the UI budget settings. Test the plan through the native authorization flow only. CI uses no live credentials.
