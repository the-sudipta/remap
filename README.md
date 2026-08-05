<div align="center">
  <br/>
  <img src="assets/branding/remap-icon-transparent-v4.png" width="190" alt="REMAP — an R-shaped source spreadsheet transferring a highlighted row to an M-shaped destination spreadsheet" />
  <h1>REMAP</h1>
  <p><strong>Move the right marks to the right students—without trusting filenames, column letters, or row positions.</strong></p>
  <p>A beautiful, local-first desktop companion for safe Excel mark transfer.</p>
  <p>
    <a href="https://github.com/the-sudipta/remap/actions/workflows/ci.yml"><img alt="Continuous integration" src="https://github.com/the-sudipta/remap/actions/workflows/ci.yml/badge.svg" /></a>
    <img alt="Version 0.1.0" src="https://img.shields.io/badge/version-0.1.0-6d4aff?style=flat-square" />
    <img alt="Source-visible proprietary licence" src="https://img.shields.io/badge/source-visible%20proprietary-071a3d?style=flat-square" />
    <img alt="Official app free for permitted academic use" src="https://img.shields.io/badge/official%20app-free%20academic%20use-16a085?style=flat-square" />
  </p>
  <p>
    <img alt="Rust 1.88 or later" src="https://img.shields.io/badge/Rust-1.88%2B-f06a35?logo=rust&logoColor=white&style=flat-square" />
    <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white&style=flat-square" />
    <img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-5.7-3178c6?logo=typescript&logoColor=white&style=flat-square" />
    <img alt="Excel xlsx" src="https://img.shields.io/badge/Excel-.xlsx-217346?logo=microsoftexcel&logoColor=white&style=flat-square" />
  </p>
  <p>
    <img alt="Windows" src="https://img.shields.io/badge/Windows-ready-0078d4?logo=windows11&logoColor=white&style=flat-square" />
    <img alt="macOS" src="https://img.shields.io/badge/macOS-ready-111111?logo=apple&logoColor=white&style=flat-square" />
    <img alt="Linux" src="https://img.shields.io/badge/Linux-ready-fcc624?logo=linux&logoColor=111&style=flat-square" />
    <img alt="Offline processing" src="https://img.shields.io/badge/processing-100%25%20local-31a36f?style=flat-square" />
    <img alt="No telemetry" src="https://img.shields.io/badge/telemetry-none-31a36f?style=flat-square" />
  </p>
  <p>
    <a href="#-download-remap">Download</a> ·
    <a href="#-from-two-messy-sheets-to-one-safe-result">How it works</a> ·
    <a href="docs/USER_GUIDE.md">English + বাংলা guide</a> ·
    <a href="website/index.html">Interactive showcase</a> ·
    <a href="FUNDING.md">Fund the mission</a>
  </p>
  <br/>
</div>

---

<p align="center">
  <a href="website/index.html"><img src="docs/assets/remap-showcase-hero.png" width="100%" alt="REMAP interactive showcase: Marks move. Mistakes don't." /></a>
  <br/><sub><strong>Explore it:</strong> match shuffled students, move the spreadsheet-chaos slider, inspect six safety gates, estimate repetitive handling, and switch language or theme.</sub>
</p>

## The spreadsheet problem nobody should have to solve twice

Your working spreadsheet may be called `Working Marks — Section J.xlsx`. The official template may be called `Official Midterm Submission.xlsx`. One can have 12 columns and the other 27. `MT Total` might be in column **N** today and somewhere else next semester. Students may appear in a completely different order.

REMAP ignores those fragile positions. You teach it the **meaning** once:

> Match `Student ID` in Source → `Student ID` in Destination, then copy `MT Total` → `Mark`.

Next time, filenames, column letters, extra columns, and row order may change. If the configured header names remain present and unambiguous, REMAP can find them again.

<table width="100%">
  <tr>
    <td align="center"><h3>2</h3><strong>workbooks</strong><br/><sub>Source + Destination</sub></td>
    <td align="center"><h3>0</h3><strong>cloud uploads</strong><br/><sub>workbooks stay local</sub></td>
    <td align="center"><h3>1</h3><strong>backup before writing</strong><br/><sub>timestamped and recoverable</sub></td>
    <td align="center"><h3>0</h3><strong>auto-approved fuzzy links</strong><br/><sub>every possible match needs a person</sub></td>
  </tr>
  <tr>
    <td align="center"><h3>3</h3><strong>desktop platforms</strong><br/><sub>Windows · macOS · Linux</sub></td>
    <td align="center"><h3>16</h3><strong>validation cases</strong><br/><sub>10 Rust + 4 UI + 2 opt-in real-pair*</sub></td>
    <td align="center"><h3>0</h3><strong>Source writes</strong><br/><sub>the engine has no Source save path</sub></td>
    <td align="center"><h3>100%</h3><strong>post-write checking</strong><br/><sub>every intended value is reopened and verified</sub></td>
  </tr>
</table>

<sub>*Current pre-release validation inventory. The two representative-workbook tests are opt-in, operate on temporary copies, and never place private workbook data in the repository or CI.</sub>

## ✨ From two messy sheets to one safe result

<table width="100%">
  <tr>
    <th width="20%" align="left">Step</th>
    <th width="32%" align="left">You do</th>
    <th width="48%" align="left">REMAP makes visible</th>
  </tr>
  <tr>
    <td><strong>1 · Teach once</strong></td>
    <td>Choose representative Source and Destination files and select the meaningful header names.</td>
    <td>A reusable profile that remembers headers and matching settings—never old workbook paths or student records.</td>
  </tr>
  <tr>
    <td><strong>2 · Choose files</strong></td>
    <td>Select this run’s Source and Destination `.xlsx` workbooks.</td>
    <td>Clear file roles and a guard that prevents selecting the same file twice.</td>
  </tr>
  <tr>
    <td><strong>3 · Analyze</strong></td>
    <td>Click <em>Analyze & review</em>. Nothing is written yet.</td>
    <td>Exact matches, possible matches, unmatched rows, duplicates, marks, and existing Destination values.</td>
  </tr>
  <tr>
    <td><strong>4 · Decide</strong></td>
    <td>Inspect results, individually include any possible links, and explicitly allow required overwrites.</td>
    <td>A human-controlled write set. Suggestions never become decisions by themselves.</td>
  </tr>
  <tr>
    <td><strong>5 · Protect & write</strong></td>
    <td>Confirm the final safety gate.</td>
    <td>A fresh backend analysis, timestamped backup, narrow numeric-cell writes, reopen, and verification.</td>
  </tr>
</table>

## 🛡️ Designed for consequential data

<table width="100%">
  <tr>
    <td width="33%"><strong>Meaning over position</strong><br/>Header names replace hard-coded column letters. Student keys replace row-number assumptions.</td>
    <td width="33%"><strong>Uncertainty stays visible</strong><br/>Optional similar-key suggestions are unchecked by default. Duplicate nonblank keys block the run.</td>
    <td width="34%"><strong>Existing work is respected</strong><br/>Pre-filled Destination cells are shown and cannot be replaced without explicit consent.</td>
  </tr>
  <tr>
    <td><strong>Source stays read-only</strong><br/>The transfer pipeline contains no Source save operation.</td>
    <td><strong>Destination gets a safety copy</strong><br/>Every write begins with a timestamped backup beside the Destination.</td>
    <td><strong>Success must be proven</strong><br/>REMAP reopens the saved workbook and verifies intended values; failure triggers restoration.</td>
  </tr>
  <tr>
    <td><strong>Profiles are privacy-minimal</strong><br/>They store header names and settings—not paths, identities, rows, or marks.</td>
    <td><strong>No REMAP cloud</strong><br/>No account, analytics, telemetry, or internet connection is required for workbook processing.</td>
    <td><strong>Backend re-analysis</strong><br/>The final write set is rebuilt from the files, preventing the interface from injecting unreviewed marks.</td>
  </tr>
</table>

## 📥 Download REMAP

Open [**GitHub Releases**](https://github.com/the-sudipta/remap/releases), choose your platform, and verify the published SHA-256 checksum before installation. Installable downloads will appear there after the first tagged release.

<table width="100%">
  <tr>
    <th width="18%" align="left">Platform</th>
    <th width="32%" align="left">Recommended download</th>
    <th width="25%" align="left">Standalone option</th>
    <th width="25%" align="left">What to expect</th>
  </tr>
  <tr>
    <td><strong>Windows</strong></td>
    <td>NSIS <code>.exe</code> installer or <code>.msi</code></td>
    <td>Portable <code>.exe</code></td>
    <td>Windows 10/11; WebView2 may be installed by Windows.</td>
  </tr>
  <tr>
    <td><strong>macOS</strong></td>
    <td><code>.dmg</code> for Apple Silicon or Intel</td>
    <td>Zipped standalone <code>.app</code></td>
    <td>Choose the package matching your Mac processor.</td>
  </tr>
  <tr>
    <td><strong>Linux</strong></td>
    <td><code>.deb</code> or <code>.AppImage</code></td>
    <td>Standalone <code>.tar.gz</code> binary</td>
    <td>Desktop integration and WebKit dependencies vary by distribution.</td>
  </tr>
</table>

> **Pre-release signing notice:** Version 0.1 packages may be unsigned, so Windows SmartScreen or macOS Gatekeeper can show an unknown-publisher warning. Download only from this repository’s Releases page and compare the checksum. Funding code signing is one of the project’s immediate sponsorship goals.

### Five-minute first run

1. Install or open REMAP.
2. Go to **Profiles** → **Create profile**.
3. Load one representative Source and Destination `.xlsx` file.
4. Select each worksheet and header: Source key, Source mark, Destination key, and Destination mark.
5. Save the profile, return to **Transfer**, and choose the current two files.
6. Select **Analyze & review**. Resolve duplicate errors outside REMAP and carefully review possible links.
7. Confirm any necessary overwrite, then select **Back up & write**.

For a gentle bilingual walkthrough, read the [English + বাংলা User Guide](docs/USER_GUIDE.md). If you forget everything later, REMAP’s own **Guide** tab explains the workflow again.

## 🎓 Built for faculty—and useful anywhere careful remapping matters

REMAP begins with university assessment sheets because that is where a wrong cell can affect a real person. The same design ideas—semantic headers, visible uncertainty, approval, backup, and verification—can inform safer tools for other administrative spreadsheets too.

<table width="100%">
  <tr>
    <td width="25%"><strong>Faculty members</strong><br/>Move quiz, lab, midterm, or assignment totals into changing official templates.</td>
    <td width="25%"><strong>Academic administrators</strong><br/>Reduce repetitive positional copying while retaining human review.</td>
    <td width="25%"><strong>Researchers</strong><br/>Study human-in-the-loop linkage, usable safety, and local-first data tooling.</td>
    <td width="25%"><strong>Tool builders</strong><br/>Explore a concrete safety architecture for consequential spreadsheet transformations.</td>
  </tr>
</table>

## 🚀 A product today, a research platform tomorrow

REMAP demonstrates how much careful engineering hides behind a “simple” copy operation: semantic schema discovery, identity linkage, uncertainty review, duplicate defence, numeric fidelity, workbook preservation, recoverable writes, accessible explanation, native packaging, and cross-platform release automation.

The next stage can become a rigorous programme of research into dependable educational software, explainable record linkage, human–computer interaction, accessibility, and privacy-preserving local tools.

<table width="100%">
  <tr>
    <td width="50%"><h3>Fund the product</h3>Support code signing, independent accessibility/security reviews, multilingual onboarding, expanded workbook-fidelity testing, and sustainable releases.<br/><br/><a href="FUNDING.md"><strong>Explore sponsorship →</strong></a></td>
    <td width="50%"><h3>Partner on the research</h3>Collaborate through a research grant, doctoral studentship, industrial research programme, ethical study environment, or domain mentorship.<br/><br/><a href="docs/INDUSTRIAL_PHD_PROSPECTUS.md"><strong>Read the research prospectus →</strong></a></td>
  </tr>
</table>

> REMAP currently claims no sponsor, grant, institutional affiliation, or funded doctoral position. The invitation is genuine; the claims remain transparent.

## 🧩 Technology and architecture

<table width="100%">
  <tr><th width="24%" align="left">Layer</th><th width="28%" align="left">Choice</th><th width="48%" align="left">Why it belongs</th></tr>
  <tr><td>Native safety engine</td><td>Rust 2021 · Rust 1.88+</td><td>Strong types, explicit error paths, and narrow filesystem/write boundaries.</td></tr>
  <tr><td>Desktop application</td><td>Tauri 2</td><td>Small native shell with platform dialogs and cross-platform packaging.</td></tr>
  <tr><td>Workbook handling</td><td>umya-spreadsheet 3.0.1</td><td>Pinned `.xlsx` read/modify/write implementation tested for numeric-cell fidelity.</td></tr>
  <tr><td>Interface</td><td>TypeScript 5.7 + Vite 6</td><td>Fast, guided UI without a heavyweight component framework.</td></tr>
  <tr><td>Quality gates</td><td>Cargo · Clippy · Vitest · GitHub Actions</td><td>Engine rules, decision-state logic, production builds, and native platform bundles.</td></tr>
</table>

Read the [architecture](docs/ARCHITECTURE.md), [development guide](docs/DEVELOPMENT.md), [implementation plan](docs/GRADE_TRANSFER_TOOL_IMPLEMENTATION_PLAN.md), and [release process](docs/RELEASING.md).

## 🧪 Authorised development

REMAP is source-visible proprietary software. You must obtain written permission before compiling, running, modifying, or reusing the source. Authorised contributors can validate a checkout with:

```bash
npm ci
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CLA.md](CLA.md) before preparing a contribution. Never commit or attach real student records, grades, institutional exports, workbooks, backups, credentials, or private local paths.

## 📚 Project library

<table width="100%">
  <tr><td width="25%"><a href="docs/USER_GUIDE.md"><strong>User Guide</strong></a><br/>English + বাংলা, from first profile to verified write.</td><td width="25%"><a href="docs/FAQ.md"><strong>FAQ</strong></a><br/>Short answers about files, columns, privacy, backups, and licensing.</td><td width="25%"><a href="ROADMAP.md"><strong>Roadmap</strong></a><br/>Current release, accessibility, research, and pilot direction.</td><td width="25%"><a href="FUNDING.md"><strong>Funding</strong></a><br/>Sponsorship and research partnership opportunities.</td></tr>
  <tr><td><a href="PRIVACY.md"><strong>Privacy</strong></a><br/>What REMAP processes and stores locally.</td><td><a href="RESPONSIBLE_USE.md"><strong>Responsible Use</strong></a><br/>Human responsibility for academic records.</td><td><a href="SECURITY.md"><strong>Security</strong></a><br/>Supported versions and private reporting.</td><td><a href="SUPPORT.md"><strong>Support</strong></a><br/>Public-safe reporting and enquiry routes.</td></tr>
  <tr><td><a href="LICENSE"><strong>Source License</strong></a><br/>Publicly visible, all rights reserved.</td><td><a href="EULA.md"><strong>Application EULA</strong></a><br/>Limited authorised use of official binaries.</td><td><a href="COMMERCIAL-LICENSING.md"><strong>Commercial Licensing</strong></a><br/>Institutional, hosted, and commercial permission.</td><td><a href="THIRD_PARTY_NOTICES.md"><strong>Third-party Notices</strong></a><br/>Direct dependency licence inventory.</td></tr>
</table>

## ⚖️ License and citation

The REMAP repository is **publicly viewable but not open source**. Copyright is reserved. You may not compile, execute, copy, modify, redistribute, host, commercialise, or reuse the source without explicit written permission, except for rights GitHub itself necessarily provides through its Terms of Service. Official binary releases may be used only under [EULA.md](EULA.md). See [LICENSE](LICENSE) for the controlling source terms.

If you reference an authorised REMAP release in published work, cite the metadata in [CITATION.cff](CITATION.cff).

<br/>
<div align="center">
  <img src="assets/branding/remap-icon-transparent-v4.png" width="72" alt="REMAP icon" />
  <p><strong>REMAP</strong> · Safer spreadsheet work, one deliberate cell at a time.</p>
  <p>
    <a href="https://github.com/the-sudipta/remap/releases">Download</a> ·
    <a href="https://github.com/the-sudipta/remap/issues">Issues</a> ·
    <a href="FUNDING.md">Support the mission</a>
  </p>
</div>
