# Android host

Run `npm run android:init` from the repository root. The locked Tauri CLI generates
`apps/desktop/gen/android` next to the shared Rust host. The prepare script pins
the wrapper download checksum, increases its network timeout and copies the
preview launcher artwork. Regenerate after changing the CLI, ID or icons.

M0 produces one ARM64 debug APK. No accessibility service, assistant role, microphone
permission, screen capture or automation plugin is requested. The generated Android
debug manifest includes INTERNET and ACCESS_LOCAL_NETWORK for the host. The packaged page uses local assets.
Keep native plugin sources here in M5. Review and version the actual flavor
configuration before adding any privileged functionality. Do not hand-edit generated files.
