<p align="center">
  <img src="assets/brand/logo_lattice.png" alt="Lattice logo" width="140">
</p>

<h1 align="center">Lattice</h1>

<p align="center"><em>A calm, native desk for the tasks, habits and feelings that make a life.</em></p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-372A22?style=flat-square&logo=rust&logoColor=white">
  <img alt="GPUI" src="https://img.shields.io/badge/GPUI-native%20window-C4643F?style=flat-square">
  <img alt="SQLite" src="https://img.shields.io/badge/SQLite-one%20portable%20file-7A8450?style=flat-square&logo=sqlite&logoColor=white">
  <img alt="Platforms" src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android-5F8398?style=flat-square">
  <img alt="Release" src="https://img.shields.io/badge/release-v0.8.0-A85233?style=flat-square">
</p>

<p align="center">
  <img src="assets/screenshots/overview.png" alt="Lattice Overview dashboard in the Organico skin" width="100%">
  <br>
  <sub><em>Overview — mood, habits, focus and the month's status mix in one calm instrument panel.</em></sub>
</p>

> **The whole idea.** One account. One SQLite file. Two skins. No browser engine, no telemetry, no
> server between you and your own record. Every mutation is instant and local; the cloud is an
> optional copy, never the source of truth.

---

## Contents

- [The shape of the app](#the-shape-of-the-app)
- [One ledger, many memberships](#one-ledger-many-memberships)
- [Quick start](#quick-start)
- [The fifteen pages](#the-fifteen-pages)
- [Tasks, in full](#tasks-in-full)
- [The board](#the-board)
- [Habits](#habits)
- [Mood](#mood)
- [Reading list](#reading-list)
- [Journeys](#journeys)
- [Browser extension](#browser-extension)
- [Pins and Settings](#pins-and-settings)
- [Attachments](#attachments)
- [Insights](#insights)
- [Structure and Trash](#structure-and-trash)
- [Accounts, security and the Profile page](#accounts-security-and-the-profile-page)
- [Backups and direct cloud sync](#backups-and-direct-cloud-sync)
- [Automatic updates](#automatic-updates)
- [Two skins](#two-skins)
- [Build, release and Android](#build-release-and-android)
- [Where the data lives](#where-the-data-lives)
- [Project map](#project-map)
- [Design notes](#design-notes)
- [What is deliberately not here](#what-is-deliberately-not-here)

---

## The shape of the app

Lattice is a native Rust application built on **GPUI** (the windowing and rendering layer behind
Zed) with the **gpui-kit 0.12** component vocabulary. There is no web view and no JavaScript.
Views are plain Rust functions that return a component tree; one `Lattice` state object owns every
draft, filter and timer; one `Database` owns SQLite.

<p align="center">
  <img src="assets/diagrams/architecture.svg" alt="Architecture diagram: GPUI window, state, SQLite, snapshots and cloud APIs" width="100%">
</p>

- **Shell → fifteen views.** The left sidebar is only navigation and counts; the right rail carries
  the account, profiles, workspaces, projects and the skin switch; the top bar holds search and a
  page-aware *New* button. **Overview** is the landing page, with mood, habits, focus and status mix.
- **One in-memory state.** Editing drafts, the tag picker, kanban drag state, time timers,
  reminders and every mutation live in `Lattice`. Views read it; they never own it.
- **One SQLite file.** Tasks, tags, projects, habits, habit logs, moods, reading lists, journeys,
  attachments, time entries, settings and trash all live in `lattice.db`, with foreign keys and
  transactions on.
- **Snapshots.** `VACUUM INTO` writes a consistent copy into `backups/` while the app keeps
  running. A restore always takes a fresh safety snapshot first.
- **Optional cloud.** Google Drive, OneDrive and Dropbox are reached directly through their REST
  APIs with `curl`; WebDAV and plain folders remain available as a no-account fallback.
- **Self-updating.** Lattice checks GitHub releases once a day and can download, replace and
  restart itself from the About page.

---

## One ledger, many memberships

The app's spine is deliberately more generous than a folder tree:

```text
Account
 └── Profiles            1 : N
      ↔ Workspaces       M : N
           ↔ Projects    M : N
                ↔ Tasks  M : N
                     ↔ Tags  M : N
```

A workspace can belong to several profiles; a project to several workspaces; a task to several
projects and any number of tags. **Structure** is the page where those memberships are made, and
the database keeps the joins in explicit tables.

<p align="center">
  <img src="assets/diagrams/data-model.svg" alt="Entity relationship diagram for accounts, profiles, workspaces, projects, tasks, tags, habits and moods" width="100%">
</p>

Each account keeps a default profile (**Personal**), default workspace (**Everyday**) and default
project, so the first thing you write never asks you to configure an org chart first.

<p align="center">
  <img src="assets/diagrams/library-model.svg" alt="Reading lists, journeys and optional attachments data model" width="100%">
</p>

The library is deliberately separate from the task tree: reading lists and journeys are calm
collections with their own dated rows, while attachments are optional files that point at a task,
a habit day or a mood entry.

### Deleting is reversible

| Action | What happens |
| --- | --- |
| Delete a profile, workspace or project | Its children are re-homed to the default container; nothing is lost |
| Delete a task | The whole subtree moves to **Trash** |
| Delete anything inside a default container | It moves to **Trash** |
| Restore from Trash | Returns to its exact old place, re-attaching tasks and remapping ids if the old id was taken |
| Empty Trash / `x` on an item | Permanent deletion |

Deleting a task does **not** silently detach its subtasks: they travel with the subtree and come
back together.

---

## Quick start

```powershell
cd lattice
cargo build --release --offline
.\target\release\lattice.exe
```

The release binary embeds every font with `include_bytes!`, so it has no asset folder to lose.

A fresh database seeds one demo ledger:

| Name | Email | Password |
| --- | --- | --- |
| Amara | `amara@lattice.local` | `lattice` |

Create more ledgers from **Begin a ledger** on the sign-in card. The session is remembered in
`settings.session`.

The window opens at 1464 × 944 logical pixels and is usable from 1380 × 880. Lattice lands on
**Overview**; the left sidebar is navigation only, the right rail holds the account and org map.
Long pages scroll;
`Esc` closes any modal; `Ctrl/Cmd + V` pastes into token fields.

---

## The fifteen pages

Every page shares the shell: navigation on the left, the account and org rail on the right, search
and a page-aware action on top, and a bottom status line. **Overview** carries the mood, habit,
focus and status widgets; the other pages keep the full working surface.

### Overview

<p align="center"><img src="assets/screenshots/overview.png" alt="Overview dashboard" width="100%"></p>

The landing page, and the new home of the old right rail. Mood today, the habit ledger, focus for
the week and the month's status mix sit in a calm two-column grid. Nothing here is a second
dashboard: the widgets are the same rows every other page writes.

### Today

<p align="center"><img src="assets/screenshots/today.png" alt="Today page" width="100%"></p>

A calm slice of the day, not the whole database:

- Open / settled counts and the week's rhythm.
- The top of the task tree, capped so the page stays a page.
- The seven-day feeling line and a small rhythm ring.

### Tasks

<p align="center"><img src="assets/screenshots/tasks.png" alt="Tasks page" width="100%"></p>

The full lattice. Search, status filters, priority filters, tag chips with counts, nested rows,
inline actions (time, priority, edit, add subtask, trash), and a composer at the bottom. Chosen
tags stack at the front; `#travel #savings` means **both**. A `clear tags` chip appears while a
filter is active.

### Board

<p align="center"><img src="assets/screenshots/board.png" alt="Board page with 22 status columns" width="100%"></p>

Every one of the 22 statuses is a column. Cards are top-level tasks only; nested work is shown as
an `N nested` count. Columns wrap, each column has its own composer, and drag-and-drop changes the
status. Click a column title to open its editor.

### Habits

<p align="center"><img src="assets/screenshots/habits.png" alt="Habits page with week cells" width="100%"></p>

The first card is **this week in cells**: a sliding seven-day window, one row per habit, a full
tone for a met goal, a wash for partial progress, and an empty cell for a missed day. Today is
outlined. Below it: per-habit rings, seven-day bars, 30-day consistency, the reminder time, and
`EDIT`.

### Mood

<p align="center"><img src="assets/screenshots/mood.png" alt="Mood page with quick moods and the month's weather" width="100%"></p>

A single feeling, timestamped, with an optional sentence and an optional SVG mark. The quick row
holds six core moods; **ALL 78 MOODS** opens the searchable picker. The month's weather line,
distribution bars, and recent entries (each with a pencil to re-open it) sit below.

### Reading list

<p align="center"><img src="assets/screenshots/reading.png" alt="Reading list page" width="100%"></p>

A queue of pages worth coming back to. Lists sit on the left (Inbox by default), saved links on
the right; each row can be marked read, opened in the browser, or removed. The page also holds the
extension bridge token and the `New link` composer.

### Journeys

<p align="center"><img src="assets/screenshots/journeys.png" alt="Journeys page with dated moments" width="100%"></p>

A journey is a collection with a timeline: a name, a start date, and moments with a day, a note
and an optional link. Days sort newest first; each moment can be opened or removed. Use journeys
for trips, projects, seasons of a life — anything that reads as a sequence rather than a checklist.

### Insights

<p align="center"><img src="assets/screenshots/insights.png" alt="Insights page with all 22 status counts" width="100%"></p>

Quietly measured: settled ratio, habits kept today, mood average over 30 days, week rhythm, a bar
for every one of the 22 statuses, status-family composition, this week's habit bars, and a
day-by-day kept chart.

### Structure

<p align="center"><img src="assets/screenshots/structure.png" alt="Structure page showing many-to-many chips" width="100%"></p>

The atlas. Every profile, workspace and project lists its memberships as clickable chips; chips
toggle a relationship. Rename and delete sit at the edge of each row. Default containers are
labelled. This is where a task system becomes an actual map instead of a pile.

### Trash

<p align="center"><img src="assets/screenshots/trash.png" alt="Trash page in its empty state" width="100%"></p>

The recovery surface. Deleting a profile/workspace/project re-homes its children; deleting a task
moves the subtree here. Restore is exact; permanent delete is explicit.

### Profile

<p align="center"><img src="assets/screenshots/profile.png" alt="Profile page with photo, accent and account details" width="100%"></p>

The account itself: a photo (cropped square or circle before it is saved), name and email,
password change, ledger totals, the accent colour swatches, and sign out. Avatars live in
`avatars/`; the accent is applied across both skins.

### Sync

<p align="center"><img src="assets/screenshots/sync.png" alt="Sync page with cloud, backups and folder sync" width="100%"></p>

Everything that leaves the local ledger: direct Google Drive / OneDrive / Dropbox sync, local
snapshots with restore, and the no-account folder or WebDAV fallback. The page is now separate from
Profile, so account identity and data movement do not compete for attention.

### Settings

<p align="center"><img src="assets/screenshots/settings.png" alt="Settings page" width="100%"></p>

App-level behaviour. Today that is **PINNED FIRST**, which moves pinned tasks to the top of Tasks,
Today and the board. It is intentionally separate from the account and from Sync.

### About

<p align="center"><img src="assets/screenshots/about.png" alt="About page with updates and project links" width="100%"></p>

The mark, the current version, GitHub release checks and install, plus the project and extension
links. This is the only place the updater lives now.

---

## Browser extension

<p align="center"><img src="assets/diagrams/browser-bridge.svg" alt="Chrome and Firefox talk to a localhost bridge that writes into Lattice's SQLite file" width="100%"></p>

The `extensions/` folder contains a **Manifest V3 Chrome/Edge/Brave** popup and a **Manifest V2
Firefox** popup. Save the current page to a reading list or a journey, or create a new list or
journey from the popup.

1. Open **Reading** in Lattice and copy the token from **Browser extension**. The bridge listens on
   `127.0.0.1:47822`.
2. Load `extensions/chrome` unpacked at `chrome://extensions` (Developer mode), or load
   `extensions/firefox/manifest.json` as a temporary add-on at `about:debugging`.
3. Paste the token into the popup's **Bridge settings** and save.

The bridge is a small local HTTP server owned by the app. It accepts `GET /state`, `POST /save`,
`POST /list` and `POST /journey`, allows only the configured token header, answers CORS preflights,
and binds to loopback only. Full install notes live in [`extensions/README.md`](extensions/README.md).

## Pins and Settings

- A pin toggle sits on every task row and in the task editor footer.
- **Settings → PINNED FIRST** sorts pinned tasks above the rest in Tasks, Today and the
  board. Turn it off to keep manual positions.
- Pinning is stored on the task row (`pinned`), not in a separate list, so it survives snapshots,
  restores and account moves.

## Attachments

Attachments are optional local files:

- **Tasks** attach files to the task itself.
- **Habits** attach files to the selected day in the habit editor's month calendar.
- **Moods** attach files to that mood entry.

`ADD FILE` opens the native picker, copies the file into `attachments/` beside the database, and
stores name, size, relative file, kind, owner and day. Files can be opened with the OS handler or
removed from the row. Nothing is uploaded anywhere.

<p align="center"><img src="assets/screenshots/task-attachments.png" alt="Task editor attachments section" width="100%"></p>

## Tasks, in full

### The 22 statuses

The brackets are exact, first-class data — the same codes appear in the editor, the 22-mark legend,
the board columns and the status bars. The four families drive the colors and the Insights donut.

| Flow | Signal | Life | Motion |
| --- | --- | --- | --- |
| `[ ]` to-do | `[?]` question | `["]` quote | `[p]` pros |
| `[/]` incomplete | `[!]` important | `[l]` location | `[c]` cons |
| `[x]` done | `[*]` star | `[b]` bookmark | `[w]` win |
| `[-]` canceled | `[f]` fire | `[i]` information | `[u]` up |
| `[>]` forwarded | `[k]` key | `[S]` savings | `[d]` down |
| `[<]` scheduling |  | `[I]` idea |  |

`done` and `canceled` are settled; everything else counts as open. The status is not decoration:
the board, filters, counts, and charts all read the same enum.

### Priorities

| Code | Meaning |
| --- | --- |
| `P0` | critical |
| `P1` | high |
| `P2` | medium |
| `P3` | low |
| `P4` | someday |
| `P5` | unset |

The inline composer accepts `!p0` … `!p5` as well as words like `!critical`.

### Nesting and the composer

The bottom composer understands a tiny grammar:

```text
Buy ink #studio #supplies !p2
```

`#tags` create or attach tags (including nested `parent/child` names) and `!pN` sets priority.
Nesting is unbounded. A task row shows its parent/child relationship, and deleting a parent sends
the whole subtree to Trash.

### Tags

- Multiple tags per task, free-form, case-preserved.
- Tags support `parent/child` nesting.
- The Tasks filter row shows every tag in scope with a count.
- Selected tags combine with **AND**; the first selected tag moves to the front.
- The task editor has a searchable tag dropdown with a multi-create field: type several new names
  and create them in one go.

### Time tracking

- Start/stop a timer from a task row; the elapsed minutes appear in Tasks, Board and Structure.
- Add manual minutes when the timer was not running.
- Project strips total their tasks' time.
- Entries are stored in `time_entries`, linked to a task or a project.

### The task editor

<p align="center"><img src="assets/screenshots/task-editor.png" alt="Task editor modal" width="100%"></p>

One modal covers both **New task** and **Edit task** (`id: Option<i64>`):

- Title, one-line description and a scrollable markdown note with a **PREVIEW** tab.
- All 22 statuses (the four families are visually grouped).
- All six priorities.
- Project chips (many-to-many) belonging to the current account.
- Tag field with search, multi-select and create-many.
- Subtasks: add, edit and remove without leaving the parent.
- Time: timer state and manual minutes.
- `Create task` / `Save task`, `Cancel`, `Esc`.

---

## The board

The board's columns are not a fixed workflow: they are all 22 statuses, and each can be edited,
moved, removed or re-added.

<p align="center"><img src="assets/screenshots/column-editor.png" alt="Board column editor" width="100%"></p>

The column editor exposes:

- **EDIT** — the full task modal for that card.
- **MOVE** — a status picker that moves the task to another column.
- **REMOVE** — sends the task to Trash.
- **ADD TASK TO THIS COLUMN** — opens that column's composer.
- The column header's pencil opens the same editor; the `x` removes a column; `+ COLUMN` restores
  a missing one (the button only appears while a status is missing).

Only top-level tasks are cards; nested tasks are visible in the task editor and counted in the
`N nested` badge.

---

## Habits

A habit is a custom unit, a goal, a step, a colour, a weekday schedule, an optional reminder and a
note. There is no fixed "days" model: `pages`, `bottles`, `minutes`, `entries` all work.

### This week, in cells

The Habits page opens with a sliding seven-day window:

- **full tone** — the day met the goal;
- **wash** — partial progress;
- **empty** — no progress;
- today outlined; weekday initials and day numbers on top; the amount inside each cell.

Below it, every habit has a ring, seven-day bars, a 30-day kept strip, its reminder time and
`EDIT`.

### The month calendar and arbitrary history

<p align="center"><img src="assets/screenshots/habit-editor.png" alt="Habit editor with month calendar" width="100%"></p>

The editor contains **PAST PROGRESS**, a full month calendar with:

- month arrows;
- **GO TO** year / month / day fields, **OPEN** and **TODAY**;
- click any day, type the amount in `PROGRESS · YYYY-MM-DD`, then `SET` or `CLEAR`;
- `CANCEL` to leave the day without writing.

Years 1900–2200 are accepted, so history can be backfilled from another app. In **New habit** the
calendar is locked with *“set a unit and a goal above to unlock the calendar”* until both are
filled; backfilled days are stored in the draft and written when the habit is created. Existing
habits write immediately.

<p align="center"><img src="assets/screenshots/habit-calendar.png" alt="Habit month calendar and day editor" width="100%"></p>

### Reminders

- A quiet in-app toast, checked every 20 seconds.
- Only on scheduled weekdays, only when the goal has not been met, and only once per day.
- The reminder time is persisted and `last_notified` resets when the reminder changes.
- In-app only: there is no OS notification service.

---

## Mood

Mood is a first-class record, not a tag: each entry is timestamped, can carry a note and an SVG
mark, and can be edited or deleted later.

<p align="center"><img src="assets/screenshots/mood-editor.png" alt="Mood editor with 78 moods grouped by family" width="100%"></p>

- **78 moods in 9 families** — Core, Bright, Warm, Steady, Low, Tired, Anxious, Angry, Complex.
- The quick row holds the six core moods; **ALL 78 MOODS** opens the full picker with search.
- Each mood carries an emoji, a label, a score (1–6) and a written line (“Good, gently.”).
- Entries are timestamped in local time; the page computes the month's average, a weather line,
  distribution bars, and a 32-day streak.
- Recent entries expose a pencil for re-opening; deletion is available in the editor.
- An SVG mark can be pasted inline or referenced with a `file://` path; the editor previews it.

---

## Insights

No dashboards that lie. Every chart is computed from the same rows the other pages show:

- settled ratio (done + canceled) and open count;
- habits kept today and week rhythm;
- 30-day mood average;
- a count for every one of the 22 statuses;
- status-family composition (Flow / Signal / Life / Motion);
- this week's habit bars;
- day-by-day kept cells.

---

## Structure and Trash

<p align="center"><img src="assets/screenshots/structure.png" alt="Structure page" width="100%"></p>

**Structure** is the membership editor. Profiles show their workspaces, workspaces show their
profiles and projects, projects show their workspaces. Clicking a chip toggles the relationship;
`NEW PROFILE / NEW WORKSPACE / NEW PROJECT` create at that level. Rename and delete are on every
row; default containers are marked.

**Trash** is the exact opposite of a hard delete. It stores a snapshot of the deleted item and its
subtree, the old parent, and enough relationship data to put everything back. Restoring remaps ids
if the original id has been taken.

---

## Accounts, security and the Profile page

- Multiple local ledgers, each with its own profiles, workspaces, projects, tasks, habits, moods,
  time and trash.
- Passwords are salted and stretched with 20 000 rounds of SHA-256 in `src/db.rs`.
- Sessions persist in `settings.session`; sign out from Profile or the account card.
- Profile edits the account name and email (duplicate emails are rejected), crops a new photo
  into a square or circle, applies one of nine accent colours, and changes the password only after
  verifying the current one.
- Ledger totals: profiles, workspaces, projects, tasks, habits, moods.
- The database size and every snapshot's size/date are shown in the page.

---

## Backups and direct cloud sync

Everything here lives on the **Sync** page, separate from the account Profile.

### Local snapshots

- `SNAPSHOT NOW` writes `backups/lattice-YYYYMMDD-HHMMSS.db` with `VACUUM INTO` — consistent while
  the app is running. Attachment files are not inside SQLite; copy `attachments/` with the
  snapshot if you need the files on another machine.
- Each row has **RESTORE** and **×**. Restore copies every table back and intersects column sets,
  so a snapshot taken by an older build still restores.
- A fresh safety snapshot is taken automatically before every restore.
- Deleting a snapshot is restricted to the `backups/` folder.

### Direct cloud sync

The **Cloud** card talks to each provider's own API. No folder mirroring, no desktop client
required. Because this build does not ship someone else's OAuth secrets, the token is pasted once.

| Provider | Where to get a token | Typical lifetime | Renewal |
| --- | --- | --- | --- |
| **Google Drive** | OAuth 2.0 Playground or your own desktop OAuth client, scope `https://www.googleapis.com/auth/drive.file` | 1 hour | Paste a refresh token + your OAuth client ID and secret |
| **OneDrive** | Graph Explorer (Microsoft Graph access token) or your own Entra public client | ~1 hour | Paste a refresh token + the public client ID |
| **Dropbox** | App Console → your app → **Generate access token** (Scoped access, App folder, `files.content.read` + `files.content.write`) | Long-lived until revoked | Optional; paste a refresh token + client ID |

The card accepts:

- **ACCESS TOKEN** — required for the first operation; `Ctrl/Cmd + V` works.
- **REFRESH TOKEN** — optional; when present, Lattice renews the access token.
- **OAUTH CLIENT ID / SECRET** — optional; Google and OneDrive need them for renewal.

**BACK UP TO CLOUD** creates a local snapshot, then uploads a timestamped `lattice-YYYYMMDD-HHMMSS.db`
to the provider's app folder (OneDrive/Dropbox) or to the files area created by Lattice (Google
Drive, `drive.file` scope). Attachment files stay local; upload `attachments/` separately if you
need them elsewhere.

**RESTORE FROM CLOUD** finds the newest remote snapshot (Drive `createdTime`, OneDrive
`lastModifiedDateTime`, Dropbox `server_modified`), downloads it into `backups/`, takes a safety
snapshot, and restores it.

Tokens are stored in `settings.cloud` in the local SQLite file. Treat the database as a secret,
and revoke unused tokens in the provider's console. Lattice never talks to a Lattice server.

### Folder and WebDAV fallback

The **Folder sync** card remains for a cloud client you already run or a WebDAV endpoint:

- Google Drive / OneDrive / Dropbox desktop folders: copy snapshots into the local sync folder.
- **WebDAV**: URL, user and password; snapshots travel with `curl`.
- **Folder**: any directory.
- `BACK UP NOW` and `RESTORE FROM SYNC` mirror the direct-cloud actions.

---

## Automatic updates

Once a day, Lattice asks the GitHub Releases API for the newest tag and compares it with its own
version. **About → Updates** shows the current version, the newest release, its notes and asset
size. `INSTALL UPDATE` downloads the platform asset, unpacks it, and hands the swap to a tiny
restart helper:

- Windows: a hidden `restart.cmd` waits for the process to exit, moves the new `lattice.exe`
  over the old one, and starts it again.
- Linux/macOS: the new binary is staged beside the old one, permissions are set, the old path is
  atomically replaced, and the app relaunches.

Nothing is installed silently: the check is automatic, the install is one deliberate click. The
executable must live in a writable folder (a portable folder, not Program Files). `CHECK AGAIN`
and automatic checks share the same code path. All helper processes run without a console window,
so the update never flashes a terminal over the app.

## Two skins

Both skins are complete palettes, not filters. Switch with the pill at the bottom of the right
rail; the choice persists in `settings.skin`.

<p align="center"><img src="assets/screenshots/today-brass.png" alt="Midnight Brass skin" width="100%"></p>

| | Organico | Midnight Brass |
| --- | --- | --- |
| Mood | bone, clay, warm paper | near-black, brass rules |
| Sans | Bricolage Grotesque | Outfit |
| Serif | Instrument Serif | Cormorant Garamond |
| Mono | DM Mono | IBM Plex Mono |
| Shape | rounded cards, soft shadows | square panels, hairlines |
| Accent | `#C4643F` clay | `#C9A961` brass |

The palette is defined once in `src/theme.rs`; every view reads semantic roles (`bg`, `surface`,
`text`, `accent`, `line`, `olive`, `blue`, `plum`, `teal`, `rose`), so a new skin is a data change,
not a layout rewrite.

**Accent swatches:** Skin, Clay, Olive, Plum, Rose, Pink, Magenta, Coral, Lavender. The blue and
teal entries were removed from the accent rainbow; the new pink family (including rose, magenta,
coral and lavender) is available in both skins. An accent chosen in Profile applies immediately to
buttons, the app wash, mood selection and the update/notification accents.

---

## Build, release and Android

### From source

```powershell
cargo build --release --offline
.\target\release\lattice.exe
```

Linux needs an X11 or Wayland session (both backends are compiled in; Wayland is chosen when
`WAYLAND_DISPLAY` is present) plus Vulkan drivers and xkbcommon. Fonts are embedded, so the binary
is self-contained.

### Releases

Push a `v*` tag and four GitHub Actions workflows build on their own runners and attach the result
to the matching GitHub Release:

| Workflow | Runner | Asset |
| --- | --- | --- |
| `release-windows.yml` | `windows-latest` | `lattice-<tag>-windows-x86_64.zip` |
| `release-linux.yml` | `ubuntu-22.04` | `lattice-<tag>-linux-x86_64.tar.gz` |
| `release-macos.yml` | `macos-14` | `lattice-<tag>-macos-universal.zip` |
| `release-android.yml` | `ubuntu-24.04-arm` | `lattice-<tag>-android-arm64-termux.tar.gz` |

All four can be started by hand from **Actions → Run workflow**; a release is published only for a
`v*` tag. The macOS build is unsigned — right-click → **Open** the first time, or clear quarantine:

```bash
xattr -dr com.apple.quarantine /path/to/lattice
```

### Android

GPUI's pinned platform has no native Android backend, so this project does not pretend to produce
an APK. The Android workflow builds the real UI for 64-bit ARM Linux and ships a Termux bundle:

```text
lattice-<tag>-android-arm64-termux.tar.gz
├── lattice
├── run-lattice.sh
├── README-ANDROID.md
└── README.md
```

On a phone or tablet it runs inside **Termux:X11** with a **proot-distro Ubuntu** userland. The
full steps (F-Droid packages, libraries, `/sdcard` binding, Vulkan notes) are in
[`README-ANDROID.md`](README-ANDROID.md). When `gpui-pre-mobile` tracks the same GPUI snapshot as
`gpui-kit`, the separate workflow can grow a native APK job without touching the other three.

---

## Where the data lives

| What | Where |
| --- | --- |
| Database | Beside the executable (`target/release/lattice.db` while developing) |
| Fallback | `%APPDATA%\Lattice\lattice.db` when the executable folder is not writable |
| Override | Set `LATTICE_DATA` to choose a folder |
| Snapshots | `backups/` beside the database |
| Session | `settings.session` |
| Skin | `settings.skin` |
| Accent | `settings.accent_<account>` |
| Cloud tokens | `settings.cloud` |
| Folder/WebDAV config | `settings.sync` |
| Extension token | `settings.bridge_token` |
| Pinned-first preference | `settings.pinned_first` |
| Last update check | `settings.update_checked` |
| Attachments | `attachments/` beside the database (rows in `attachments`) |
| Avatars | `avatars/` beside the database (filename in `settings.avatar_<account>`) |
| Board columns | `settings.board_all_v2_<account>` (one-time migration to all 22) |

The database is a normal SQLite file: back it up by copying it, inspect it with any SQLite tool,
and move it between machines. WAL mode is on; close the app or copy through a snapshot for a
clean move.

---

## Project map

| Path | What lives there |
| --- | --- |
| `src/main.rs` | window bootstrap |
| `src/app.rs` | shell, titlebar, sidebar, top bar, right rail, toasts |
| `src/state.rs` | `Lattice` state and every mutation/query |
| `src/db.rs` | schema, migrations, seeds, M:N helpers, trash, snapshots |
| `src/model.rs` | domain types: statuses, tasks, habits, moods |
| `src/cloud.rs` | direct Drive / Graph / Dropbox REST calls and token renewal |
| `src/bridge.rs` | token-guarded localhost bridge for the browser extensions |
| `src/files.rs` | native file picker, opener and size formatting |
| `src/update.rs` | GitHub release check, download, unpack and self-replace |
| `src/theme.rs` | both palettes and semantic roles |
| `src/charts.rs` | canvas charts |
| `src/icons.rs` | inline SVG icons |
| `src/views/` | overview, today, tasks, board, habits, mood, reading, journeys, insights, structure, trash, profile, sync, settings, about, avatar crop, auth, editors |
| `assets/diagrams/` | the four SVG diagrams above |
| `assets/brand/` | the Lattice mark (PNG + Windows ICO) |
| `assets/screenshots/` | every screenshot in this README |
| `extensions/chrome/` | Manifest V3 popup |
| `extensions/firefox/` | Manifest V2 popup |
| `extensions/README.md` | install and token instructions |
| `mockups/` | the HTML design studies the two skins came from |
| `tools/` | PowerShell screenshot/click/type helpers and `dbq.py` |
| `.github/workflows/` | Windows, Linux, macOS and Android release pipelines |

---

## Design notes

- **Type.** Bricolage Grotesque for names, Instrument Serif for editorial headings and asides, DM
  Mono for codes, counts, URLs and timestamps. Midnight Brass swaps in Outfit, Cormorant Garamond
  and IBM Plex Mono.
- **Mark.** A clay checkmark growing a leaf under a small sun — a task settled, a habit kept, a
  mood noticed. It lives in the sidebar, the taskbar and the Windows executable icon.
- **Colour.** Warm paper in Organico (`#FBF3E9`), near-black in Brass (`#0A0D12`), one focal clay
  or brass accent, and quiet olive / slate / plum / teal support colours. There are no neon
  gradients and no glassmorphism.
- **Shape.** Organico uses 22px cards and pill buttons; Brass uses square 2px panels and hairline
  rules. Shadows are soft and directional in Organico, absent in Brass.
- **Density.** The right rail is a calm instrument panel, not a second dashboard. The main column
  gets the space; the rail holds mood, habits, rhythm and status mix.
- **Motion.** Almost none by design — instant painting, no transition that delays a click. Hover
  states and the one toast are the only motion.

---

## What is deliberately not here

- **No account server.** Accounts are local rows in the same SQLite file.
- **No telemetry, analytics or crash reporting.**
- **No hidden sync.** Cloud is an explicit button press and an optional token.
- **No OS-level notifications.** Habit reminders are in-app toasts.
- **No native Android APK yet.** The Termux:X11 route is the honest working path while GPUI's
  mobile backend catches up.
- **No plugin system, no scripting console.** The 22 statuses, six priorities and tag grammar are
  the whole extension surface.

---

<p align="center"><sub>Built with Rust, GPUI and a certain amount of affection for paper.</sub></p>
