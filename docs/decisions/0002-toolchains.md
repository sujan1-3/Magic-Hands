# ADR 2 · Reproducible build baseline

Accepted on 16 December 2026. Check stable channels again before changing pins.

| Component | M0 selection and evidence | Reason |
| --- | --- | --- |
| Rust | [1.100.1 stable](https://blog.rust-lang.org/), edition 2024, rustfmt and Clippy | Pin the compiler in rust-toolchain.toml. MSVC is the Windows CI target. The development profile omits debug symbols to reduce peak storage. |
| Tauri | [Runtime and npm CLI 2.13.1](https://v2.tauri.app/release/), [tauri-build 2.8.1](https://docs.rs/tauri-build/2.8.1/tauri_build/) | Keep host and generator aligned. The build helper has separate versioning. No JS bridge package needed for M0. |
| Node | [26 LTS](https://nodejs.org/en/about/previous-releases), 26.13.1 in CI | Match the verified local runtime, built-in test runner and npm lock format. |
| View | [React 19.3](https://react.dev/versions) and DOM 19.3.1, [TypeScript 7.0](https://www.typescriptlang.org/) at 7.0.2, [Vite](https://vite.dev/releases) 8.4.4 | Use stable patches from the official package registry. Vite handles TSX directly. No state library needed for an offline shell. |
| Tooling | [Biome](https://biomejs.dev/installation/quick-start/) 2.6.11, [Inter Variable](https://fontsource.org/fonts/inter) 5.3.2 | One formatter and linter. Bundle font files with OFL terms for offline rendering. |
| Android | [SDK 37.0](https://developer.android.com/tools/releases/platforms), build tools 37.0.0, [NDK r30 LTS](https://developer.android.com/ndk/downloads) 30.0.16248370 | Use the Tauri template’s compile/target SDK and a stable LTS NDK. Newer minor SDK extensions and preview targets offer nothing for M0. ARM64 only in smoke builds. |
| Gradle host | [AGP 9.5](https://developer.android.com/build/releases/agp-9-5-0-release-notes) at 9.5.2, [Gradle 9.9.2](https://docs.gradle.org/9.9.2/release-notes.html), Kotlin plugin 2.2.10, JDK 17 | Keep the exact Tauri generator combination including its legacy Kotlin flags. AGP already lists 9.5.3. Revisit with the generator update. Pin the [wrapper checksum](https://services.gradle.org/distributions/gradle-9.9.2-bin.zip.sha256). |

The provisional application ID is `dev.magichands.preview`. The minimum Android
API is 26 for the scaffold, chosen for a consistent baseline for application
overlays. Newer functions require separate runtime checks. Confirm device coverage
and a permanent ID before publishing. Keep the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
as the reference for Windows SDK, WebView2 and Android environment setup.

Use the npm and Cargo locks for dependency resolution. The Tauri template still
resolves Maven artifacts separately. M9 requires verified Gradle dependencies,
notices, signed binaries and an SBOM for each actual artifact. No signing or
publishing credentials belong in M0.
