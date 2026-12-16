# ADR 5 · Separate permission, model capability and payment

Accepted for M2 design on 16 December 2026. No accounts connected in M0.

A sign-in identifies a user. A separate grant permits inference. A model listing
is evidence of availability, while actual accepted modalities and tools depend
on the account, model, endpoint and transport. Track those dimensions separately.
Never silently retry a request under another billing method.

[Official guidance](https://developers.openai.com/siwc/token-sharing-open-source)
describes dynamic registration for open-source and local clients. The blanket
partner-only assumption is too narrow. OpenAI directs paid or remotely hosted
apps to its interest process. A private development repo does not establish
eligibility for a particular deployment, account or workspace.

Use a system browser and authorization code with PKCE S256, a fresh state value,
a local callback and a stable opaque host ID per install. Retain the issued
client ID per user and workspace. Validate issuer, audience, signature, expiry,
returned state, account binding and granted scopes before activating inference.
Never borrow another app’s client identity or web session. Confirm Android
callback behavior on supported devices before offering the option there.

The [preview](https://developers.openai.com/siwc/token-sharing-open-source/preview-limitations)
allows image input when the model does. Use redacted keyframes with explicit
consent, otherwise a minimal semantic tree. Audio and video, the hosted
computer-use tool and hosted MCP are unavailable on this path. Local tools must
use allowed function/custom tool formats and cross the same safety boundary.

Reserve paid capacity before sending an eligible request. Account for partial
streams. On a plan limit, cancel any queued action, show the actual reason and
offer a deliberate switch to a user-owned key. Never auto-replay a side effect.
API keys, local endpoints and subscription access are distinct adapters.
See [provider contracts](../providers.md) for transport and fixture requirements.
