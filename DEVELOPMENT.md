# Development guide

## Prerequisites (Windows)

| Requirement | Notes |
| --- | --- |
| Rust (stable, 1.77+) | `rustup` with the default `stable-x86_64-pc-windows-msvc` toolchain |
| Microsoft C++ Build Tools | "Desktop development with C++" workload (MSVC + Windows SDK) |
| WebView2 runtime | Preinstalled on Windows 11; <https://developer.microsoft.com/microsoft-edge/webview2/> otherwise |
| Node.js 18+ and npm | For Vite and the Tauri CLI |

Check your set-up:

```powershell
rustc -V; cargo -V; node -v; npm -v
rustup show          # active toolchain should end in -msvc
```

WiX (for the MSI) and NSIS are downloaded automatically by the Tauri CLI the first time you build.

### Linux / macOS

The backend and tests also build on Linux (the Rust test-suite and a debug app window were verified there).
On Debian / Ubuntu install `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev build-essential pkg-config libssl-dev`.
Windows installers can only be built on Windows.

## Everyday commands

```powershell
npm install                 # once
npm run tauri dev           # app window with hot-reloading frontend
npm run build               # build only the frontend into ./dist
npm run test:rust           # cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
npm run tauri build         # production build + Windows installers
```

### Environment variables

| Variable | Effect |
| --- | --- |
| `FORGETASK_DATA_DIR` | Use this folder for the database instead of the default app-data folder (handy for experiments or a portable copy) |
| `FORGETASK_DEMO=1` | Load sample data into an empty workspace at start-up. The same is available from *Settings → Load sample data* |

## Testing

`cargo test` runs the integration tests in `src-tauri/tests/` against real SQLite databases (in-memory, or a temporary file where
persistence matters):

| File | Covers |
| --- | --- |
| `tests/tasks.rs` | task create / edit / delete / complete / reopen, default priority, Kanban moves, sorting, filters, search (including wildcard and injection safety), projects, categories, tags, Today overview, input validation, settings |
| `tests/analytics.rs` | totals, completion rate, daily / weekly / monthly buckets (Monday weeks, year boundaries), priority and overdue statistics, trends, streaks, dashboard from real data, demo data |
| `tests/data.rs` | export and import round-trip, merge idempotence, label-name remapping, replace mode, rejection of invalid or foreign files, transactional rollback, normalisation, clear-all |
| `tests/persistence.rs` | migrations (schema, idempotence, constraints), data surviving close and reopen of a file database, data-dir override, notification digest rules |

The frontend has no framework and no unit-test harness; it is exercised by running the app. Useful manual checks after UI changes:
every sidebar entry, `Ctrl+N` / `Ctrl+K` / `Ctrl+1-6`, creating, editing, completing and deleting a task, dragging a Kanban card and
restarting the app to confirm it stayed in its new column.

## Building the Windows installers

```powershell
npm install
npm run tauri build
```

Outputs (relative to the repository root):

```
src-tauri\target\release\forgetask.exe
src-tauri\target\release\bundle\nsis\ForgeTask_1.0.0_x64-setup.exe
src-tauri\target\release\bundle\msi\ForgeTask_1.0.0_x64_en-US.msi
```

Bundle settings live in `src-tauri/tauri.conf.json` (`bundle.targets` is `["nsis", "msi"]`).

### Shortcuts

* **MSI**: Tauri's WiX template creates both a Desktop and a Start Menu shortcut.
* **NSIS**: the template creates the Start Menu shortcut and a finish-page "Create desktop shortcut" option (silent and passive installs always
  create it). `src-tauri/windows/installer-hooks.nsh` additionally runs `CreateOrUpdateDesktopShortcut` after installation so the Desktop shortcut exists regardless of
  that checkbox, and removes it on uninstall.

### Updating without losing data

The database is in `%APPDATA%\com.forgetask.app`, outside the install directory. Installing a newer version over an older one replaces the
program files only. New schema versions are applied automatically at start-up by embedded SQLx migrations (see *Adding a migration*).
Never edit an already-released migration file; add a new one.

### Adding a migration

1. Create `src-tauri/migrations/0002_describe_change.sql` (next number, never reuse).
2. Write forward-only SQL.
3. Add a test in `tests/persistence.rs` if the change affects existing data.

### Icons

The source artwork is `src/assets/icons/logo.svg`. To regenerate the whole icon set (including `icon.ico`):

```powershell
# render the SVG to a 1024x1024 PNG first (any tool), then:
npx tauri icon path\to\logo-1024.png
```

### CI

`.github/workflows/build-windows.yml` runs on a Windows runner: `npm ci` → `npm run build` → `cargo test` → `npx tauri build`, then uploads the
installers as the `ForgeTask-windows` artifact (and attaches them to a release for `v*` tags).

### Code signing

Installers are unsigned by default, so SmartScreen shows "Windows protected your PC" on first run (More info → Run anyway). To sign, add a
certificate and configure `bundle.windows.certificateThumbprint` / `signCommand` in `tauri.conf.json` (see the Tauri docs on Windows code signing).

## Verification status

Checked in the Linux development sandbox (Rust 1.91, WebKitGTK, Xvfb):

* `cargo check` and `cargo test`: 45 integration tests pass.
* `npm run build` (Vite) succeeds; `npx tauri build --no-bundle` produces an optimised binary that runs from its embedded frontend.
* The real app window was driven with synthetic keyboard and mouse input: every sidebar view, `Ctrl+N` / `Ctrl+K` / `Ctrl+1-6` / `Ctrl+,`, creating a task, form validation, completing a task, creating a project,
  switching to the light theme, moving a Kanban card with `Alt+Arrow` and (through dispatched drag events) the drop handler, and restarting the app to confirm the data persisted.

**Not** verified here, because they need Windows: building the NSIS / MSI installers, the installer's shortcuts, WebView2 rendering, native Windows toast notifications, launch-at-login, and the native file dialogs behind
Export / Import (the import / export logic itself is covered by tests). Run the GitHub Actions workflow or `npm run tauri build` on Windows to produce and try the installers.
Native mouse drag-and-drop could not be completed in the headless Linux harness (the `drop` event is not delivered by synthetic X input there); `dragDropEnabled` is set to `false` precisely because
WebView2 requires it for HTML5 drag-and-drop to reach the page.
