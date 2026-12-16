# Provider contract for M2

Checked on 16 December 2026. No inference, authentication or key storage in M0.

| Route | Baseline to test | Constraints |
| --- | --- | --- |
| OpenAI developer API | [Responses](https://developers.openai.com/api/docs/quickstart), [computer use](https://developers.openai.com/api/docs/guides/tools-computer-use) and [Realtime](https://developers.openai.com/api/docs/guides/realtime) | Personal API key, per-model tools and media. A native tool proposes actions to our own guard. |
| Optional plan grant | [Sign-in](https://developers.openai.com/siwc/token-sharing-open-source/sign-in) and [inference](https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference) | Dynamic registration, opt-in, eligible models and workspaces only. |
| Anthropic | [Messages and computer use](https://platform.claude.com/docs/en/agents-and-tools/tool-use/computer-use-tool) | API key only. [Third-party authentication restrictions](https://code.claude.com/docs/en/legal-and-compliance) rule out consumer subscription credentials. |
| Gemini | [Developer key](https://ai.google.dev/gemini-api/docs/api-key), [Live](https://ai.google.dev/api/live) | Check the media combination per model. No documented consumer-plan grant verified for this integration. |
| OpenRouter | [Models and chat completions](https://openrouter.ai/docs/api/reference/overview) | Verify routing, pricing and modalities for each selected model. |
| Configurable endpoint | [Ollama compatibility](https://docs.ollama.com/api/openai-compatibility) first, then other compatible servers | Discover or manually supply deployment details. Protocol compatibility is partial. A loopback URL alone does not prove offline execution. |

## Optional plan flow

- Use the [required action label](https://developers.openai.com/siwc/ui-ux-guidelines)
  “Continue with ChatGPT” only when starting that flow. No such button ships in M0.
- [Registration and sign-in](https://developers.openai.com/siwc/token-sharing-open-source/sign-in)
  separate identity scopes `openid profile email` from
  `offline_access resource.invoke chatgpt.tokens.use.direct`. Check actual grants.
  With identity alone, keep inference off. Preserve the registered client and
  per-install host binding. Use no embedded client secret.
- [Token reference](https://developers.openai.com/siwc/token-sharing-open-source/token-reference)
  currently specifies one hour for access and a rotating 30-day refresh lifetime.
  Use returned expiry, serialize refresh and replace the protected record atomically.
  [Session handling](https://developers.openai.com/siwc/token-sharing-open-source/profiles-and-sessions)
  also covers revocation and local sign-out.
- Use visible models from the authorized listing. For HTTP send a complete
  input array to Responses with `stream: true` and `store: false`. Use instructions
  or developer messages. Do not send system messages, previous response IDs,
  sampling parameters, metadata, output limits or unsupported fields. Maintain a
  positive allowlist based on the [current preview contract](https://developers.openai.com/siwc/token-sharing-open-source/preview-limitations).
  Group supported tools as documented. Image input and image generation are
  separate capabilities. No Files upload, audio transcription or video route here.
- Consume events through `response.completed`. Test declined scopes, account
  mismatch, token rotation races, pre-stream 403/429, loss of connectivity,
  mid-stream `subscription_sharing_usage_limit_exceeded`, interrupted and
  incomplete responses. [Error handling](https://developers.openai.com/siwc/token-sharing-open-source/errors-and-recovery)
  requires an explicit next billing choice. Display observed limits, never a
  fabricated remaining balance.

## Capability routing

Discover model lists instead of hard-coding IDs. Keep an editable local registry
for vision, image count, tools, parallel calls, audio in/out, video, native actions,
allowed roles and sampling, context size, input/output price and time of pricing.
Overrides cannot widen an account restriction. Unknown costs must be shown as
unknown. For capped paid sessions, require a defensible upper bound or pause.

Bind planner, actor, optional monitor, STT and TTS separately. Prefer an eligible
realtime route, then consented frames plus tree and tools, then tree-only text.
A role switch cancels the old stream, invalidates proposals and obtains consent
for any new recipient of screen or audio data. Tests use synthetic fixtures.
Live tests must be opt-in outside CI. No real credentials in replay fixtures.
