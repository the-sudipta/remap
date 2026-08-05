# Third-Party Notices

REMAP’s proprietary terms apply only to original REMAP material. Dependencies
remain governed by their own licenses. This summary covers direct development
and runtime dependencies in version 0.1.0; transitive dependencies are recorded
in `package-lock.json` and `src-tauri/Cargo.lock` and must be reviewed when
preparing a release compliance bundle.

<table width="100%">
  <thead><tr><th>Component</th><th>Version</th><th>Declared license</th><th>Project</th></tr></thead>
  <tbody>
    <tr><td>chrono</td><td>0.4.45</td><td>MIT OR Apache-2.0</td><td>github.com/chronotope/chrono</td></tr>
    <tr><td>serde</td><td>1.0.229</td><td>MIT OR Apache-2.0</td><td>github.com/serde-rs/serde</td></tr>
    <tr><td>serde_json</td><td>1.0.151</td><td>MIT OR Apache-2.0</td><td>github.com/serde-rs/json</td></tr>
    <tr><td>strsim</td><td>0.11.1</td><td>MIT</td><td>github.com/rapidfuzz/strsim-rs</td></tr>
    <tr><td>Tauri</td><td>2.11.5</td><td>Apache-2.0 OR MIT</td><td>github.com/tauri-apps/tauri</td></tr>
    <tr><td>Tauri dialog plugin</td><td>2.7.2</td><td>Apache-2.0 OR MIT</td><td>github.com/tauri-apps/plugins-workspace</td></tr>
    <tr><td>Tauri opener plugin</td><td>2.5.4</td><td>Apache-2.0 OR MIT</td><td>github.com/tauri-apps/plugins-workspace</td></tr>
    <tr><td>umya-spreadsheet</td><td>3.0.1</td><td>MIT</td><td>github.com/MathNya/umya-spreadsheet</td></tr>
    <tr><td>uuid</td><td>1.24.0</td><td>Apache-2.0 OR MIT</td><td>github.com/uuid-rs/uuid</td></tr>
    <tr><td>@tauri-apps/api</td><td>2.11.1</td><td>Apache-2.0 OR MIT</td><td>github.com/tauri-apps/tauri</td></tr>
    <tr><td>TypeScript</td><td>5.7.3</td><td>Apache-2.0</td><td>github.com/microsoft/TypeScript</td></tr>
    <tr><td>Vite</td><td>6.4.3</td><td>MIT</td><td>github.com/vitejs/vite</td></tr>
    <tr><td>Vitest</td><td>3.2.7</td><td>MIT</td><td>github.com/vitest-dev/vitest</td></tr>
  </tbody>
</table>

License texts and notices required by a dependency must accompany distributed
binaries where applicable. If this summary conflicts with the dependency’s own
license file, the dependency’s license file controls.
