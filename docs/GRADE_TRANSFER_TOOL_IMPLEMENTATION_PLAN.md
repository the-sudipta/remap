# {{APP_NAME}} — Implementation & Build Plan
### Offline Cross-Gradebook Mark Transfer Tool — Windows · macOS · Linux

> **Branding placeholder notice:** This document intentionally contains no product name or logo. Wherever `{{APP_NAME}}` appears, substitute the final product name once the user supplies it. Wherever `{{APP_NAME_KEBAB}}` appears, use the kebab-case (`lowercase-with-dashes`) form of that name for package identifiers and folder names. See **Section 0.2 — Branding Integration Instructions** for the exact list of files this touches.

---

## 0. Read This First

### 0.1 Orientation for whoever picks this up
This document is self-contained. It assumes zero prior context — no memory of any conversation, no access to any other file. Everything needed to build, test, and ship the tool from a clean machine is here. If you are Codex (or any other coding agent) opening only this file, you have everything you need to start Phase 0 immediately (Section 16).

**The problem this tool solves (canonical statement):** An instructor maintains a master student list per course in one Excel workbook (the **Source** workbook — referred to throughout as "copy from"), which is never allowed to lose rows, even for students who later drop the course. Separately, at grading time, the instructor downloads or maintains a second, official grade-submission workbook (the **Destination** workbook — "copy to"), which only lists currently-enrolled students and has a blank column waiting for one specific mark (e.g., Midterm total, or Final total). Today the instructor manually finds each student in the Destination sheet, searches for that same student in the Source sheet, reads the correct mark, and types it into the Destination sheet by hand. This is slow and error-prone. The tool automates exactly this lookup-and-copy action — nothing more, nothing less — and writes the result into the Destination file exactly as if a careful human had typed it in, saved, and closed the file.

### 0.2 Branding integration instructions
Once the user supplies a product name and a source icon image, replace `{{APP_NAME}}` and wire the icon into these exact locations. This list is the authoritative checklist for Phase 7 (Section 16).

| Location | What to do |
|---|---|
| `package.json` → `name` | kebab-case `{{APP_NAME_KEBAB}}` |
| `src-tauri/Cargo.toml` → `[package] name` | kebab-case `{{APP_NAME_KEBAB}}` |
| `src-tauri/tauri.conf.json` → `productName` | Display form `{{APP_NAME}}` |
| `src-tauri/tauri.conf.json` → `identifier` | Reverse-domain form, e.g. `com.{{author}}.{{APP_NAME_KEBAB}}` |
| `src-tauri/tauri.conf.json` → `app.windows[0].title` | `{{APP_NAME}}` |
| `src-tauri/icons/` | Run `npm run tauri icon path/to/source-icon.png` — this auto-generates every required size/format (`.ico`, `.icns`, PNG set) from one source image. Do this once the user supplies the source icon. |
| Frontend `<title>` tag and header/About panel | `{{APP_NAME}}` |
| `README.md` title | `{{APP_NAME}}` |
| Installer output filenames (auto-derived by Tauri from `productName`) | No manual action needed once `productName` is set |

Until branding is supplied, use `{{APP_NAME}}` = **"Mark Transfer Tool"** as a working placeholder everywhere above, so the app is fully runnable and testable before the final name arrives.

---

## 1. Overview

**What it is:** A small, offline, native desktop application that copies a single mark column from one Excel workbook into the correct rows of a second Excel workbook, matching students between the two files by a configurable identity column (typically Student ID). It writes only the target cells; every other cell, sheet, formula, and formatting element in the Destination file is left byte-for-byte equivalent to what it was before, except where the tool intentionally wrote a new value.

**Who it's for:** Primarily the instructor described in Section 0.1, who repeats this exact task at least twice per course per semester (Midterm, Final) across multiple sections. Secondarily, any instructor or administrator anywhere who separately maintains a superset roster and must periodically populate an official, narrower grade-submission sheet from it — this is a generic academic administration pattern, not AIUB-specific, so the tool is built with no hard-coded institutional assumptions.

**Why it exists:** The manual process — find student in Sheet B, search same student in Sheet A, copy value back to Sheet B, repeat per student, repeat per term — is exactly the kind of repetitive, visually-verified, low-abstraction data entry task that is both tedious and, per the error-rate research in Section 2, measurably risky to do by hand at scale.

**What was added beyond the literal request, and why.** The original request (as given by the user) specified: two files, one sheet each, one source mark column, one destination mark column, and reusable saved settings. Building this **correctly** requires a few additions that were not explicitly stated but are necessary for the tool to actually work and to be safe to use on real grades. These are treated as settled design decisions in this document, not open questions:

1. **A matching key column must be configured for each file** (Source key column, Destination key column) — the tool cannot "search the student" without knowing which column identifies a student. Student ID is recommended over Name (see Section 9 rationale).
2. **Multiple named, saved profiles, not one global setting** — the same instructor will reuse this tool for Midterm marks, Final marks, and different sections, each with different column layouts. One profile is not enough to make "configure once, reuse forever" true in practice.
3. **A mandatory review-and-confirm step before anything is written** — with real grades on the line, the tool never silently writes a value it is not certain about.
4. **An automatic backup of the Destination file before every write** — a one-line, zero-friction undo safety net.
5. **Duplicate-key detection as a blocking pre-flight check** — if two rows in either file share the same key, the tool refuses to guess and tells the user exactly which rows conflict.

Section 16 (Codex Roadmap) implements all of the above from Phase 1 onward; none of it is optional scope creep — each item is required for the literal goal ("the software must fulfill my goal perfectly") to actually hold under real-world data.

---

## 2. Literature Review

Spreadsheets are the dominant medium for exactly this kind of academic record-keeping, and the research on manual spreadsheet data entry is unambiguous about its risk profile. Panko's foundational survey of spreadsheet error studies found that trained developers are typically only 96–99% accurate when entering data into individual cells, and that across four systematic field studies of over 300 real operational spreadsheets, every single study found non-trivial error rates, with roughly 40% or more of spreadsheets found to contain at least one error even on simple, low-ambiguity tasks (Panko, 1998). Applied to this tool's exact use case — an instructor manually re-typing dozens of marks per class, per term, across a career — a 1–6% per-cell error rate is not a hypothetical risk; it is the expected outcome of continuing the manual process. This is the core empirical justification for building the tool at all, and specifically for treating write accuracy (Section 10) as the design's central constraint rather than a secondary concern.

The tool's non-technical, no-formula configuration approach follows a lineage of research into end-user-facing automation for exactly this class of spreadsheet task. Gulwani's Flash Fill work demonstrated that a system can learn a within-cell string transformation purely from a handful of input–output examples the user provides by demonstration, requiring no formula-writing or programming knowledge from the end user (Gulwani, 2011). That work targets intra-sheet, intra-cell string transformations; it does not address cross-workbook, row-matched value transposition, which is the problem this tool solves — but its core usability premise (configure by pointing and clicking on real data, not by writing formulas or macros) directly informs the click-to-select preview-grid configuration flow specified in Section 11.

Matching a row in one file to a row in another file by a shared identifying attribute is a formal, well-studied problem: record linkage. Fellegi and Sunter's founding theoretical treatment frames every candidate pairing between two files as one of exactly three outcomes — a confident **link**, a confident **non-link**, or an uncertain **possible link** requiring human ("clerical") review — and shows this trichotomy is the decision rule that is optimal with respect to a fixed, stipulated error tolerance, rather than an arbitrary convenience (Fellegi & Sunter, 1969). This is not a decorative citation: it is the direct theoretical basis for the three-way `Linked` / `PossibleLink` / `NonLink` classification implemented in Section 10, and specifically for the rule that a possible link is a fact to be shown to the instructor, never a fact the tool acts on by itself. Where approximate (non-exact) comparison between two identifying strings is needed at all — for example, an optional fallback when a Student ID column is not reliably present — the specific similarity function used (Jaro–Winkler string similarity) originates from work extending the Fellegi–Sunter framework's string-comparison component for exactly this kind of name-matching task (Winkler, 1988).

Finally, the decision to build this as a fully offline, locally-executing desktop tool rather than a cloud service is grounded in the local-first software framework, which argues that software handling a person's own data should not depend on continuous connectivity or a third-party server to remain usable, and should give the user full, permanent ownership and access to their own files regardless of any vendor's continued operation (Kleppmann, Wiggins, van Hardenberg, & McGranaghan, 2019). For a tool that touches official student grade records, this property is not a nicety: it means the tool keeps working, unmodified, on a machine with no internet connection, with no account, and with no dependency on any server Anthropic, the university, or anyone else operates.

---

## 3. Research Gap

Four categories of existing approach were considered against this exact task — matching rows between two independently-maintained Excel workbooks and transposing one column's value, repeatably, offline:

1. **Manual formulas (`VLOOKUP` / `INDEX`+`MATCH`)** — the standard non-technical solution. It requires the user to understand lookup-formula syntax, it permanently alters the Destination file by inserting live formulas (which break if either file is later renamed, moved, or resaved with different column positions), and per Section 2's error-rate research, manual formula construction is itself a well-documented source of spreadsheet error, not a mitigation of it.
2. **Excel/VBA macros** — solves repeatability, but is locked to Windows with Microsoft Excel installed, is not portable to the instructor's other machines, requires macro-security exceptions that most institutional IT policies discourage, and is not open, versionable, source-controlled code in the sense the rest of this Hub's tools are.
3. **General programming-by-example spreadsheet tools** (Flash Fill and its research descendants, Section 2) — solve the "no formulas required" usability goal, but operate *within* a single sheet on string transformations; none address the specific cross-file, record-matched, persisted-configuration transposition problem.
4. **General-purpose scripting** (a one-off Python/`openpyxl` or `pandas` script) — technically capable, but requires coding literacy the tool is explicitly meant to remove from the workflow, and typically has no persistent, reusable, GUI-driven configuration — the user re-specifies columns and paths in code every time, which is precisely the tedium this tool exists to eliminate.

**The gap:** there is no lightweight, offline, cross-platform, non-technical tool that treats "populate an official grade sheet from a maintained master roster" as what it structurally is — a record-linkage problem between two files — surfaces linkage uncertainty to the human rather than resolving it silently, and separates *one-time schema configuration* from *routine, low-friction, repeated execution* via a persisted, named profile.

This gap is solvable by specification and implementation alone: it requires no new machine-learning model, no training data, no human-subjects study, and no novel algorithmic research — only correct application of established record-linkage theory (Section 2) to a well-scoped desktop engineering problem. That makes it a gap addressable by Claude's architecture-and-algorithm specification (this document) and Codex's implementation (Section 16) individually, with no dependency on capabilities outside either.

---

## 4. Novelty

Relative to the four alternatives in Section 3, this tool's contribution is the combination of three specific, individually-small design choices, none of which is present together in any of the existing approaches:

1. **Record linkage, not lookup formulas, as the underlying model.** By explicitly implementing the Fellegi & Sunter (1969) link / possible-link / non-link trichotomy (Section 10) instead of a single silent match-or-fail rule, the tool is able to guarantee that no mark is ever written against an uncertain identity match without a human confirming it first — a correctness guarantee that `VLOOKUP`-based approaches do not provide, since a formula either returns *a* value (right or wrong) or an error, with no intermediate "ask a human" state.
2. **Persisted, named configuration profiles decoupled from file paths.** The profile stores *schema* (which columns, which sheet, which matching rule) but never a file path — file selection happens at run time via native file dialogs (Section 11). This is what makes "configure once, then just pick two files forever after" actually true across a semester where file names and download locations change every time but column layout does not.
3. **Native, format-preserving read-modify-write on the real `.xlsx` file**, via a pure-Rust workbook engine that parses and re-serializes the full OOXML structure rather than regenerating the file from a blank template (Section 6). This is what delivers the user's literal requirement — the Destination file, opened afterward, looks exactly as if a human had typed the values in by hand and saved — without any Excel installation, VBA, or cloud round-trip, consistent with the local-first principles in Section 2.

No claim is made that this tool is a candidate for a standalone research publication; it is a practical productivity tool. If ever written up, the honest framing would be a short tools/demo note on applying record-linkage theory to a common, previously-informal desktop workflow — not a flagship result.

---

## 5. Architecture

### 5.1 Component diagram

```mermaid
flowchart TB
    subgraph UI["Webview Frontend — vanilla HTML/CSS/JS"]
        W1[First-Run / Edit Profile Wizard]
        W2[Returning-User: Pick Profile + 2 Files]
        W3[Review & Confirm Screen]
        W4[Result Screen]
    end

    subgraph RUST["Rust Backend — Tauri Commands"]
        C1[list_sheet_names]
        C2[preview_sheet]
        C3[list_profiles / save_profile / delete_profile]
        C4[dry_run_match]
        C5[commit_transfer]
    end

    subgraph ENGINES["Core Engines"]
        E1[Excel Engine\n umya-spreadsheet]
        E2[Matching Engine\n exact + strsim fallback]
        E3[Config Store\n tauri-plugin-store, JSON]
        E4[Backup Manager]
    end

    subgraph OS["OS Integration"]
        D1[tauri-plugin-dialog\nnative Open/Save pickers]
        FS[(Filesystem:\nSource .xlsx, Dest .xlsx,\n.transfer_backups/)]
    end

    W1 --> C1 & C2 & C3
    W2 --> D1
    W2 --> C1 & C4
    W3 --> C5
    C1 --> E1
    C2 --> E1
    C4 --> E1
    C4 --> E2
    C5 --> E1
    C5 --> E4
    C3 --> E3
    E1 <--> FS
    E4 --> FS
    E3 --> FS
```

### 5.2 Data flow — returning-user happy path

```mermaid
flowchart LR
    A[Pick saved profile] --> B[Native dialog:\npick Source file]
    B --> C[Native dialog:\npick Destination file]
    C --> D{More than 1 sheet\nin either file?}
    D -- yes --> E[Quick confirm/change\nsheet dropdown]
    D -- no --> F
    E --> F[dry_run_match:\nread both files,\nrun matching engine]
    F --> G[Review screen:\nLinked / Possible / Unmatched]
    G --> H{User clicks\nConfirm & Write}
    H -- yes --> I[Backup Destination file]
    I --> J[Write confirmed cells only]
    J --> K[Result screen:\ncounts + backup path +\nOpen Folder button]
    H -- cancel --> A
```

### 5.3 Why this shape
- **All Excel parsing and all writes happen in Rust**, never in the webview/JS layer. This keeps the one genuinely precision-critical part of the system (Section 10) in a single, unit-testable, statically-typed place, and matches this Hub's established principle of keeping sensitive/critical logic out of client-side code (previously applied to API keys; applied here to data-integrity logic instead).
- **`dry_run_match` and `commit_transfer` are separate commands.** `dry_run_match` never opens the Destination file in write mode. This is a hard architectural guarantee, not a runtime check: the write path physically cannot execute before the human has seen and confirmed the Review screen, because the frontend only ever calls `commit_transfer` from the "Confirm & Write" button handler.
- **The Source file is never opened in write mode anywhere in the codebase.** The master roster the user must never lose data from is structurally protected, not just protected by convention.

---

## 6. Tech Stack

| Layer | Choice | Version (pin exactly) | Why |
|---|---|---|---|
| Language | Rust | ≥ 1.88.0 (edition 2021) | Matches this Hub's standard offline-desktop stack; single static binary per OS; MSRV driven by `umya-spreadsheet` — reconfirm at build time against the pinned crate version's docs.rs page, since crate MSRVs shift between releases. |
| App shell | Tauri | 2.10.x | Current stable major (v2.10.1 confirmed at time of writing). Cross-platform (Windows/macOS/Linux) from one codebase; small binary size vs. Electron; matches Hub convention. |
| Excel engine | `umya-spreadsheet` | `3.0.1` | The **only** pure-Rust crate that both reads and writes existing `.xlsx` files while preserving unrelated content/styling — see rejected alternatives below. **Note:** version 3.x renamed most `get_*`-prefixed methods (e.g. `get_cell_mut` → `cell_mut`, `get_sheet_by_name_mut` → `sheet_by_name_mut`) relative to 2.x. Pin `3.0.1` exactly and write code against that version's docs.rs page — do not copy method names from older blog posts or Stack Overflow answers without checking. |
| Config persistence | `tauri-plugin-store` | `2.4.x` | Official Tauri plugin; simple persistent JSON key-value store — appropriate for "a handful of named profiles," see Section 9 rationale against SQLite. |
| Native file dialogs | `tauri-plugin-dialog` | `2.4.x`+ | Official Tauri plugin for native Open/Save file pickers on all three target OSes. |
| Fuzzy string matching | `strsim` | `0.11.1` | Provides `jaro_winkler()`, normalized 0.0–1.0. Used only as the opt-in fallback described in Section 10. |
| Serialization | `serde` + `serde_json` | latest stable | Standard Rust serialization for the Profile and TransferReport schemas (Section 9, Section 10). |
| Timestamps | `chrono` | latest stable | Backup filename timestamping (Section 10.4). |
| IDs | `uuid` (`v4` feature) | latest stable | Profile IDs. |
| Frontend | Vanilla HTML/CSS/JS, scaffolded via Vite (`create-tauri-app` vanilla-ts template) | — | Matches Hub's "Vanilla JS" standard; no framework overhead for a UI this size. |
| Frontend test runner | `vitest` | latest stable | Unit tests for wizard state-machine logic (Section 12). |

### Rejected alternatives (and why)
- **`rust_xlsxwriter`** — explicitly write-only; its own documentation states it "cannot be used to modify an existing file." Disqualifying, since the entire point is editing an existing Destination file in place.
- **`calamine`** alone — excellent, fast, pure-Rust reader (2.5–4x faster bulk reads than `umya-spreadsheet` per independent benchmarking), but read-only with no write capability at all, and does not parse formatting/style information. Not usable for the write-back half of the task under any configuration.
- **A hybrid of `calamine` (read) + `umya-spreadsheet` (write)** — considered and rejected in favor of using `umya-spreadsheet` alone for *both* read and write. Gradebook files in this tool's real use case are small (tens to a few hundred rows); `calamine`'s bulk-read speed advantage is irrelevant at that scale, while using two different parsing libraries risks subtle inconsistencies in how each interprets a given cell's type — not worth the risk for negligible performance gain here.
- **Headless LibreOffice automation** (driving `soffice --headless` with a macro) — would guarantee near-perfect fidelity but adds an external, separately-installed dependency, contradicting the "offline, easy to use" single-installer goal. Kept as a documented fallback (Section 16, Phase 0) only if the Phase 0 fidelity spike shows `umya-spreadsheet` is insufficient.
- **Electron** — heavier runtime, larger installer, contradicts this Hub's established lightweight offline-desktop convention (Tauri + Rust).
- **Python + `openpyxl`/`pandas` as a script** — requires the end user to have a Python environment and to edit code to reconfigure, exactly the tedium this tool exists to remove; also inconsistent with distributing one clean cross-platform installer.

---

## 7. File / Folder Structure

```
{{APP_NAME_KEBAB}}/
├── src/                              # Frontend (vanilla HTML/CSS/JS via Vite)
│   ├── index.html
│   ├── main.ts                       # App entry, wizard state machine
│   ├── style.css
│   ├── screens/
│   │   ├── profile-wizard.ts         # New/Edit profile: file load, preview grid, click-to-select
│   │   ├── run-picker.ts             # Returning-user: pick profile + 2 files
│   │   ├── review-confirm.ts         # Linked / Possible-link / Unmatched review table
│   │   └── result.ts                 # Post-write summary
│   └── lib/
│       ├── tauri-bridge.ts           # Thin wrapper around invoke() calls to Rust commands
│       └── types.ts                  # TS mirrors of the Rust Profile / TransferReport structs
│
├── src-tauri/                        # Rust backend
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── icons/                        # Populated by `tauri icon` once branding is supplied
│   ├── src/
│   │   ├── main.rs                   # Tauri app bootstrap, command registration
│   │   ├── commands.rs               # #[tauri::command] functions (Section 9's API surface)
│   │   ├── excel_engine.rs           # umya-spreadsheet read/write/preview wrappers
│   │   ├── matching.rs               # normalize_key, match_rows, column-letter helpers (Section 10)
│   │   ├── profile.rs                # Profile struct, load/save via tauri-plugin-store
│   │   ├── backup.rs                 # create_backup()
│   │   └── report.rs                 # TransferReport struct
│   └── tests/
│       ├── matching_tests.rs         # Unit tests: exact match, fuzzy match, duplicate keys, empties
│       └── fixtures/                 # Small sample .xlsx files used by tests (see Section 12)
│
├── package.json
├── vite.config.ts
└── README.md                         # Short human-facing README; this plan is the deep reference
```

---

## 8. Setup & Run Instructions

Run in order, on a clean machine, once branding placeholders (Section 0.2) are either filled in or left at their default.

```bash
# 1. Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update stable

# 2. Install Node.js LTS (needed for the Tauri CLI / Vite tooling only — the
#    shipped app has no Node.js runtime dependency, it is a native binary)

# 3. Scaffold the project (once)
npm create tauri-app@latest {{APP_NAME_KEBAB}} -- --template vanilla-ts
cd {{APP_NAME_KEBAB}}

# 4. Add the two official plugins
npm run tauri add store
npm run tauri add dialog

# 5. Add Rust dependencies (exact pins per Section 6)
cd src-tauri
cargo add umya-spreadsheet@3.0.1
cargo add strsim@0.11.1
cargo add chrono
cargo add serde --features derive
cargo add serde_json
cargo add uuid --features v4
cd ..

# 6. Frontend test runner
npm install -D vitest

# 7. Run in development mode (hot reload, all three OSes)
npm run tauri dev

# 8. Build a production installer for the CURRENT OS only
npm run tauri build
```

**Platform prerequisites** (verify against Tauri's official prerequisites page, `https://v2.tauri.app/start/prerequisites/`, since exact package names drift):
- **Windows:** WebView2 runtime (pre-installed on current Windows 10/11; Tauri bundles a bootstrapper if missing).
- **macOS:** Xcode Command Line Tools (`xcode-select --install`).
- **Linux:** `webkit2gtk` and standard GTK build dependencies for the distro in use.

Building installers for **all three OSes** from a single machine is not generally supported by Tauri — each native installer must be built on (or via CI for) its target OS. See Section 13 for the recommended GitHub Actions approach, which matches this Hub's existing use of GitHub Actions elsewhere.

---

## 9. Configuration & Profile Data Model

### 9.1 Why a JSON key-value store instead of SQLite
This Hub's default for structured local data is `rusqlite` (established in other tools). This tool deliberately departs from that default: the persisted data is a small, flat list of named profiles (expected: single digits to low tens of entries), with no relational structure, no foreign keys, and no querying more complex than "list all" and "get by id." `tauri-plugin-store`'s JSON-file key-value store is a better-fit, lower-overhead match for that shape of data. **This is a flagged, intentional deviation from the established SQLite convention, not an oversight.**

### 9.2 Why match by Student ID, not by Name, by default
Names collide (multiple students can share a name) and vary in formatting (middle names, spacing, transliteration spelling) in ways that IDs, being unique institutional identifiers, do not. The profile schema supports Name-based fuzzy matching only as an explicit opt-in fallback (Section 10), never as the default.

### 9.3 Profile JSON schema

```json
{
  "schema_version": 1,
  "profiles": [
    {
      "id": "b3c1b0a0-... (uuid v4)",
      "name": "Midterm — Section A",
      "created_at": "2026-08-04T10:00:00Z",
      "updated_at": "2026-08-04T10:00:00Z",
      "last_used_at": null,
      "source": {
        "sheet_name": null,
        "header_row": 1,
        "key_column": "B",
        "mark_column": "F"
      },
      "destination": {
        "sheet_name": "Grades",
        "header_row": 1,
        "key_column": "C",
        "mark_column": "H"
      },
      "matching": {
        "mode": "exact",
        "fuzzy_threshold": 0.92
      }
    }
  ]
}
```

Field notes:
- `source.sheet_name` / `destination.sheet_name`: `null` means "auto — file has exactly one sheet." If a stored value no longer exists in a freshly-loaded file (sheet renamed), the UI must force a re-pick, never silently fall back to the first sheet.
- `key_column` / `mark_column`: stored as spreadsheet-style column letters (`"B"`, `"AA"`) for human-readability in the stored JSON and in any debugging; converted to a 1-indexed integer at the point of use (Section 10.1).
- `matching.mode`: `"exact"` (default) or `"exact_then_fuzzy"`. Fuzzy is always a fallback attempted only after an exact match fails — never a replacement for it.

Stored under a single `tauri-plugin-store` key, e.g. `store.set("profiles", <the JSON above>)`, in a file such as `profiles.json` in the OS-appropriate app config directory (resolved via Tauri's path APIs, not hard-coded).

---

## 10. Matching & Write-Back Algorithm

This is the precision-critical core of the tool. Reference implementation below is illustrative Rust; Codex must verify exact `umya-spreadsheet` method names against the pinned `3.0.1` docs.rs page before finalizing (see the version-rename note in Section 6).

### 10.1 Column-letter conversion (needed everywhere; a classic off-by-one source)

```rust
/// "A" -> 1, "B" -> 2, ..., "Z" -> 26, "AA" -> 27, ...
fn column_letters_to_index(letters: &str) -> u32 {
    letters.chars().fold(0u32, |acc, c| {
        acc * 26 + (c.to_ascii_uppercase() as u32 - 'A' as u32 + 1)
    })
}
```

### 10.2 Key normalization

A recurring real-world failure mode in this exact task: the same Student ID is stored as text in one file and as a number in the other (e.g. `"20-42822-1"` vs. a numeric roll number that Excel silently renders as `421` in one file and `421.0` in another). All keys — from both files — must pass through the same normalization before comparison, or exact matches will silently fail.

```rust
enum CellValue { Text(String), Number(f64), Empty }

/// Normalizes any cell value into a single comparable string form.
fn normalize_key(raw: &CellValue) -> String {
    let s = match raw {
        CellValue::Text(s) => s.clone(),
        CellValue::Number(n) => {
            // Render whole numbers without a trailing ".0"
            if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{n}") }
        }
        CellValue::Empty => String::new(),
    };
    s.trim()
     .split_whitespace()
     .collect::<Vec<_>>()
     .join(" ")
     .to_uppercase()
}
```

### 10.3 Pre-flight duplicate-key check (blocking — runs before any matching)

If the same normalized key appears on two or more rows within *either* file, the tool cannot know which row is correct and must not guess. This check runs first and, if it finds duplicates, the Review screen shows them as blocking errors with row numbers, and disables "Confirm & Write" until the user either fixes the source data or acknowledges by resolving it outside the tool.

```rust
fn find_duplicate_keys(keys: &[(usize, String)]) -> Vec<(String, Vec<usize>)> {
    use std::collections::HashMap;
    let mut seen: HashMap<String, Vec<usize>> = HashMap::new();
    for (row, key) in keys {
        if key.is_empty() { continue; } // blank keys are reported separately, not as "duplicates"
        seen.entry(key.clone()).or_default().push(*row);
    }
    seen.into_iter().filter(|(_, rows)| rows.len() > 1).collect()
}
```

### 10.4 Matching engine — Fellegi–Sunter-style three-way classification

```rust
enum MatchResult {
    Linked      { dest_row: usize, source_row: usize },
    PossibleLink{ dest_row: usize, source_row: usize, score: f64 }, // requires explicit user confirmation
    NonLink     { dest_row: usize },                                 // no match — reported, never guessed
}

fn match_rows(
    source_keys: &[(usize, String)],
    dest_keys:   &[(usize, String)],
    fuzzy_enabled: bool,
    fuzzy_threshold: f64, // default 0.92
) -> Vec<MatchResult> {
    use std::collections::HashMap;
    let index: HashMap<&str, usize> =
        source_keys.iter().map(|(row, key)| (key.as_str(), *row)).collect();
    // Note: pre-flight check in 10.3 guarantees no duplicate keys reach this point.

    dest_keys.iter().map(|(dest_row, dest_key)| {
        if dest_key.is_empty() { return MatchResult::NonLink { dest_row: *dest_row }; }
        if let Some(&source_row) = index.get(dest_key.as_str()) {
            return MatchResult::Linked { dest_row: *dest_row, source_row };
        }
        if fuzzy_enabled {
            let best = source_keys.iter()
                .map(|(row, key)| (*row, strsim::jaro_winkler(dest_key, key)))
                .filter(|(_, score)| *score >= fuzzy_threshold)
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            if let Some((source_row, score)) = best {
                return MatchResult::PossibleLink { dest_row: *dest_row, source_row, score };
            }
        }
        MatchResult::NonLink { dest_row: *dest_row }
    }).collect()
}
```

**UI contract for the three outcomes (implemented in Section 11):**
- `Linked` → shown in the Review screen, pre-checked, written automatically on confirm.
- `PossibleLink` → shown with the two candidate names/keys side by side and the similarity score; **unchecked by default**; the user must explicitly check each one individually to include it in the write. No "accept all" bulk action.
- `NonLink` → shown as an informational list ("N destination rows had no match — resolve manually"); the tool takes no further action on these.

### 10.5 Backup before write

```rust
fn create_backup(dest_path: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let dir = dest_path.parent().unwrap_or_else(|| std::path::Path::new("."))
                        .join(".transfer_backups");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem = dest_path.file_stem().unwrap_or_default().to_string_lossy();
    let ext  = dest_path.extension().unwrap_or_default().to_string_lossy();
    let ts   = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let backup_path = dir.join(format!("{stem}.backup-{ts}.{ext}"));
    std::fs::copy(dest_path, &backup_path).map_err(|e| e.to_string())?;
    Ok(backup_path)
}
```

### 10.6 Write-back (touches only confirmed cells; nothing else in the file is opened for modification)

```rust
fn apply_marks(
    dest_book: &mut umya_spreadsheet::Spreadsheet,
    dest_sheet_name: &str,
    dest_mark_col: u32,
    confirmed: &[(u32 /* dest_row, 1-indexed */, f64 /* mark value */)],
) -> Result<usize, String> {
    let sheet = dest_book.sheet_by_name_mut(dest_sheet_name)
        .ok_or_else(|| format!("Sheet '{dest_sheet_name}' not found"))?;
    for (row, value) in confirmed {
        // IMPORTANT: verify against docs.rs/umya-spreadsheet/3.0.1 which setter
        // preserves the cell's NUMERIC type (not a text string) — writing marks
        // as text would silently break any pre-existing SUM/AVERAGE formulas
        // elsewhere in the destination sheet. Confirm in Phase 0 (Section 16).
        sheet.cell_mut((dest_mark_col, *row)).set_value_number(*value);
    }
    Ok(confirmed.len())
}
```

### 10.7 TransferReport (returned by both `dry_run_match` and `commit_transfer`)

```json
{
  "run_at": "2026-08-04T10:22:00Z",
  "profile_id": "b3c1b0a0-...",
  "source_path": "<selected-file>/roster.xlsx",
  "dest_path": "<selected-file>/grades_official.xlsx",
  "backup_path": null,
  "linked_count": 42,
  "possible_link_count": 2,
  "non_link_count": 1,
  "duplicate_source_keys": [],
  "duplicate_dest_keys": [],
  "details": {
    "linked":         [{ "dest_row": 5,  "key": "20-12345-1", "mark": 78 }],
    "possible_links": [{ "dest_row": 9,  "dest_key": "MD RAHMAN", "best_source_key": "MOHAMMAD RAHMAN", "score": 0.93 }],
    "non_links":      [{ "dest_row": 14, "dest_key": "20-99999-1" }]
  }
}
```
`backup_path` is `null` from `dry_run_match` (nothing written yet) and populated by `commit_transfer`.

---

## 11. UI / UX Flow

### 11.1 Screen 1 — New/Edit Profile Wizard (first run, or "Manage Profiles")
1. Native "Open File" dialog (via `tauri-plugin-dialog`) to load a **sample** Source file.
2. If it has more than one sheet, show a dropdown to pick one; if exactly one, skip straight to step 3.
3. Render a read-only preview grid (first ~15 rows) returned by `preview_sheet`. Column headers are clickable.
4. User clicks the column header that contains Student ID → highlighted, labeled "Source key column." User clicks the column header with the marks to copy → labeled "Source mark column."
5. Repeat steps 1–4 for a sample Destination file (key column, mark column).
6. User names the profile (e.g., "Midterm — Section A") and saves. Stored via `save_profile`.

### 11.2 Screen 2 — Returning-User Run
1. Dropdown of saved profiles (most-recently-used first, via `last_used_at`).
2. Two native "Open File" buttons: "Source file" / "Destination file." No column configuration shown here — that's what the profile already captured.
3. If either file's detected sheet list doesn't match what the profile expects (renamed sheet, or now has multiple sheets where before it had one), a small inline dropdown appears to confirm/change — never silently guessed.
4. "Continue" triggers `dry_run_match`.

### 11.3 Screen 3 — Review & Confirm (the safety gate)
Three sections, always in this order:
1. **Duplicate-key errors** (if any) — red, blocking. "Confirm & Write" is disabled until resolved outside the tool and the user re-runs.
2. **Linked** (green) — count, pre-checked, collapsed by default with an "expand to inspect" option.
3. **Possible Links** (amber) — every row expanded by default, each with its own checkbox, unchecked by default, showing both candidate keys and the similarity score.
4. **Unmatched in Destination** (grey/informational) — listed for the user's own manual follow-up; the tool does not act on these.

"Confirm & Write" is the only button anywhere in the app that can trigger `commit_transfer`.

### 11.4 Screen 4 — Result
Counts of what was written, the exact backup file path created, and an "Open containing folder" button (via the OS file-reveal API) so the user can immediately open the Destination file and see the marks in place.

### 11.5 Visual direction (placeholder until branding lands)
Neutral palette until the user's name/logo determine final colors: near-black ink text on off-white background, one accent color (default: a calm blue) reserved solely for primary actions ("Confirm & Write," "Continue"), generous whitespace, a monospace font for any displayed spreadsheet cell values (so columns of numbers visually align, reinforcing the "just like Excel" feel), and a single humanizing touch: a small animated checkmark on the Result screen. Swap the accent color and add the logo mark to the header once branding is supplied — no structural changes needed.

---

## 12. Testing

| Layer | Tool | Covers |
|---|---|---|
| Rust unit tests | `cargo test` | `normalize_key` (text/number/whitespace/case cases), `column_letters_to_index` (A, Z, AA, AZ, BA boundary cases), `find_duplicate_keys`, `match_rows` (exact match, fuzzy match above/below threshold, no match, empty key) |
| Rust integration test | `cargo test` + fixture `.xlsx` files | **Fidelity test (critical):** create/obtain a sample `.xlsx` with rich formatting (bold headers, cell fill colors, a merged-cell title row, a `SUM` formula in an untouched column, frozen header row), run the full read→match→write pipeline against it, then reopen and assert (a) the target cell's value changed to the expected mark, (b) every other cell's value, style, and formula is byte-for-byte/structurally unchanged, (c) the file opens without a "repair" prompt in real Excel or LibreOffice. |
| Frontend unit tests | `vitest` | Wizard state-machine transitions (file loaded → sheet picked → columns picked → profile saved), Review-screen checkbox state logic (possible-links default unchecked, duplicate errors block the confirm button). |
| Manual QA checklist (once, before first real use) | Human | Open the written Destination file in real Microsoft Excel (not just LibreOffice) on the actual target OS the user will use, confirm no corruption warning, confirm existing formulas elsewhere in the file still calculate correctly, confirm the written marks are numeric (participate correctly in `=AVERAGE()` if the user adds one). |

**[MASTER] action required for realistic testing:** supply 2–3 real (anonymized if needed) sample `.xlsx` files representative of the actual AIUB roster and grade-submission formatting — merged header cells, letterhead rows, embedded logos, exact column layouts. Codex cannot fabricate realistic institutional formatting quirks and the fidelity test in this section is only as good as the realism of its fixtures.

---

## 13. Deployment

`cargo tauri build` (or `npm run tauri build`) produces, per OS it runs on:
- **Windows:** `.msi` and/or NSIS `.exe` installer.
- **macOS:** `.app` bundle + `.dmg`.
- **Linux:** `.deb` and/or `.AppImage`.

**Cross-OS building is not officially supported from a single machine** — each installer type is generally built on (or for) its own target OS. Since the user is unlikely to have direct hands-on access to a Mac, the recommended path is a GitHub Actions matrix build using the official `tauri-apps/tauri-action`, producing all three installers from one push, matching this Hub's existing GitHub Actions usage (heartbeat cron precedent from the Instructor Management System project). Skeleton (verify exact action version/syntax against `https://github.com/tauri-apps/tauri-action` at build time, since this is not independently re-verified in this session):

```yaml
name: build-installers
on:
  push:
    tags: ["v*"]
jobs:
  build:
    strategy:
      matrix:
        os: [windows-latest, macos-latest, ubuntu-latest]
    runs-on: ${{ '{{ matrix.os }}' }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-action@stable   # or actions-rs/toolchain — verify current recommended action
      - uses: actions/setup-node@v4
        with: { node-version: 20 }
      - run: npm install
      - uses: tauri-apps/tauri-action@v0   # verify current major version
        env:
          GITHUB_TOKEN: ${{ '{{ secrets.GITHUB_TOKEN }}' }}
```

**Code signing is explicitly out of scope for v1** (Section 14) — unsigned installers will trigger Windows SmartScreen and macOS Gatekeeper "unknown publisher" warnings on first launch. This is expected, not a bug; users click through once.

---

## 14. Known Issues / Open TODOs

| # | Item | Status |
|---|---|---|
| 1 | Product name and logo not yet supplied | **Blocking Phase 7 only** — everything else is buildable and testable now with the placeholder name. |
| 2 | Tool supports `.xlsx` only, not legacy binary `.xls` | **Needs confirmation from Master:** verify the actual downloaded/maintained files from AIUB's portal and Master's own roster are genuinely `.xlsx`, not the older `.xls` format — `umya-spreadsheet` does not read or write `.xls`. If any source is `.xls`, an explicit "Save As `.xlsx`" step (in Excel/LibreOffice) is required before use, or a conversion step must be added to the plan. |
| 3 | Round-trip fidelity on complex formatting (merged cells, conditional formatting, embedded images in letterhead-style sheets) | Not yet empirically verified against `umya-spreadsheet` 3.0.1 on Master's real file formats — gated by the Phase 0 spike (Section 16). If it fails, the documented fallback is headless LibreOffice macro automation (Section 6). |
| 4 | No code signing | Deferred — costs money, not required for the tool to function, only affects first-launch OS warnings. |
| 5 | Large files (thousands of rows) | Not the target use case (typical class sizes are tens to a few hundred students); `umya-spreadsheet` is measurably slower than `calamine` for bulk reads but this is irrelevant at expected scale. |
| 6 | Duplicate-key rows block the run rather than auto-resolving | By design (Section 10.3), not a bug — listed here so it isn't mistaken for one during QA. |

---

## 15. Changelog

- **2026-08-04 — v0.1 (this document):** Initial implementation plan drafted from the original workflow description. Added and documented as settled decisions: matching-key-column concept, multi-profile persistence, Fellegi–Sunter-style link/possible-link/non-link classification with mandatory human review of any non-exact match, pre-write automatic backup, duplicate-key pre-flight blocking check. Branding intentionally deferred — see Section 0.2.

---

## 16. Codex Implementation Roadmap

Tags: **[CODEX]** = executable autonomously. **[MASTER]** = requires the human (real sample files, a physical target machine, a purchasing/branding decision).

### Phase 0 — Feasibility Spike (do this before anything else)
- [CODEX] Scaffold a throwaway Rust binary (not the full Tauri app yet) that depends only on `umya-spreadsheet = "3.0.1"`.
- [CODEX] Open any sample `.xlsx` with rich formatting (bold text, a fill color, a merged cell, a `SUM` formula, a frozen header row) — a synthetic test file is fine for this phase if a real one isn't yet available — write a value into one plain cell, save, and reopen to verify: the target cell changed; every other cell's value/style/formula is unchanged; the file opens cleanly in real Excel/LibreOffice with no repair prompt; the written numeric value is stored as a number, not text.
- [CODEX] Confirm the exact 3.0.1 method names for: reading a workbook, listing sheet names, reading a cell value by (col,row), writing a cell value by (col,row) as a number, and saving. Record the confirmed names at the top of `excel_engine.rs` as a comment, since Section 6/10 reference names that must be verified against the live docs.rs page for this pinned version.
- **Definition of Done:** a passing, checked-in test in `src-tauri/tests/` that asserts all four fidelity properties above against a fixture file. If any property fails, stop and flag it — do not proceed to Phase 1 until either it passes or the LibreOffice-automation fallback (Section 6) has been substituted and re-validated.
- [MASTER] Confirm actual file format (`.xlsx` vs `.xls`) of real Source/Destination files (Known Issue #2).

### Phase 1 — Project Scaffold + Excel Engine Core
- [CODEX] Run Section 8's setup commands to produce the full Tauri project skeleton matching Section 7's folder structure.
- [CODEX] Implement `excel_engine.rs`: open workbook, `list_sheet_names`, `preview_sheet` (first ~15 rows as `Vec<Vec<String>>` plus a best-guess header row index), get-cell-value, set-cell-value-as-number, save.
- **Definition of Done:** `list_sheet_names` and `preview_sheet` exposed as working `#[tauri::command]`s, manually callable from the Tauri dev console against a real file.

### Phase 2 — Config / Profile Persistence
- [CODEX] Implement `profile.rs` per Section 9's schema; wire up `tauri-plugin-store`; implement `list_profiles`, `save_profile`, `delete_profile` commands.
- **Definition of Done:** a profile created, saved, app fully closed and reopened, and the profile is still listed — proves persistence, not just in-memory state.

### Phase 3 — Matching Engine + Unit Tests
- [CODEX] Implement `matching.rs` exactly per Section 10.1–10.4.
- [CODEX] Write the full `cargo test` suite from Section 12's "Rust unit tests" row.
- **Definition of Done:** all listed unit test cases pass, including the boundary cases (`"AZ"` → 52, `"BA"` → 53 for column conversion; a fuzzy score exactly at the threshold; an empty key never matching anything).

### Phase 4 — Frontend: Profile Wizard
- [CODEX] Build Screen 1 (Section 11.1): file-load dialogs, sheet-picker dropdown, clickable preview grid, profile naming and save.
- **Definition of Done:** a user can go from zero to a saved profile using only the UI, no manual JSON editing.

### Phase 5 — Frontend: Run + Review/Confirm
- [CODEX] Build Screens 2 and 3 (Sections 11.2–11.3), wired to `dry_run_match`.
- **Definition of Done:** running against Phase 0's fixture file produces a Review screen showing correct Linked/Possible/Unmatched/Duplicate categorization, and the "Confirm & Write" button is provably disabled whenever a duplicate-key error is present.

### Phase 6 — Backup, Write-Back, Result Screen
- [CODEX] Implement `backup.rs` (Section 10.5), wire `commit_transfer` (Section 10.6) to only ever be callable from the confirmed Review screen, build Screen 4 (Section 11.4).
- **Definition of Done:** end-to-end run against Phase 0's fixture — confirm produces a timestamped backup file, writes only the confirmed cells, and the Result screen's counts match the Review screen's counts exactly.

### Phase 7 — Branding Integration + Packaging
- [MASTER] Supply final product name and a source logo image.
- [CODEX] Apply Section 0.2's full checklist. Run `npm run tauri icon`.
- [CODEX] Set up the GitHub Actions workflow from Section 13; produce a tagged release with all three installers.
- [MASTER] Download and smoke-test the installer on at least the Windows machine actually used day-to-day.
- **Definition of Done:** a GitHub Release exists with working `.msi`/`.exe`, `.dmg`, and `.deb`/`.AppImage` artifacts attached.

### Phase 8 — Real-Data Validation + Polish
- [MASTER] Supply the real (anonymized if needed) sample files referenced in Section 12.
- [CODEX] Re-run the Phase 0 fidelity test against these real files specifically, not just the synthetic fixture. Fix any format-specific edge case this surfaces.
- [CODEX] Full manual QA pass per Section 12's checklist, opening the result in real Microsoft Excel.
- **Definition of Done:** a full Midterm-style run against real (or realistic) data, written file opened in actual Excel by [MASTER], marks confirmed correct and existing formulas/formatting elsewhere in the file confirmed untouched.

---

## References

Fellegi, I. P., & Sunter, A. B. (1969). A theory for record linkage. *Journal of the American Statistical Association, 64*(328), 1183–1210. https://doi.org/10.1080/01621459.1969.10501049

Gulwani, S. (2011). Automating string processing in spreadsheets using input-output examples. In *Proceedings of the 38th ACM SIGPLAN-SIGACT Symposium on Principles of Programming Languages (POPL '11)* (pp. 317–330). ACM. https://doi.org/10.1145/1926385.1926423

Kleppmann, M., Wiggins, A., van Hardenberg, P., & McGranaghan, M. (2019). Local-first software: You own your data, in spite of the cloud. In *Proceedings of the 2019 ACM SIGPLAN International Symposium on New Ideas, New Paradigms, and Reflections on Programming and Software (Onward! '19)* (pp. 154–178). ACM.

Panko, R. R. (1998). What we know about spreadsheet errors. *Journal of Organizational and End User Computing, 10*(2), 15–21. https://doi.org/10.4018/joeuc.1998040102

Winkler, W. E. (1988). Using the EM algorithm for weight computation in the Fellegi-Sunter model of record linkage. In *Proceedings of the Section on Survey Research Methods* (pp. 667–671). American Statistical Association.
