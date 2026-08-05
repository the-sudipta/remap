import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";
import iconUrl from "../assets/branding/remap-icon-transparent-v4.png";
import { canCommit, selectedOverwriteCount, selectedWriteCount } from "./model";
import type {
  Profile,
  SheetPreview,
  TransferReport,
  TransferRequest,
  WorkbookMapping,
} from "./types";
import "./style.css";

type Tab = "transfer" | "profiles" | "guide";
type Role = "source" | "destination";

interface PickedFile {
  path: string;
  sheets: string[];
  selectedSheet: string;
}

interface SampleState extends PickedFile {
  preview: SheetPreview | null;
}

const emptyMapping = (): WorkbookMapping => ({
  sheetName: null,
  headerRowHint: null,
  keyHeader: "",
  valueHeader: "",
  nameHeader: null,
});

const blankProfile = (): Profile => ({
  schemaVersion: 1,
  id: "",
  name: "",
  createdAt: "",
  updatedAt: "",
  lastUsedAt: null,
  source: emptyMapping(),
  destination: emptyMapping(),
  matching: { mode: "exact", fuzzyThreshold: 0.92 },
});

const state = {
  tab: "transfer" as Tab,
  profiles: [] as Profile[],
  selectedProfileId: "",
  source: null as PickedFile | null,
  destination: null as PickedFile | null,
  report: null as TransferReport | null,
  result: null as TransferReport | null,
  selectedPossibleRows: new Set<number>(),
  overwriteConfirmed: false,
  editor: null as Profile | null,
  sourceSample: null as SampleState | null,
  destinationSample: null as SampleState | null,
  busy: false,
  status: "",
  error: "",
};

const app = document.querySelector<HTMLDivElement>("#app") as HTMLDivElement;
if (!app) throw new Error("REMAP could not find its application container.");
const runningInTauri = "__TAURI_INTERNALS__" in window;

function esc(value: unknown): string {
  return String(value ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

function selectedProfile(): Profile | undefined {
  return state.profiles.find((profile) => profile.id === state.selectedProfileId);
}

function setBusy(status: string): void {
  state.busy = true;
  state.status = status;
  state.error = "";
  render();
}

function finishBusy(): void {
  state.busy = false;
  state.status = "";
  render();
}

function showError(error: unknown): void {
  state.busy = false;
  state.status = "";
  state.error = typeof error === "string" ? error : error instanceof Error ? error.message : String(error);
  render();
}

function render(): void {
  app.innerHTML = `
    <div class="app-shell">
      <aside class="sidebar">
        <button class="brand" data-tab="transfer" aria-label="Go to Transfer">
          <span class="brand-mark"><img src="${iconUrl}" alt="" /></span>
          <span><strong>REMAP</strong><small>Safe Mark Transfer</small></span>
        </button>
        <nav aria-label="Main navigation">
          ${navButton("transfer", "Transfer", "Move marks safely", transferIcon())}
          ${navButton("profiles", "Profiles", "Remember column names", profileIcon())}
          ${navButton("guide", "Guide", "What to do and why", guideIcon())}
        </nav>
        <div class="privacy-card">
          <span class="privacy-dot"></span>
          <div><strong>100% offline</strong><small>Your grade files stay on this computer.</small></div>
        </div>
        <div class="sidebar-footer">REMAP v0.1.0</div>
      </aside>
      <main class="main-area">
        <header class="topbar">
          <div>${pageHeading()}</div>
          <div class="safety-pill" title="REMAP analyzes before writing and creates a backup before every change.">${shieldIcon()} Protected workflow</div>
        </header>
        ${state.error ? `<div class="notice error-notice" role="alert"><strong>REMAP stopped safely.</strong><span>${esc(state.error)}</span><button class="icon-button" id="dismiss-error" aria-label="Dismiss error">×</button></div>` : ""}
        ${state.busy ? `<div class="working"><span class="spinner"></span><div><strong>${esc(state.status)}</strong><small>Please keep REMAP open. Your Source file will never be changed.</small></div></div>` : ""}
        <section class="page-content ${state.busy ? "is-busy" : ""}">
          ${state.tab === "transfer" ? renderTransfer() : state.tab === "profiles" ? renderProfiles() : renderGuide()}
        </section>
      </main>
    </div>`;
  bindCommonEvents();
  if (state.tab === "transfer") bindTransferEvents();
  if (state.tab === "profiles") bindProfileEvents();
}

function navButton(tab: Tab, label: string, caption: string, icon: string): string {
  return `<button class="nav-item ${state.tab === tab ? "active" : ""}" data-tab="${tab}">${icon}<span><strong>${label}</strong><small>${caption}</small></span></button>`;
}

function pageHeading(): string {
  const headings: Record<Tab, [string, string]> = {
    transfer: [state.result ? "Transfer complete" : state.report ? "Review before writing" : "Transfer marks", "Match by identity, never by row position."],
    profiles: [state.editor ? "Set up a profile" : "Saved profiles", "Teach REMAP the reusable column names once."],
    guide: ["Guide & safety", "Every step explained in plain language."],
  };
  const [title, subtitle] = headings[state.tab];
  return `<h1>${title}</h1><p>${subtitle}</p>`;
}

function renderTransfer(): string {
  if (state.result) return renderResult(state.result);
  if (state.report) return renderReview(state.report);
  if (state.profiles.length === 0) return renderFirstRun();
  const profile = selectedProfile() ?? state.profiles[0];
  return `
    <div class="hero-strip">
      <div><span class="eyebrow">ROUTINE TRANSFER</span><h2>From master marks to the official sheet — accurately.</h2><p>Choose a saved recipe and today’s two Excel files. REMAP finds the right columns by their names, even when file names, column positions, and total column counts are different.</p></div>
      <div class="mini-flow"><span class="sheet-shape source-shape">R</span><span class="flow-arrow">→</span><span class="sheet-shape destination-shape">M</span></div>
    </div>
    <div class="steps-line"><span class="active"><b>1</b> Choose & inspect</span><i></i><span><b>2</b> Review matches</span><i></i><span><b>3</b> Write & verify</span></div>
    <div class="section-label"><span>1</span><div><h3>Choose the saved profile</h3><p>A profile remembers header names — never old file locations.</p></div></div>
    <div class="profile-picker-grid">
      ${state.profiles.map((item) => profileChoice(item, item.id === profile?.id)).join("")}
      <button class="add-profile-card" id="add-profile"><span>＋</span><strong>New profile</strong><small>Set up another assessment</small></button>
    </div>
    ${profile ? `<div class="profile-explainer">${infoIcon()} <span><strong>${esc(profile.name)}</strong> will match <code>${esc(profile.source.keyHeader)}</code> → <code>${esc(profile.destination.keyHeader)}</code> and copy <code>${esc(profile.source.valueHeader)}</code> → <code>${esc(profile.destination.valueHeader)}</code>.</span></div>` : ""}
    <div class="section-label spacing-top"><span>2</span><div><h3>Choose today’s files</h3><p>The files may have completely different names. Select the master file on the left and the file to fill on the right.</p></div></div>
    <div class="file-grid">
      ${fileCard("source", state.source, "SOURCE · COPY FROM", "Master marks workbook", "REMAP reads this file only. It is never edited.")}
      <div class="between-files">${arrowIcon()}<small>Marks flow<br/>this way</small></div>
      ${fileCard("destination", state.destination, "DESTINATION · COPY TO", "Official workbook to fill", "REMAP backs this up before writing.")}
    </div>
    <div class="analyze-panel">
      <div>${sparkIcon()}<span><strong>Nothing changes during analysis.</strong><small>You will see every exact, possible, and unmatched row before REMAP can write.</small></span></div>
      <button class="primary-button" id="analyze" ${!profile || !state.source || !state.destination ? "disabled" : ""}>Analyze & review ${rightIcon()}</button>
    </div>`;
}

function renderFirstRun(): string {
  return `<div class="empty-state">
    <div class="empty-illustration"><img src="${iconUrl}" alt="REMAP spreadsheet transfer symbol" /></div>
    <span class="eyebrow">WELCOME TO REMAP</span>
    <h2>Let’s make your first safe transfer profile.</h2>
    <p>A profile teaches REMAP which <em>header names</em> identify students and marks. You do this once; later, file names and column positions can change without breaking the profile.</p>
    <button class="primary-button large" id="first-profile">Create my first profile ${rightIcon()}</button>
    <div class="three-promises"><span>${eyeIcon()} Preview first</span><span>${shieldIcon()} Backup always</span><span>${lockIcon()} Offline only</span></div>
  </div>`;
}

function profileChoice(profile: Profile, selected: boolean): string {
  return `<button class="profile-choice ${selected ? "selected" : ""}" data-profile-id="${esc(profile.id)}">
    <span class="profile-symbol">${esc(profile.name.slice(0, 1).toUpperCase())}</span>
    <span><strong>${esc(profile.name)}</strong><small>${esc(profile.source.valueHeader)} → ${esc(profile.destination.valueHeader)}</small></span>
    <span class="radio-dot"></span>
  </button>`;
}

function fileCard(role: Role, file: PickedFile | null, kicker: string, title: string, help: string): string {
  return `<article class="file-card ${file ? "has-file" : ""}">
    <div class="file-card-head"><span class="file-badge ${role}">${role === "source" ? "R" : "M"}</span><span><small>${kicker}</small><strong>${title}</strong></span></div>
    ${file ? `<div class="chosen-file">${fileIcon()}<span><strong title="${esc(file.path)}">${esc(fileName(file.path))}</strong><small>${esc(file.path)}</small></span><span class="check-badge">✓</span></div>
      ${file.sheets.length > 1 ? `<label class="field compact"><span>Worksheet <button class="help-dot" title="Choose the sheet containing the configured headers." type="button">?</button></span><select id="${role}-sheet">${file.sheets.map((sheet) => `<option ${sheet === file.selectedSheet ? "selected" : ""}>${esc(sheet)}</option>`).join("")}</select></label>` : `<div class="single-sheet">Worksheet: <strong>${esc(file.selectedSheet)}</strong></div>`}
      <button class="secondary-button full" data-pick="${role}">Choose a different file</button>`
      : `<button class="file-drop" data-pick="${role}">${uploadIcon()}<strong>Choose .xlsx file</strong><small>Click to browse this computer</small></button>`}
    <p class="file-help">${role === "source" ? eyeIcon() : shieldIcon()} ${help}</p>
  </article>`;
}

function renderReview(report: TransferReport): string {
  const overwriteCount = selectedOverwriteCount(report, state.selectedPossibleRows);
  const writeCount = selectedWriteCount(report, state.selectedPossibleRows);
  const allowed = canCommit(report, state.selectedPossibleRows, state.overwriteConfirmed);
  return `<div class="review-head">
    <button class="back-button" id="back-to-files">← Change files</button>
    <div class="mapping-proof"><span>${fileIcon()}</span><div><small>Resolved by header names</small><strong>${esc(report.sourceMapping.sheetName)} · ${esc(report.sourceMapping.valueColumnLetter)} → ${esc(report.destinationMapping.sheetName)} · ${esc(report.destinationMapping.valueColumnLetter)}</strong></div></div>
  </div>
  <div class="summary-grid">
    ${summaryCard("exact", report.linkedCount, "Exact matches", "Ready to include", "green")}
    ${summaryCard("possible", report.possibleLinkCount, "Possible matches", "You decide individually", "amber")}
    ${summaryCard("unmatched", report.nonLinkCount, "Unmatched", "Will stay unchanged", "grey")}
    ${summaryCard("write", writeCount, "Selected to write", "Numeric marks only", "blue")}
  </div>
  ${report.isBlocked ? duplicateBlock(report) : ""}
  ${report.warnings.length ? `<div class="notice warning-notice">${infoIcon()}<div><strong>Please notice</strong>${report.warnings.map((warning) => `<p>${esc(warning)}</p>`).join("")}</div></div>` : ""}
  <section class="review-section exact-section">
    <details>
      <summary><span class="review-status green">✓</span><span><strong>${report.linkedCount} exact match${report.linkedCount === 1 ? "" : "es"}</strong><small>Student keys are equal after safe normalization. Included automatically.</small></span><span class="details-action">Inspect rows⌄</span></summary>
      ${linkedTable(report)}
    </details>
  </section>
  ${possibleSection(report)}
  ${unmatchedSection(report)}
  ${overwriteCount > 0 ? `<label class="overwrite-consent ${state.overwriteConfirmed ? "confirmed" : ""}"><input id="overwrite-consent" type="checkbox" ${state.overwriteConfirmed ? "checked" : ""}/><span><strong>I reviewed the ${overwriteCount} existing Destination value${overwriteCount === 1 ? "" : "s"} and allow REMAP to replace ${overwriteCount === 1 ? "it" : "them"}.</strong><small>This explicit confirmation protects already-entered marks from accidental replacement.</small></span></label>` : ""}
  <div class="commit-bar">
    <div>${shieldIcon()}<span><strong>Final safety gate</strong><small>First backup the Destination, then write ${writeCount} cell${writeCount === 1 ? "" : "s"}, then reopen and verify.</small></span></div>
    <button class="primary-button danger-safe" id="commit" ${!allowed ? "disabled" : ""}>Back up & write ${writeCount} mark${writeCount === 1 ? "" : "s"} ${rightIcon()}</button>
  </div>`;
}

function summaryCard(_key: string, count: number, label: string, caption: string, color: string): string {
  return `<div class="summary-card ${color}"><strong>${count}</strong><span><b>${label}</b><small>${caption}</small></span></div>`;
}

function duplicateBlock(report: TransferReport): string {
  const groups = [
    ...report.duplicateSourceKeys.map((item) => ({ ...item, role: "Source" })),
    ...report.duplicateDestinationKeys.map((item) => ({ ...item, role: "Destination" })),
  ];
  return `<div class="blocking-card"><span class="stop-icon">!</span><div><h3>Writing is blocked — duplicate matching keys found</h3><p>One identity points to multiple rows, so REMAP refuses to guess. Fix these rows in Excel, save, then analyze again.</p><ul>${groups.map((item) => `<li><b>${esc(item.role)}</b> · key <code>${esc(item.key)}</code> appears in rows ${item.rows.join(", ")}</li>`).join("")}</ul></div></div>`;
}

function linkedTable(report: TransferReport): string {
  if (!report.details.linked.length) return `<div class="empty-table">No exact matches were found.</div>`;
  return `<div class="table-wrap"><table><thead><tr><th>Key / student</th><th>Source row</th><th>Destination row</th><th>Existing</th><th>New mark</th></tr></thead><tbody>${report.details.linked.map((row) => `<tr><td><strong>${esc(row.key)}</strong><small>${esc(row.name || "Name column not configured")}</small></td><td>${row.sourceRow}</td><td>${row.destinationRow}</td><td class="${row.overwritesExisting ? "will-overwrite" : "muted"}">${row.overwritesExisting ? esc(row.existingValue) : "Blank"}</td><td><mark>${row.mark}</mark></td></tr>`).join("")}</tbody></table></div>`;
}

function possibleSection(report: TransferReport): string {
  if (!report.details.possibleLinks.length) return "";
  return `<section class="review-section possible-section"><div class="review-title"><span class="review-status amber">?</span><span><strong>${report.possibleLinkCount} possible match${report.possibleLinkCount === 1 ? "" : "es"} need your judgment</strong><small>These are unchecked by default. Select only a pair you personally recognize as the same student.</small></span></div><div class="possible-list">${report.details.possibleLinks.map((row) => {
    const checked = state.selectedPossibleRows.has(row.destinationRow);
    return `<label class="possible-row ${checked ? "selected" : ""}"><input class="possible-check" type="checkbox" data-row="${row.destinationRow}" ${checked ? "checked" : ""}/><span class="compare"><span><small>SOURCE · ROW ${row.sourceRow}</small><strong>${esc(row.sourceKey)}</strong><em>${esc(row.sourceName || "No name configured")}</em></span><b>≈</b><span><small>DESTINATION · ROW ${row.destinationRow}</small><strong>${esc(row.destinationKey)}</strong><em>${esc(row.destinationName || "No name configured")}</em></span></span><span class="score"><b>${Math.round(row.score * 100)}%</b><small>similar</small></span><span class="proposed-mark"><small>Mark</small><b>${row.mark}</b></span>${row.overwritesExisting ? `<span class="overwrite-flag">Replaces ${esc(row.existingValue)}</span>` : ""}</label>`;
  }).join("")}</div></section>`;
}

function unmatchedSection(report: TransferReport): string {
  if (!report.details.nonLinks.length) return "";
  return `<section class="review-section unmatched-section"><details><summary><span class="review-status grey">—</span><span><strong>${report.nonLinkCount} unmatched Destination row${report.nonLinkCount === 1 ? "" : "s"}</strong><small>REMAP will leave these cells unchanged for manual follow-up.</small></span><span class="details-action">View rows⌄</span></summary><div class="unmatched-list">${report.details.nonLinks.map((row) => `<div><code>${esc(row.key || "Blank key")}</code><span>${esc(row.name)}</span><small>Row ${row.destinationRow} · ${esc(row.reason)}</small></div>`).join("")}</div></details></section>`;
}

function renderResult(report: TransferReport): string {
  return `<div class="result-screen">
    <div class="success-orbit"><div class="success-check">✓</div><i></i><i></i><i></i></div>
    <span class="eyebrow success">TRANSFER VERIFIED</span>
    <h2>${report.writtenCount} mark${report.writtenCount === 1 ? " was" : "s were"} written successfully.</h2>
    <p>REMAP reopened the Destination and verified every numeric value. Your Source workbook was never modified.</p>
    <div class="result-cards"><div>${fileIcon()}<span><small>DESTINATION UPDATED</small><strong>${esc(fileName(report.destinationPath))}</strong><em>${esc(report.destinationPath)}</em></span></div><div>${shieldIcon()}<span><small>ORIGINAL BACKUP SAVED</small><strong>${esc(fileName(report.backupPath ?? ""))}</strong><em>${esc(report.backupPath ?? "")}</em></span></div></div>
    <div class="result-stats"><span><b>${report.writtenCount}</b>Written</span><span><b>${report.overwriteCount}</b>Replaced</span><span><b>${report.nonLinkCount}</b>Left unchanged</span></div>
    <div class="result-actions"><button class="primary-button" id="open-destination">Open Destination</button>${report.backupPath ? `<button class="secondary-button" id="open-backup">Open safety backup</button>` : ""}<button class="quiet-button" id="new-transfer">Start another transfer</button></div>
  </div>`;
}

function renderProfiles(): string {
  if (state.editor) return renderProfileEditor();
  return `<div class="profiles-intro"><div><span class="eyebrow">REUSABLE RECIPES</span><h2>Profiles remember meaning, not position.</h2><p>For example: “find <code>Student ID</code>, copy <code>MT Total</code>, fill <code>Mark</code>.” If those columns move from B to F next time, REMAP still finds them.</p></div><button class="primary-button" id="create-profile">＋ Create profile</button></div>
  ${state.profiles.length ? `<div class="profiles-list">${state.profiles.map(profileRow).join("")}</div>` : `<div class="small-empty"><span>◎</span><h3>No saved profiles yet</h3><p>Create one using representative Source and Destination files.</p></div>`}`;
}

function profileRow(profile: Profile): string {
  return `<article class="profile-row"><span class="profile-symbol large">${esc(profile.name.slice(0, 1).toUpperCase())}</span><div class="profile-main"><h3>${esc(profile.name)}</h3><p><code>${esc(profile.source.keyHeader)}</code> + <code>${esc(profile.source.valueHeader)}</code> → <code>${esc(profile.destination.keyHeader)}</code> + <code>${esc(profile.destination.valueHeader)}</code></p><small>${profile.matching.mode === "exact" ? "Exact matching only" : `Exact + possible links at ${Math.round(profile.matching.fuzzyThreshold * 100)}%`}</small></div><button class="secondary-button" data-edit-profile="${esc(profile.id)}">Edit</button><button class="delete-button" data-delete-profile="${esc(profile.id)}" title="Delete profile">Delete</button></article>`;
}

function renderProfileEditor(): string {
  const profile = state.editor!;
  return `<div class="editor-head"><button class="back-button" id="cancel-editor">← Saved profiles</button><div class="wizard-steps"><span class="done">1</span><i></i><span class="done">2</span><i></i><span class="active">3</span></div></div>
  <div class="editor-hero"><span class="eyebrow">PROFILE SETUP</span><h2>Show REMAP what each column means.</h2><p>Use sample workbooks with the same header names you expect later. REMAP stores only the names you choose — never the sample file paths or student data.</p></div>
  <div class="editor-grid">
    ${mappingEditor("source", profile.source, state.sourceSample, "SOURCE · COPY FROM", "Which column has the identity, and which has the marks?")}
    ${mappingEditor("destination", profile.destination, state.destinationSample, "DESTINATION · COPY TO", "Which identity column should match, and where should the mark go?")}
  </div>
  <section class="profile-settings">
    <label class="field"><span>Profile name <button class="help-dot" title="Use a name you will recognize later, such as DS Lab J — Midterm." type="button">?</button></span><input id="profile-name" value="${esc(profile.name)}" placeholder="Example: DS Lab J — Midterm" /></label>
    <label class="field"><span>Matching safety</span><select id="matching-mode"><option value="exact" ${profile.matching.mode === "exact" ? "selected" : ""}>Exact Student ID only — recommended</option><option value="exact_then_fuzzy" ${profile.matching.mode === "exact_then_fuzzy" ? "selected" : ""}>Exact first, then show possible text matches</option></select><small>Possible matches are never auto-selected; the user must approve each one.</small></label>
  </section>
  <div class="save-profile-bar"><div>${lockIcon()}<span><strong>Privacy promise</strong><small>Only header names and settings are saved locally. No grades or student rows are stored.</small></span></div><button class="primary-button" id="save-profile">Save profile ${rightIcon()}</button></div>`;
}

function mappingEditor(role: Role, mapping: WorkbookMapping, sample: SampleState | null, kicker: string, question: string): string {
  const headers = sample?.preview?.headers ?? [];
  return `<section class="mapping-editor ${role}"><div class="mapping-title"><span class="file-badge ${role}">${role === "source" ? "R" : "M"}</span><div><small>${kicker}</small><h3>${question}</h3></div></div>
    ${sample ? `<div class="sample-file-row">${fileIcon()}<span><strong>${esc(fileName(sample.path))}</strong><small>Sample is read only</small></span><button class="quiet-button" data-sample="${role}">Change</button></div>${sample.sheets.length > 1 ? `<label class="field compact"><span>Worksheet</span><select id="${role}-sample-sheet">${sample.sheets.map((sheet) => `<option ${sheet === sample.selectedSheet ? "selected" : ""}>${esc(sheet)}</option>`).join("")}</select></label>` : ""}` : `<button class="sample-picker" data-sample="${role}">${uploadIcon()}<strong>Choose a sample .xlsx</strong><small>This lets you select headers visually</small></button>`}
    <div class="mapping-fields">
      ${headerField(role, "key", "Student matching header", "The stable identity shared by both files — normally Student ID.", mapping.keyHeader, headers, false)}
      ${headerField(role, "value", role === "source" ? "Marks to copy" : "Column to fill", role === "source" ? "The numeric mark REMAP should read." : "Only cells under this header can be changed.", mapping.valueHeader, headers, false)}
      ${headerField(role, "name", "Student name (optional)", "Used only to make the review screen easier to recognize.", mapping.nameHeader ?? "", headers, true)}
    </div>
    ${sample?.preview ? previewGrid(sample.preview, mapping) : `<div class="manual-hint">${infoIcon()} You may type exact header names manually, but choosing a sample is easier and avoids spelling mistakes.</div>`}
  </section>`;
}

function headerField(role: Role, kind: string, label: string, help: string, value: string, headers: { label: string }[], optional: boolean): string {
  return `<label class="field"><span>${label} <button type="button" class="help-dot" title="${esc(help)}">?</button></span>${headers.length ? `<select id="${role}-${kind}-header"><option value="">${optional ? "Not used" : "Choose a header…"}</option>${value && !headers.some((header) => header.label === value) ? `<option selected>${esc(value)}</option>` : ""}${headers.map((header) => `<option ${header.label === value ? "selected" : ""}>${esc(header.label)}</option>`).join("")}</select>` : `<input id="${role}-${kind}-header" value="${esc(value)}" placeholder="${optional ? "Optional" : "Type the exact header name"}" />`}<small>${help}</small></label>`;
}

function previewGrid(preview: SheetPreview, mapping: WorkbookMapping): string {
  const maxColumn = Math.min(preview.highestColumn, 12);
  return `<details class="preview-details"><summary>${eyeIcon()} Preview detected header row ${preview.headerRow}<span>Open table⌄</span></summary><div class="preview-wrap"><table class="preview-table"><thead><tr><th>#</th>${Array.from({ length: maxColumn }, (_, index) => `<th>${index + 1}</th>`).join("")}</tr></thead><tbody>${preview.rows.map((row) => `<tr class="${row.rowNumber === preview.headerRow ? "header-row" : ""}"><th>${row.rowNumber}</th>${row.cells.slice(0, maxColumn).map((cell) => `<td class="${cell === mapping.keyHeader ? "key-cell" : cell === mapping.valueHeader ? "value-cell" : ""}" title="${esc(cell)}">${esc(cell)}</td>`).join("")}</tr>`).join("")}</tbody></table></div></details>`;
}

function renderGuide(): string {
  return `<div class="guide-hero"><img src="${iconUrl}" alt=""/><div><span class="eyebrow">PLAIN-LANGUAGE GUIDE</span><h2>REMAP copies the right mark to the right student.</h2><p><b>বাংলায় সহজভাবে:</b> Source file থেকে Student ID মিলিয়ে mark নিয়ে Destination file-এর নির্দিষ্ট column-এ বসাবে। Row number বা column position একই হওয়া লাগবে না।</p></div></div>
  <div class="guide-flow">
    ${guideStep("1", "Create a profile once", "Tell REMAP the header names: which Student ID to match, which mark to copy, and which Destination column to fill.", "একবার column header-এর নামগুলো দেখিয়ে দিন।")}
    ${guideStep("2", "Choose two files each time", "File names, sheet widths, and column positions may change. Header names must remain the same.", "File name বা column position আলাদা হলেও সমস্যা নেই।")}
    ${guideStep("3", "Analyze without changing anything", "REMAP separates exact matches, possible matches, unmatched rows, and duplicate errors.", "Write করার আগে সব match review করতে পারবেন।")}
    ${guideStep("4", "Confirm, back up, write, verify", "Only after your confirmation, REMAP backs up the Destination, writes numeric marks, reopens it, and verifies every value.", "Backup ছাড়া REMAP কখনো Destination edit করবে না।")}
  </div>
  <div class="safety-grid"><article><span>${eyeIcon()}</span><h3>Source is read-only</h3><p>REMAP has no Source save step. It can read marks but cannot intentionally write them back.</p></article><article><span>${shieldIcon()}</span><h3>Duplicates stop the run</h3><p>If one Student ID appears twice, REMAP refuses to guess which row is correct.</p></article><article><span>${lockIcon()}</span><h3>Possible means “ask”</h3><p>Fuzzy candidates start unchecked and require a separate human decision for every row.</p></article><article><span>${fileIcon()}</span><h3>Destination gets a backup</h3><p>The original is copied into a nearby <code>.remap_backups</code> folder before writing.</p></article></div>
  <section class="faq"><h2>Common questions</h2>${faq("Do the two Excel files need the same filename?", "No. Filenames can be completely different on every run.")}${faq("Do both files need the same number of columns?", "No. One may have 16 columns and the other 5. REMAP searches by the configured header names.")}${faq("Must the Student ID column be in the same place?", "No. It can move from column A to H. The name of the header is what matters.")}${faq("Can REMAP change my Source marks file?", "The transfer engine never saves the Source workbook. It only writes confirmed numeric cells in the Destination.")}${faq("What if the header name itself changes?", "Edit the saved profile and choose the new header. REMAP will explain which configured header it could not find.")}</section>`;
}

function guideStep(number: string, title: string, text: string, bn: string): string {
  return `<article><span>${number}</span><div><h3>${title}</h3><p>${text}</p><small>${bn}</small></div></article>`;
}

function faq(question: string, answer: string): string {
  return `<details><summary>${question}<span>＋</span></summary><p>${answer}</p></details>`;
}

function bindCommonEvents(): void {
  document.querySelectorAll<HTMLElement>("[data-tab]").forEach((button) => button.addEventListener("click", () => {
    state.tab = button.dataset.tab as Tab;
    state.error = "";
    render();
  }));
  document.querySelector("#dismiss-error")?.addEventListener("click", () => { state.error = ""; render(); });
}

function bindTransferEvents(): void {
  document.querySelector("#first-profile")?.addEventListener("click", startNewProfile);
  document.querySelector("#add-profile")?.addEventListener("click", startNewProfile);
  document.querySelectorAll<HTMLElement>("[data-profile-id]").forEach((button) => button.addEventListener("click", () => {
    state.selectedProfileId = button.dataset.profileId ?? "";
    state.report = null;
    render();
  }));
  document.querySelectorAll<HTMLElement>("[data-pick]").forEach((button) => button.addEventListener("click", () => void pickTransferFile(button.dataset.pick as Role)));
  bindSelect("source-sheet", (value) => { if (state.source) state.source.selectedSheet = value; });
  bindSelect("destination-sheet", (value) => { if (state.destination) state.destination.selectedSheet = value; });
  document.querySelector("#analyze")?.addEventListener("click", () => void analyze());
  document.querySelector("#back-to-files")?.addEventListener("click", () => {
    state.report = null;
    state.selectedPossibleRows.clear();
    state.overwriteConfirmed = false;
    render();
  });
  document.querySelectorAll<HTMLInputElement>(".possible-check").forEach((input) => input.addEventListener("change", () => {
    const row = Number(input.dataset.row);
    input.checked ? state.selectedPossibleRows.add(row) : state.selectedPossibleRows.delete(row);
    state.overwriteConfirmed = false;
    render();
  }));
  document.querySelector<HTMLInputElement>("#overwrite-consent")?.addEventListener("change", (event) => {
    state.overwriteConfirmed = (event.currentTarget as HTMLInputElement).checked;
    render();
  });
  document.querySelector("#commit")?.addEventListener("click", () => void commit());
  document.querySelector("#new-transfer")?.addEventListener("click", () => {
    state.result = null;
    state.report = null;
    state.source = null;
    state.destination = null;
    state.selectedPossibleRows.clear();
    state.overwriteConfirmed = false;
    render();
  });
  document.querySelector("#open-destination")?.addEventListener("click", () => state.result && void openPath(state.result.destinationPath).catch(showError));
  document.querySelector("#open-backup")?.addEventListener("click", () => state.result?.backupPath && void openPath(state.result.backupPath).catch(showError));
}

function bindProfileEvents(): void {
  document.querySelector("#create-profile")?.addEventListener("click", startNewProfile);
  document.querySelector("#cancel-editor")?.addEventListener("click", () => { state.editor = null; state.sourceSample = null; state.destinationSample = null; render(); });
  document.querySelectorAll<HTMLElement>("[data-edit-profile]").forEach((button) => button.addEventListener("click", () => {
    const existing = state.profiles.find((profile) => profile.id === button.dataset.editProfile);
    if (existing) state.editor = structuredClone(existing);
    render();
  }));
  document.querySelectorAll<HTMLElement>("[data-delete-profile]").forEach((button) => button.addEventListener("click", () => void removeProfile(button.dataset.deleteProfile ?? "")));
  document.querySelectorAll<HTMLElement>("[data-sample]").forEach((button) => button.addEventListener("click", () => void pickSample(button.dataset.sample as Role)));
  bindSelect("source-sample-sheet", (value) => void changeSampleSheet("source", value));
  bindSelect("destination-sample-sheet", (value) => void changeSampleSheet("destination", value));
  document.querySelector("#save-profile")?.addEventListener("click", () => void saveEditor());
}

function bindSelect(id: string, callback: (value: string) => void): void {
  document.querySelector<HTMLSelectElement>(`#${id}`)?.addEventListener("change", (event) => callback((event.currentTarget as HTMLSelectElement).value));
}

function startNewProfile(): void {
  state.tab = "profiles";
  state.editor = blankProfile();
  state.sourceSample = null;
  state.destinationSample = null;
  render();
}

async function chooseXlsx(): Promise<string | null> {
  if (!runningInTauri) {
    throw new Error("Excel file selection is available in the installed REMAP desktop app.");
  }
  const result = await open({ multiple: false, directory: false, filters: [{ name: "Excel workbook", extensions: ["xlsx"] }] });
  return typeof result === "string" ? result : null;
}

async function pickTransferFile(role: Role): Promise<void> {
  try {
    const path = await chooseXlsx();
    if (!path) return;
    setBusy(`Reading worksheet names from the ${role === "source" ? "Source" : "Destination"}…`);
    const sheets = await invoke<string[]>("list_sheet_names", { path });
    if (!sheets.length) throw new Error("This workbook has no worksheets.");
    const profileSheet = selectedProfile()?.[role].sheetName;
    const picked = { path, sheets, selectedSheet: profileSheet && sheets.includes(profileSheet) ? profileSheet : sheets[0] };
    if (role === "source") state.source = picked; else state.destination = picked;
    state.report = null;
    finishBusy();
  } catch (error) { showError(error); }
}

async function pickSample(role: Role): Promise<void> {
  try {
    const path = await chooseXlsx();
    if (!path) return;
    setBusy(`Preparing the ${role === "source" ? "Source" : "Destination"} sample preview…`);
    const sheets = await invoke<string[]>("list_sheet_names", { path });
    if (!sheets.length) throw new Error("This workbook has no worksheets.");
    const preferred = state.editor?.[role].sheetName;
    const selectedSheet = preferred && sheets.includes(preferred) ? preferred : sheets[0];
    const preview = await invoke<SheetPreview>("preview_sheet", { path, sheetName: selectedSheet });
    const sample = { path, sheets, selectedSheet, preview };
    if (role === "source") state.sourceSample = sample; else state.destinationSample = sample;
    if (state.editor) {
      state.editor[role].sheetName = selectedSheet;
      state.editor[role].headerRowHint = preview.headerRow;
    }
    finishBusy();
  } catch (error) { showError(error); }
}

async function changeSampleSheet(role: Role, selectedSheet: string): Promise<void> {
  const sample = role === "source" ? state.sourceSample : state.destinationSample;
  if (!sample || !state.editor) return;
  try {
    setBusy("Refreshing the worksheet preview…");
    sample.selectedSheet = selectedSheet;
    sample.preview = await invoke<SheetPreview>("preview_sheet", { path: sample.path, sheetName: selectedSheet });
    state.editor[role].sheetName = selectedSheet;
    state.editor[role].headerRowHint = sample.preview.headerRow;
    finishBusy();
  } catch (error) { showError(error); }
}

function readInput(id: string): string {
  return document.querySelector<HTMLInputElement | HTMLSelectElement>(`#${id}`)?.value.trim() ?? "";
}

function captureEditor(): void {
  if (!state.editor) return;
  state.editor.name = readInput("profile-name");
  for (const role of ["source", "destination"] as Role[]) {
    state.editor[role].keyHeader = readInput(`${role}-key-header`);
    state.editor[role].valueHeader = readInput(`${role}-value-header`);
    state.editor[role].nameHeader = readInput(`${role}-name-header`) || null;
  }
  state.editor.matching.mode = readInput("matching-mode") === "exact_then_fuzzy" ? "exact_then_fuzzy" : "exact";
}

async function saveEditor(): Promise<void> {
  captureEditor();
  if (!state.editor) return;
  try {
    setBusy("Saving the reusable profile locally…");
    const saved = await invoke<Profile>("save_profile", { profile: state.editor });
    await loadProfiles();
    state.selectedProfileId = saved.id;
    state.editor = null;
    state.sourceSample = null;
    state.destinationSample = null;
    state.tab = "transfer";
    finishBusy();
  } catch (error) { showError(error); }
}

async function removeProfile(id: string): Promise<void> {
  const profile = state.profiles.find((item) => item.id === id);
  if (!profile || !window.confirm(`Delete the profile “${profile.name}”? No Excel files will be affected.`)) return;
  try {
    setBusy("Deleting the saved profile…");
    await invoke("delete_profile", { id });
    await loadProfiles();
    finishBusy();
  } catch (error) { showError(error); }
}

function transferRequest(): TransferRequest {
  const profile = selectedProfile();
  if (!profile || !state.source || !state.destination) throw new Error("Choose a profile, Source file, and Destination file first.");
  return {
    sourcePath: state.source.path,
    destinationPath: state.destination.path,
    profile,
    sourceSheetOverride: state.source.selectedSheet,
    destinationSheetOverride: state.destination.selectedSheet,
  };
}

async function analyze(): Promise<void> {
  try {
    const request = transferRequest();
    setBusy("Analyzing headers, identities, and marks — no file is being changed…");
    state.report = await invoke<TransferReport>("dry_run_match", { request });
    state.selectedPossibleRows.clear();
    state.overwriteConfirmed = false;
    finishBusy();
  } catch (error) { showError(error); }
}

async function commit(): Promise<void> {
  if (!state.report || !canCommit(state.report, state.selectedPossibleRows, state.overwriteConfirmed)) return;
  try {
    const request = {
      transfer: transferRequest(),
      selectedPossibleDestinationRows: [...state.selectedPossibleRows],
      allowOverwrite: state.overwriteConfirmed,
    };
    setBusy("Creating the backup, writing confirmed marks, and verifying the saved workbook…");
    state.result = await invoke<TransferReport>("commit_transfer", { request });
    state.report = null;
    await loadProfiles();
    finishBusy();
  } catch (error) { showError(error); }
}

async function loadProfiles(): Promise<void> {
  if (!runningInTauri) {
    state.profiles = [];
    state.selectedProfileId = "";
    return;
  }
  state.profiles = await invoke<Profile[]>("list_profiles");
  if (!state.profiles.some((profile) => profile.id === state.selectedProfileId)) {
    state.selectedProfileId = state.profiles[0]?.id ?? "";
  }
}

function transferIcon(): string { return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 5h10M5 9h7M5 13h5M14 13l4 4m0 0-4 4m4-4H9"/></svg>`; }
function profileIcon(): string { return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4h10v16H7zM10 8h4M10 12h4M10 16h2"/></svg>`; }
function guideIcon(): string { return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zm0 0v13a3 3 0 0 1 3-3h11"/></svg>`; }
function shieldIcon(): string { return `<svg class="inline-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3 5 6v5c0 4.6 2.8 8.2 7 10 4.2-1.8 7-5.4 7-10V6z"/><path d="m9 12 2 2 4-4"/></svg>`; }
function eyeIcon(): string { return `<svg class="inline-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M2.5 12s3.5-6 9.5-6 9.5 6 9.5 6-3.5 6-9.5 6-9.5-6-9.5-6Z"/><circle cx="12" cy="12" r="2.5"/></svg>`; }
function lockIcon(): string { return `<svg class="inline-icon" viewBox="0 0 24 24" aria-hidden="true"><rect x="5" y="10" width="14" height="10" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/></svg>`; }
function infoIcon(): string { return `<svg class="inline-icon" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 11v6m0-10v.1"/></svg>`; }
function fileIcon(): string { return `<svg class="inline-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h8l4 4v14H6z"/><path d="M14 3v5h5M9 12h6M9 16h6"/></svg>`; }
function uploadIcon(): string { return `<svg class="upload-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 16V4m0 0L8 8m4-4 4 4M5 15v5h14v-5"/></svg>`; }
function arrowIcon(): string { return `<svg class="arrow-icon" viewBox="0 0 52 24" aria-hidden="true"><path d="M2 12h45m0 0-9-8m9 8-9 8"/></svg>`; }
function rightIcon(): string { return `<svg class="button-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="m9 5 7 7-7 7"/></svg>`; }
function sparkIcon(): string { return `<svg class="spark-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="m12 2 1.5 5.5L19 9l-5.5 1.5L12 16l-1.5-5.5L5 9l5.5-1.5zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z"/></svg>`; }

void (async () => {
  try {
    await loadProfiles();
  } catch (error) {
    state.error = `Saved profiles could not be loaded: ${String(error)}`;
  }
  render();
})();
