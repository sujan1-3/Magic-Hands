# Control and safety requirements

M2 accepts optional model proposals. Only the reviewed script runs, using a closed set of in-memory actions. See [the actual sandbox limits](../sandbox/README.md).
The controls below are requirements for later live integrations. Text heuristics
in the demo can miss sensitive data and can block ordinary numbers. Use fictional data.

| Situation | Required behavior |
| --- | --- |
| Chat or Guide | Zero device actions. Guide may annotate only after consent. |
| Physical input, loss of visibility or stop signal | Pause, cancel model streams, invalidate grants, release held inputs and wait for explicit resume. |
| Password, OTP, payment card, government ID or unknown sensitive field | Block typing and hand back control. No model override. |
| Banking, payment, password manager or authenticator app | Pause before context export, discard the capture and mask any preview. Use an editable denylist. |
| Sending, posting, deleting, spending, installing, shell, account, security or system changes | Show exact target and effect. Require explicit approval. Credential handling stays manual. |
| Screen or tool output tries to redirect the session | Treat it as data. Stop and ask the user. |
| An outcome cannot be verified | Never blindly retry a non-idempotent operation. |

Use deterministic rules on app identity, focus, action, field type and content.
Aim for less than 5 ms and publish measurements. A second, optional model may
only escalate flagged decisions. Timeout keeps the stricter decision in force.
Approvals never expire into consent. Editing invalidates approval and triggers
rechecking. Routines and MCP use identical rules.

Before enabling Do, require an always-visible activity border, ghost hand,
pre-click cue, large Stop control, global shortcut and double Escape on Windows.
Android needs a notification stop action and a tested platform fallback.
Voice stop supplements these controls. Loss of an essential signal disables acting.

M6 must review the threat model across untrusted observations, stale targets,
provider changes, malicious skills, confused-deputy requests and log exposure.
Test each boundary with synthetic fixtures and document residual limitations.
