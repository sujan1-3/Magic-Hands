# Build and try MagicHands

Start with the [browser quick start](../README.md#run-from-source). All commands
below assume you have cloned the repository, run `npm ci` and are in the root.
Source builds require rustup, a host linker and the wasm32-unknown-unknown target.
Run `rustup target add wasm32-unknown-unknown` first. A download of the
[standalone sandbox](../sandbox/README.md) needs none of these tools.

## Try a CI build

1. Sign in to GitHub. Select a successful **Build** for `main` in [Actions](https://github.com/sujan1-3/Magic-Hands/actions/workflows/build.yml).
   Check the commit and open the artifact matching your platform.
2. Extract the ZIP. The Windows artifact contains `magichands.exe`. On Windows
   10/11 x64 with WebView2 installed, open it normally. On Android use the
   ARM64 debug APK on a development device as described below.
3. Run **Save an article** and check Notes for the saved Kyoto text. Open **Models** for [a local or hosted AI walkthrough](providers.md). On Windows 11, try [a voice command](voice.md) or [a real Notepad task](windows.md) from **Windows tasks**. Forget saved keys and sign out before uninstalling.
   Remove the extracted folder on Windows or uninstall MagicHands on Android.

Artifacts expire after seven days. These are unsigned Windows developer builds
and Android debug packages. There is no production installer yet. If your OS
blocks a preview, use the HTML version or build locally.

## Windows x64

Install the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
Select **Desktop development with C++**, including a Windows SDK, in the Visual
Studio Build Tools installer. Install WebView2 Evergreen and [rustup](https://rustup.rs/)
with the MSVC host. Start a new PowerShell session after tool installation.

```powershell
node --version
rustup show active-toolchain
npm run check
npm run desktop:dev
```

The repository toolchain file selects Rust 1.100.1 with rustfmt and Clippy.
The dev command starts Vite itself. Stop a separately running preview on port
1420 first. Close the window or press Ctrl+C to finish development.

Provider commands and live Windows voice require the bundled app. The Vite and Tauri dev windows use the offline model example. Close running copies before rebuilding to avoid Windows file locks.

To make a standalone debug build with its web assets embedded, run the following.

```powershell
npm run desktop:build
.\target\debug\magichands.exe
```

If you use a custom Cargo target directory, use the path printed by Tauri.
The supported CI build uses MSVC. An alternate GNU development build may
require a neighboring WebView2Loader.dll and emit a duplicate manifest warning.

## Android ARM64

Use a full JDK 17, Android Studio's SDK manager, current command-line tools
and platform-tools. Set `JAVA_HOME` to your JDK and `ANDROID_HOME` to the SDK.
The following PowerShell example uses the default SDK directory. Use your actual
path if it differs. Review any SDK terms presented by the manager.

```powershell
$env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA "Android\Sdk"
$env:NDK_HOME = Join-Path $env:ANDROID_HOME "ndk\30.0.16248370"
& "$env:JAVA_HOME\bin\java.exe" -version
& "$env:ANDROID_HOME\cmdline-tools\latest\bin\sdkmanager.bat" "platforms;android-36" "platforms;android-37.0" "build-tools;36.0.0" "build-tools;37.0.0" "ndk;30.0.16248370" "platform-tools"
rustup target add aarch64-linux-android
npm run android:init
npm run android:build
```

On Linux, use the same SDK packages, an absolute `NDK_HOME` and the commands
in the [Android job](../.github/workflows/build.yml). Run initialization once per
checkout and again after changes to the native generator, identifier or artwork.
The [generation notes](../apps/android/README.md) explain which files are disposable.

The package is `dev.magichands.preview`, minimum API 26. Despite the generated
folder name `universal`, this CI build includes **arm64-v8a only**. An x86-only
emulator cannot run it. Use a trusted development device with USB debugging
already enabled and authorized. The install command below assumes one connected
device. For a downloaded build set `$apk` to its extracted path instead.

```powershell
$apk = "apps\desktop\gen\android\app\build\outputs\apk\universal\debug\app-universal-debug.apk"
& "$env:ANDROID_HOME\build-tools\37.0.0\apksigner.bat" verify --verbose $apk
& "$env:ANDROID_HOME\platform-tools\adb.exe" devices
& "$env:ANDROID_HOME\platform-tools\adb.exe" install $apk
```

Open MagicHands from the launcher. Rotate the device and run **Email Dana**, then deny the simulated send.
This build has no screen-sharing, microphone, assistant-role or accessibility
setup step. A successful APK build alone does not certify device behavior.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| Vite exits because 1420 is busy | Stop your previous `npm run dev` or `desktop:dev` session before starting another. |
| Windows reports missing linker or SDK | Confirm the C++ workload and Windows SDK are installed, reopen the terminal, and check that rustup shows an MSVC host. |
| The app window is blank | Confirm WebView2 or Android System WebView is installed and current. Rebuild the assets and include your WebView version in a report. |
| Android target missing | Run `rustup target add aarch64-linux-android` from this checkout so it applies to the pinned toolchain. |
| Gradle cannot resolve Java, SDK or NDK | Confirm JDK 17 and that `$env:NDK_HOME\source.properties` exists. Set the variables in the same terminal as the build. |
| Wrapper download timed out | Retry `npm run android:init` and confirm access to Gradle, Google Maven and Maven Central. Preserve checksum verification. |
| APK reports conflicting signatures | CI and local debug signing keys can differ. Use a separate development profile or a build from the original signing environment. |
| Missing WebAssembly target | Run `rustup target add wasm32-unknown-unknown` from the checkout, then `npm run core`. |
| Preview check reports stale HTML | Run `npm run preview:export`, inspect the result and commit it with the view changes. |

For further help, [open a reproducible report](https://github.com/sujan1-3/Magic-Hands/issues/new/choose).
Share a minimal redacted error and your tool versions. Never post keys, private
screen content or an entire environment dump.
