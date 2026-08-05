# REMAP Architecture

## Design objective

REMAP is designed around one rule: analysis may be convenient, but writing must remain deliberate, narrow, recoverable, and verifiable.

```mermaid
flowchart LR
    A["Source .xlsx<br/>read only"] --> B["Rust workbook analysis"]
    C["Saved semantic profile<br/>headers, not paths"] --> B
    D["Destination .xlsx<br/>read during analysis"] --> B
    B --> E["Exact / possible / unmatched review"]
    E --> F{"Human approval<br/>and overwrite consent"}
    F --> G["Fresh analysis at commit time"]
    G --> H["Timestamped destination backup"]
    H --> I["Narrow numeric-cell writes"]
    I --> J["Reopen and verify"]
    J --> K["Success report or backup restoration"]
```

## Component map

<table width="100%">
  <tr><th align="left">Layer</th><th align="left">Technology</th><th align="left">Responsibility</th></tr>
  <tr><td>Desktop shell</td><td>Tauri 2</td><td>Windowing, native dialogs, resource packaging, and command boundary.</td></tr>
  <tr><td>Safety engine</td><td>Rust</td><td>Profiles, workbook inspection, matching, duplicate checks, backups, writes, and verification.</td></tr>
  <tr><td>Workbook engine</td><td>umya-spreadsheet 3.0.1</td><td>Read and modify modern Excel <code>.xlsx</code> packages.</td></tr>
  <tr><td>User interface</td><td>TypeScript + Vite</td><td>Guided setup, review state, consent gates, results, and built-in help.</td></tr>
  <tr><td>Validation</td><td>Cargo tests + Vitest + GitHub Actions</td><td>Engine rules, UI decision logic, builds, and platform packaging.</td></tr>
</table>

## Trust boundaries

- Workbook contents are untrusted input.
- The frontend cannot supply arbitrary source marks during commit; the backend re-analyzes the selected files.
- Possible matches are not included unless the user selects them individually.
- Existing destination values require explicit consent before replacement.
- Profiles store semantic configuration but never workbook paths, identities, or marks.
- The source workbook has no save operation in the transfer pipeline.

## Storage

Profiles are serialized to the operating system’s local application-configuration directory. Backups are created next to the destination in `.remap_backups`. No REMAP server, account system, analytics endpoint, or cloud database is involved.

## Release architecture

A tag matching `v*` starts platform-native builds on GitHub-hosted Windows, macOS, and Linux runners. The workflow assembles installers and standalone packages, calculates SHA-256 checksums, and publishes a GitHub Release after all platform jobs succeed.
