# Release Process

REMAP uses a tag-driven GitHub Actions workflow. No cross-platform installer is fabricated on a single operating system; each package is built on its native GitHub runner.

## Before tagging

1. Confirm the version matches in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and `CHANGELOG.md`.
2. Run `npm ci`, `npm audit`, `npm test`, `npm run build`, and `cargo test --manifest-path src-tauri/Cargo.toml`.
3. Build and smoke-test the native app on at least the primary Windows machine.
4. Verify that no real student workbook, backup, credential, log, or local path is tracked.
5. Review unsigned-app warnings and known limitations in the release notes.
6. Obtain explicit maintainer approval before pushing the version commit or tag.

## Trigger

Push a semantic version tag such as `v0.1.0`. The release workflow builds:

- Windows x64: NSIS setup, MSI, and standalone portable EXE.
- macOS Intel: DMG and zipped standalone app.
- macOS Apple Silicon: DMG and zipped standalone app.
- Linux x64: DEB, AppImage, and standalone tarball.

The final job downloads all platform artifacts, creates `SHA256SUMS.txt`, and publishes a GitHub Release for the tag.

## Signing

Version 0.1 does not require signing secrets. Production signing can later be added through encrypted repository secrets. Never commit certificates, private keys, passwords, or notarization credentials.
