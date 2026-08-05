# Contributing to REMAP

Thank you for helping make spreadsheet mark transfer safer and easier.

## Source-use permission comes first

REMAP is source-visible proprietary software, not open source. Public repository access does not grant permission to compile, run, modify, copy, or reuse the source.

Before doing code work, open a [licensing enquiry](https://github.com/the-sudipta/remap/issues/new?template=licensing.yml) and obtain explicit written contributor authorisation from the maintainer. An invitation to submit a specific pull request counts only when the invitation clearly states that permission. Any permission is limited to preparing and evaluating that contribution; it does not permit redistribution, unrelated reuse, or commercial use.

Documentation-only suggestions that do not require source use may be submitted through an issue.

## Privacy is non-negotiable

Do not commit, upload, paste, or attach real student records, names, IDs, marks, institutional exports, workbooks, backups, credentials, or private local paths. Use minimal synthetic fixtures. A pull request containing regulated or private data cannot be reviewed safely.

## Local setup

```bash
npm ci
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri dev
```

Linux contributors also need the native packages documented by Tauri for WebKitGTK 4.1, AppIndicator, SVG rendering, and packaging.

## Pull requests

- Keep changes focused and explain the user-facing outcome.
- Add or update tests for matching, write safety, profile behavior, or review-state logic.
- Preserve the guarantee that the Source has no write path.
- Never auto-accept possible matches or silently resolve duplicate identities.
- Do not weaken backup, overwrite-consent, or post-save verification behavior.
- Run formatting, tests, production frontend build, and the repository privacy checks.
- Include screenshots only when they contain synthetic, non-identifying data.
- Reference the written contributor-authorisation issue or message.
- Accept [CLA.md](CLA.md); contributions cannot be merged without that agreement.

Do not push directly to a release tag from unreviewed work. Releases must follow [docs/RELEASING.md](docs/RELEASING.md).

## Contribution ownership

You retain copyright in your original contribution while granting the maintainer the broad rights described in [CLA.md](CLA.md), including the right to distribute REMAP under proprietary, commercial, or future alternative terms. Do not submit code you are not authorised to contribute.
