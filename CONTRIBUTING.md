# Contributing to MagicHands

Start with the [offline preview](docs/preview.html) or [run the UI](README.md#run-from-source).
We welcome focused fixes, accessibility reports and corrections to the setup guide.
Read the [provider](docs/providers.md) and [Windows testing](docs/windows.md) guides. Please discuss new native permissions,
provider code or large dependencies in an issue before implementing them.

## A first pull request

1. Fork the repository and clone your fork. From the root, run `npm ci`.
2. Create a topic branch with `git switch -c docs/clarify-setup` or another descriptive name.
3. Make one focused change. For a UI change, edit [Shell.tsx](apps/ui/src/Shell.tsx),
   [strings](apps/ui/src/en.ts) or [theme.css](apps/ui/src/theme.css). Add or update a test.
4. Run the relevant checks below. Review `git diff --check` and stage specific files.
5. Read the [Developer Certificate of Origin](https://developercertificate.org/).
   If you can certify the contribution, sign off with `git commit -s -m "Clarify Android setup"`.
   Use your own identity. A GitHub no-reply address can protect your private email.
6. Push the branch to your fork and open a pull request against `main`. Explain
   what you tested and what remains unverified. Both native jobs should pass.

## Local checks

Follow the [source prerequisites](README.md#run-from-source). The export command builds the engine and UI before generating the standalone file.

```sh
npm run preview:export
npm run preview:check
npm run lint:ui
npm run test:ui
npm run build
```

Check the Rust engine with `cargo test --locked -p magichands-core` and
`npm run benchmark`. For the browser suite, install Python 3.12 or 3.13 in a virtual
environment, run `python -m pip install playwright==1.58.0`, then
`python -m playwright install chromium --only-shell` and `python tests/browser.py`.
CI exercises the checked-in HTML file offline.

After [native setup](docs/getting-started.md), use `npm run format` to apply
formatting and `npm run check` for the complete suite. Build Windows with
`npm run desktop:build` and Android with `npm run android:init` followed by
`npm run android:build`. CI can check a platform you cannot access locally.

For dependency changes, document stable versions and licensing, update the locks,
run `npm run inventory` and inspect all generated notices. Refresh the preview
after a font or license update. Keep build trees, keys and real user data out of Git.

## Useful reports

Include your OS, browser or WebView version, the exact command or gesture,
expected outcome and observed result. Use synthetic examples for future
sandbox proposals. Report security-sensitive issues [privately](SECURITY.md).
Please follow the [code of conduct](CODE_OF_CONDUCT.md).
