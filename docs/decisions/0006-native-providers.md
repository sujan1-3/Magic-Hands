# 0006 · Native text providers and review

Accepted for M2 on 17 December 2026. Builds on the [provider contract](../providers.md).

Keep the import-free sandbox portable. Native commands accept a typed route and operation from the bundled main window only. The webview can submit a key and inspect connection status. It cannot fetch a stored key. Rust owns network requests, pinned service bases, authorization, response limits and error handling. Compatible URLs permit HTTPS or loopback HTTP. Credential names include the provider and a digest of the normalized URL.

Use [Windows user DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) or AES-GCM with an [Android Keystore](https://developer.android.com/privacy-and-security/keystore) key. Store ciphertext in app-local storage. Account exchanges take an exclusive file lock and a rotating refresh finishes before another writer proceeds. Credentials are separate from webview preferences.

Use the existing Tauri 2 shell and its JS API. Rustls with ring and a fixed trust-root bundle works across the Windows GNU and Android toolchains. This excludes custom enterprise roots and proxies by default. A future transport change should test both platforms and review trust roots and native build requirements.

Buffer bounded Responses events until completion. Validate complete scripts and show the exact proposal, including readiness waits, before transferring it to the editor. Requests carry an increasing sequence. Cancelling or switching invalidates older responses. The local policy and confirmation gates remain authoritative. Token and cost estimates are separate from sandbox execution.

The browser export deliberately contains no enabled provider path. The direct authorization preview requires a real grant for the selected account. Live subscription testing, device keystore verification, voice, capture and OS input remain outside the verified M2 demo.
