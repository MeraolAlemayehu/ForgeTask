# ForgeTask

A fast, private, offline task manager for Windows. Projects, a calendar, a Kanban board and
productivity analytics, all stored in a local SQLite database on your own computer.

Built with **Rust**, **Tauri 2**, **SQLx + SQLite**, and plain **HTML, CSS and JavaScript**.

![Dashboard](docs/screenshots/dashboard.png)

## Features

| Area | What you get |
| --- | --- |
| Dashboard | Greeting, completion ring, totals, weekly and monthly charts, priority mix, today's priorities, upcoming deadlines, recent activity, project progress |
| My Tasks | Create, edit, delete, complete and reopen; search; filter by status, priority, due date, project, category, tag; sort by due date, priority, created, updated, title or status |
| Today | Overdue and scheduled tasks, priorities, completed tasks, daily progress, quick add |
| Upcoming | Tomorrow, next 7 days, next 30 days or a custom date range, grouped by day |
| Calendar | Month and week views, deadline indicators, create tasks by clicking a day, open and edit tasks |
| Kanban | Drag-and-drop between Backlog, To Do, In Progress and Completed; every move is saved |
| Projects | Colour, status, start and target dates, progress, remaining / completed / overdue counts |
| Analytics | Daily, weekly and monthly completions, completion rates, priority distribution, overdue statistics, streaks, on-time rate, trend vs. previous 30 days |
| Categories and tags | Create, rename, recolour, delete, assign |
| Notifications | Native Windows notification with a daily summary of overdue and upcoming tasks |
| Settings | Theme (dark / light / system), accent colour, default priority, date format, week start, notifications, launch at login, JSON export and import, database info |

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+N` | New task |
| `Ctrl+K` | Global search |
| `Ctrl+1` / `Ctrl+2` / `Ctrl+3` | Dashboard / My Tasks / Calendar |
| `Ctrl+4` / `Ctrl+5` / `Ctrl+6` | Kanban / Projects / Analytics |
| `Ctrl+,` | Settings |
| `Ctrl+Enter` | Save the open task dialog |
| `Esc` | Close the top dialog |

## Installing on Windows

1. Get an installer (see [Getting an installer](#getting-an-installer)): `ForgeTask_1.0.0_x64-setup.exe` (NSIS)
   or `ForgeTask_1.0.0_x64_en-US.msi` (MSI).
2. Run it. The NSIS installer installs for your user only and needs no administrator rights.
   The MSI installs for all users and asks for elevation.
3. Both installers create a **ForgeTask shortcut on the Desktop** and in the **Start Menu**.
4. Double-click the desktop icon. ForgeTask opens.

Windows 10 (1803+) and Windows 11 are supported. ForgeTask uses Microsoft Edge WebView2, which ships with
Windows 11 and recent Windows 10 updates; the installer bootstraps it if it is missing.

### Getting an installer

Windows installers can only be produced by a Windows build. There are two routes:

* **GitHub Actions (no local setup).** Push this repository to GitHub, open the **Actions** tab, choose
  **Build Windows installer** and click **Run workflow**. When it finishes, download the `ForgeTask-windows`
  artifact. Pushing a tag such as `v1.0.0` also attaches the installers to a GitHub release.
* **Build it yourself.** On a Windows PC, follow [DEVELOPMENT.md](DEVELOPMENT.md) and run `npm run tauri build`.

### Your data

Everything lives in one SQLite file in your per-user application data folder:

```
%APPDATA%\com.forgetask.app\forgetask.db
```

* The database is **never** stored in the install folder, so updating or reinstalling ForgeTask keeps your tasks.
* Uninstalling with the NSIS uninstaller leaves your data in place unless you tick *Delete the application data*.
* Back up from **Settings → Export** (JSON). Restore with **Settings → Import** (merge or replace).

## Using ForgeTask

* **Capture fast.** Press `Ctrl+N` anywhere, type a title and press Enter. Everything else is optional.
* **Plan your day.** Give tasks a due date; they show up in *Today*, *Upcoming* and the *Calendar*.
* **Organise.** Use projects for goals, one category per task for broad areas, and tags for flexible labels.
  Tags can be created on the fly from the task dialog.
* **Track flow.** Drag cards on the Kanban board. Dropping into *Completed* completes the task; dragging it back reopens it.
* **Find anything.** `Ctrl+K` searches titles, descriptions, project, category and tag names.
* **Notifications.** Enable them in *Settings*. ForgeTask sends at most one summary per day, covering overdue tasks,
  tasks due today and tasks due within your chosen look-ahead window.

## Known limitations

* Notifications are a once-a-day digest at the first check after startup (and every 15 minutes thereafter while the app is running). Tasks have due *dates*, not due *times*, so there are no per-hour reminders.
* The app has no system-tray mode: notifications are only sent while ForgeTask is running (use *Launch at login* to keep it running).
* Only one language (English) is provided.
* Only one ForgeTask window should be open per database; running a second copy is not prevented.
* Installers are not code-signed, so Windows SmartScreen may warn on first run. See [DEVELOPMENT.md](DEVELOPMENT.md#code-signing).

## Screenshots

| Kanban | Calendar |
| --- | --- |
| ![Kanban](docs/screenshots/kanban.png) | ![Calendar](docs/screenshots/calendar.png) |

| Today (light theme) | New task |
| --- | --- |
| ![Today](docs/screenshots/today-light.png) | ![New task](docs/screenshots/new-task.png) |

## Documentation

* [DEVELOPMENT.md](DEVELOPMENT.md): set-up, commands, testing, packaging
* [ARCHITECTURE.md](ARCHITECTURE.md): structure, database schema, commands, design decisions
