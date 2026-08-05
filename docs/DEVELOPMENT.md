# Development Guide

## Prerequisites

- Node.js 20.18 or later
- Rust 1.88 or later
- Platform prerequisites for Tauri 2
- Git

Linux builds additionally require the current Tauri WebKitGTK, AppIndicator, SVG, and packaging dependencies for the distribution.

## Permission before source use

REMAP is source-visible proprietary software. Public visibility does not grant permission to compile, run, modify, or reuse its source. Read [LICENSE](../LICENSE) and request written contributor authorisation as described in [CONTRIBUTING.md](../CONTRIBUTING.md) before local source use.

## Authorised local workflow

```bash
npm ci
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri dev
```

Create native packages for the current operating system with:

```bash
npm run tauri build
```

## Project map

<table width="100%">
  <tr><th align="left">Path</th><th align="left">Purpose</th></tr>
  <tr><td><code>src/</code></td><td>TypeScript interface, state model, and frontend tests.</td></tr>
  <tr><td><code>src-tauri/src/</code></td><td>Rust profile, workbook, matching, backup, command, and report modules.</td></tr>
  <tr><td><code>src-tauri/icons/</code></td><td>Generated native application icons.</td></tr>
  <tr><td><code>assets/branding/</code></td><td>Selected REMAP brand artwork.</td></tr>
  <tr><td><code>docs/</code></td><td>User, architecture, release, research, and implementation documentation.</td></tr>
  <tr><td><code>.github/</code></td><td>Issue forms, pull-request guidance, dependency updates, CI, and releases.</td></tr>
</table>

## Test data

Only synthetic, non-identifying workbooks may enter the repository. Opt-in tests against local representative files must operate on temporary copies and remain disabled in normal CI. Never print or commit student names, identifiers, marks, institution names, private paths, or backup contents.
