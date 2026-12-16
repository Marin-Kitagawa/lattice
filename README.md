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
  <img alt="Release" src="https://img.shields.io/badge/release-v1.0.0-A85233?style=flat-square">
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
- [1.0.0](#100) · [Feature map](#feature-map) · [Release history](#release-history) · [Feature tour video](#feature-tour-video)
- [Command palette](#command-palette) · [Command surface diagram](#command-surface)
- [Quick capture and shortcuts](#quick-capture-and-shortcuts)
- [One ledger, many memberships](#one-ledger-many-memberships) · [Data model](#data-model) · [Library model](#library-model)
- [Quick start](#quick-start)
- [The seventeen pages](#the-seventeen-pages)
  - [Overview](#overview) · [Today](#today) · [Tasks](#tasks) · [Board](#board) · [Habits](#habits)
  - [Mood](#mood) · [Reading list](#reading-list) · [Journeys](#journeys) · [Insights](#insights)
  - [Categories](#categories) · [Statuses](#statuses) · [Structure](#structure) · [Trash](#trash)
  - [Profile](#profile) · [Sync](#sync) · [Settings](#settings) · [About](#about)
- [Browser extension](#browser-extension) · [Bridge diagram](#bridge-and-cli)
- [Pins and Settings](#pins-and-settings) · [Attachments](#attachments)
- [Tasks, in full](#tasks-in-full)
  - [The 22 statuses](#the-22-statuses) · [Custom statuses and boards](#custom-statuses-and-boards)
  - [Priorities](#priorities) · [Nesting](#nesting) · [Tags](#tags) · [Time tracking](#time-tracking)
  - [The task editor](#the-task-editor) · [Recurring tasks](#recurring-tasks)
  - [Due dates, start dates and the agenda](#due-dates-start-dates-and-the-agenda) · [Planning flow](#planning-flow)
  - [Snooze and dependencies](#snooze-and-dependencies) · [Templates and bulk actions](#templates-and-bulk-actions)
  - [Smart lists and full-text search](#smart-lists-and-full-text-search) · [Search pipeline](#search-pipeline)
- [The board](#the-board)
- [Habits](#habits)
  - [Three modes](#three-modes-quantity-boolean-and-checklist) · [This week, in cells](#this-week-in-cells)
  - [The month calendar](#the-month-calendar-and-arbitrary-history) · [Reminders](#reminders) · [Notification center](#notification-center)
- [Wellbeing](#wellbeing) · [Wellbeing flow](#wellbeing-flow) · [Mood](#mood) · [Insights](#insights) · [Insights pipeline](#insights-pipeline)
  - [Habit heatmap](#habit-heatmap) · [Export as CSV](#export-as-csv)
  - [Review, correlations, PNG, widgets](#weekly-review-correlations-png-export-and-widgets)
  - [Automations, shortcuts, CLI, performance](#automations-page-shortcuts-cli-and-performance) · [Platform flow](#platform-flow)
- [Structure and Trash](#structure-and-trash)
- [Accounts, security and the Profile page](#accounts-security-and-the-profile-page)
- [Backups and direct cloud sync](#backups-and-direct-cloud-sync)
  - [Local snapshots](#local-snapshots) · [Archive, revisions, repair](#portable-archive-revisions-and-repair) · [Safety flow](#safety-flow)
  - [Direct cloud sync](#direct-cloud-sync) · [Folder and WebDAV fallback](#folder-and-webdav-fallback)
- [Automatic updates](#automatic-updates) · [Two skins](#two-skins)
- [Build, release and Android](#build-release-and-android)
- [Where the data lives](#where-the-data-lives) · [Project map](#project-map)
- [Release candidate hardening](#release-candidate-hardening) · [Design notes](#design-notes) · [What is deliberately not here](#what-is-deliberately-not-here)

---

## The shape of the app

Lattice is a native Rust application built on **GPUI** (the windowing and rendering layer behind
Zed) with the **gpui-kit 0.12** component vocabulary. There is no web view and no JavaScript.
Views are plain Rust functions that return a component tree; one `Lattice` state object owns every
draft, filter and timer; one `Database` owns SQLite.

<p align="center">
  <img src="assets/diagrams/architecture.svg" alt="Architecture diagram: GPUI window, state, SQLite, snapshots and cloud APIs" width="100%">
</p>

<p align="center"><img src="assets/diagrams/architecture.svg" alt="Lattice 1.0 architecture: GPUI shell and seventeen pages, overlays and editors, one Lattice state, SQLite with FTS5 and derived outputs, plus CLI, bridge, cloud sync and updater edges" width="100%"></p>

- **Presentation · GPUI window.** A custom transparent titlebar (native minimize, maximize/restore
  and close), left sidebar with the seventeen pages and live counts, top bar with the date pill,
  command button, notification bell (plus unread dot), page search and page-aware primary action,
  right rail with account card, profiles, workspace, projects and skin switch, and the central
  page column. **Overview** is the landing page.
- **Overlays and editors.** Command palette (`Ctrl+K`), quick capture (`Ctrl+Shift+Space`),
  shortcut sheet (`F1` / `Ctrl+/`), weekly review, automations and the notification center are
  full-window overlays that close on `Esc` or a backdrop click. Task, habit, mood, status,
  category, reading, journey, column and avatar-crop editors are centered modal cards. Opening the
  palette is blocked while another editor or overlay that should own focus is open.
- **One in-memory state (`Lattice`).** Loaded rows for the active account live alongside drafts,
  filters and facets, focus handles, pickers, drag state, time timers, reminder schedulers,
  kanban columns, reading highlights, templates, saved views, reviews, bulk selection/undo,
  automation toggles and widget visibility. Views are plain functions of state; they never own
  mutable data. Mutations call `Database`, then `reload()` (re-seeding derived collections,
  rebuilding the FTS5 index and refreshing settings) and `cx.notify()`.
- **One SQLite file (`lattice.db`).** 34 user tables plus the `search_index` FTS5 virtual table
  live beside the executable (or `%APPDATA%\Lattice` fallback / `LATTICE_DATA` override). WAL,
  foreign keys, `synchronous=NORMAL`, an 8 MB cache, `temp_store=MEMORY` and startup
  `PRAGMA optimize` are enabled. Schema creation is idempotent; `migrate()` adds new columns in
  place with automatic backfills, and link tables hold every many-to-many relationship.
- **Derived engines.** Pure or near-pure helpers do quick-capture parsing, fuzzy palette ranking,
  FTS5 query building/merge, date resolution/validation, dependency cycle detection (DFS),
  snooze evaluation, grace-averaged habit rates, review week start, Pearson correlation and the
  offline PNG raster renderer. Their edge cases are covered by unit tests.
- **Derived files.** `backups/` holds dated `VACUUM INTO` snapshots; `exports/` holds JSON
  archives, Insights CSV, mood-journal CSV and insights PNG infographics; `attachments/` holds
  copied attachment files; `avatars/` holds cropped profile photos. FTS shadow tables and SQLite
  internals never appear in archives.
- **Outside edges.** The `--capture` CLI writes directly into `lattice.db` in the signed-in
  ledger; browser extensions talk to a token-guarded localhost bridge on `127.0.0.1:47822`;
  optional Google Drive / OneDrive / Dropbox, WebDAV and folder sync move snapshots; the updater
  checks GitHub Releases once a day. None are required for the app to open or keep working.

---

## Command palette

<p align="center"><img src="assets/screenshots/palette.png" alt="Command palette searching for Walk across habits, tasks and commands" width="100%"></p>

Press **`Ctrl+K`** anywhere (or click the command button in the top bar, beside the bell) to open
one search box for the whole app. It is a thin overlay over the same `Lattice` state every page
uses — nothing is indexed twice and nothing leaves the process.

<p align="center" id="command-surface"><img src="assets/diagrams/command-flow.svg" alt="Command surface flow: triggers, query parser, fuzzy ranking and FTS5 search, action router and quick capture path" width="100%"></p>
<p align="center"><sub><em>Command surface — openers, query parsing, two search paths, result routing and quick capture.</em></sub></p>

### What it searches

| Surface | What appears |
| --- | --- |
| **Commands** (always) | All 17 pages under Navigate, every **New …** action (task, habit, mood, link, journey, status, category), Toggle skin, notification center, weekly review, export CSV/PNG/mood journal, automations, toggle Overview widgets, quick capture, keyboard shortcuts |
| **Live entities** (non-command queries) | Tasks with Markdown stripped, habits, reading lists and items, journeys and journey entries, moods (emoji + note), categories, projects, profiles and workspaces — 60 result cap |
| **Templates** | Saved task templates as **New from template · name**, opening a fresh task editor pre-filled from the template |
| **Smart lists** | Saved Tasks views as **Open smart list · name**, restoring query, filter, priority, project and tag together |
| **Full text** | FTS5 body matches from notes, descriptions, reading highlights, URLs and journal notes, appended after fuzzy matches and deduplicated by action |

### Query grammar and navigation

| Input | Behavior |
| --- | --- |
| `walk` | Fuzzy-searches commands and live entities; label/hint/group are the haystack |
| `>new` | Leading `>` restricts results to commands only; whitespace after `>` is trimmed |
| `morning pages` | Multi-word queries require every word, in any order, somewhere in the haystack |
| Empty (`Ctrl+K`) | Full command list in original order: Navigate, Create, Actions, Wellbeing, Templates, Smart lists |
| `↑` / `↓` | Move selection and wrap around the result list; selection resets to 0 on every edit |
| `Enter` | Runs the selected action or opens the selected entity |
| `Esc` / backdrop | Closes the palette without touching page search |

**Fuzzy score.** Each matching character contributes 10; a word-start match adds 12; a consecutive
match adds 14; a whole-word substring adds 36; an exact label match (case-insensitive) adds 80.
Ties keep original order, results are capped at 60, and callers never see intermediate state.

**Entity actions.** Running an entity goes through the same `open_mention(kind, id)` path used by
clickable `@kind-id` chips: tasks open the task editor, habits the habit editor, journeys the
journey page, reading items the reading list, moods the mood editor, and structural entities
their pages. Commands map 1:1 to the same handlers as toolbar buttons.

**Not getting in the way.** Opening the palette is refused while a modal that owns focus is open;
opening it does not change the page's own search field. The top-bar command button, the bell, the
search magnifier and the page-aware **New** button keep their own hit targets.

---

---

## Quick capture and shortcuts

<p align="center"><img src="assets/screenshots/quick-capture.png" alt="Quick capture overlay with live title, tag, priority, project and date chips" width="100%"></p>

**`Ctrl+Shift+Space`** opens a compact capture box from any page (or run **Quick capture** from the
palette or type `>quick`). Type one line; a live preview strips the grammar and renders the task
that will be created as chips: `TITLE · …`, `#tag`, priority, `@project`, `DUE` and `START`.

### Quick capture grammar

| Token | Accepted forms | Result |
| --- | --- | --- |
| Plain words | any text with spaces | Joined back into the task title |
| `#tag` | `#work`, `#Deep-Work` | Lower-cased tag; duplicates collapse; stripped from title |
| `!p0` … `!p5` | case-insensitive `!P2` | Critical, high, medium, low, someday, unset; later code wins |
| `@project` | `@deep-work`, `@deep_work`, `@deepwork`, `@Deep Work` | Matches a project name ignoring spaces, hyphens and underscores; fills `task_projects` and the project mirror. No match or no token → current workspace's first project (usually Inbox) |
| `due:` | `due:today`, `due:tomorrow`, `due:yesterday`, `due:next-week`, `due:2026-12-24`, `due:none` | Canonical `YYYY-MM-DD` or empty. Invalid values stay in the title |
| `start:` | same tokens as `due:` | Start date; start may not be after due date when edited in the task editor |
| Unknown `!p9`, `@nobody`, `#` | left as-is | Stays in the title; only recognised tokens are consumed |

- `Enter` creates the task in the signed-in account, inserts tags and projects, applies due/start
  dates, closes the box, refreshes counts, and shows a `Captured · #id` toast that is also written
  to the notification log.
- `Esc`, clicking outside or the dimmed backdrop closes the box and clears the line. The overlay
  only opens when no editor/palette/shortcut sheet is active.
- The CLI `--capture "<line>"` runs the exact same parser and writes directly to SQLite without
  opening a window (see [Automations, shortcuts, CLI and performance](#automations-page-shortcuts-cli-and-performance)).

<p align="center"><img src="assets/screenshots/shortcuts.png" alt="Keyboard shortcuts sheet with global, page, palette, capture and editor chords" width="100%"></p>

**`F1`** or **`Ctrl+/`** opens the keyboard shortcut sheet. It is a scrollable card with grouped
mono key pills and explanations; `Esc`, `Enter`, `F1`, the close button or the backdrop closes it.
It is also a command in the palette.

### Shortcut reference

| Group | Keys | Action |
| --- | --- | --- |
| **Global** | `Ctrl+K` | Command palette |
| | `Ctrl+Shift+Space` | Quick capture |
| | `F1` or `Ctrl+/` | Keyboard shortcut sheet |
| | `Esc` | Close top overlay, menu or editor without saving |
| **Pages** | `Alt+1` … `Alt+9` | Overview · Today · Tasks · Board · Habits · Mood · Reading · Journeys · Insights |
| **Command palette** | `↑` / `↓` | Move selection (wraps) |
| | `Enter` | Run command or open entity |
| | `>` prefix | Commands only |
| **Quick capture** | `Enter` | Capture and close |
| | `#tag` · `!p0…!p5` · `@project` | Grammar tokens shown with examples in the sheet |
| **Editors & fields** | `Ctrl+V` | Paste text or clipboard image where accepted |
| | `Enter` | Submit focused single-line field or advance editor section |
| | Click outside | Dismiss palette / capture / shortcut / review / automation overlays |

---

---

## 1.0.0

Lattice is now at **1.0.0**: one native Rust + GPUI desktop ledger, one SQLite file, two skins and
every feature in the 0.16–0.29 train. There is no account server, no telemetry, no browser engine and no
JavaScript view layer; every mutation is local and every derived report can be exported offline.

<p align="center"><img src="assets/diagrams/feature-map.svg" alt="Feature map of Lattice 1.0: Flow, Planning, Safety/Export, Wellbeing, Insights/Review and Platform/Automation phases by release" width="100%"></p>
<p align="center"><sub><em>Feature map — six capability phases shipped between v0.16 and 1.0.0.</em></sub></p>

### Feature map

| Phase | Versions | Core capabilities |
| --- | --- | --- |
| **Flow** | v0.16 · v0.17 · v0.25 | Command palette, quick capture grammar with live preview, shortcut sheet, FTS5 full-text search with palette snippets, saved Tasks smart lists |
| **Planning** | v0.22 · v0.23 · v0.24 | Due/start dates with validation and quick chips, Today agenda, snooze chips, dependency link table with cycle refusal, task templates, bulk selection with undo |
| **Safety / Export** | v0.20 · v0.26 · RC1 | Verified rotating snapshots, portable JSON archive export/import with safety snapshot, repair database, task revision log, integration test suite |
| **Wellbeing** | v0.18 · v0.21 · v0.27 | 30-week habit heatmap, reading progress with auto-read and inline highlights, habit grace days/skips/account pauses, mood hashtags and CSV journal export |
| **Insights / Review** | v0.19 · v0.28 | Insights CSV export, weekly review overlay with saved reflections, mood correlations, offline PNG infographic, Overview widget strip toggle |
| **Platform / Automation** | v0.29 · 1.0 | Automation rules overlay and save hooks, `Alt+1…9` navigation, CLI `--version/--help/--capture`, SQLite tuning/indexes/optimize, docs and diagrams |

### Release history

| Version | Headline |
| --- | --- |
| v0.15.0 | Notification center, persistent toast/reminder log, unread red dot |
| v0.16.0 | Command palette (`Ctrl+K`), fuzzy ranking across commands + all live entities, `>` mode |
| v0.17.0 | Quick capture (`Ctrl+Shift+Space`) with `#tag !pN @project` grammar; shortcut sheet (`F1`/`Ctrl+/`) |
| v0.18.0 | Thirty-week habit heatmap on Insights |
| v0.19.0 | Insights CSV export (RFC escaping, clipboard copy, timestamped files) |
| v0.20.0 | Backup health + rotation (`CHECK LIVE`, per-snapshot `CHECK`, `VERIFY LATEST`, `KEEP 8`) |
| v0.21.0 | Reading progress (±10, auto-read at 100%) and inline highlights editor |
| v0.22.0 | Due/start dates, PLANNING editor section, row due badges, Today agenda, `due:`/`start:` capture |
| v0.23.0 | Snooze, dependencies with cycle guard, `BLOCKED`/`SNOOZED` badges, Trash planning fields |
| v0.24.0 | Task templates, bulk selection with Complete/Reopen/Snooze/High and snapshot Undo |
| v0.25.0 | FTS5 full-text search and saved smart lists strip + palette integration |
| v0.26.0 | Portable JSON archive export/import, revisions log, REPAIR DATABASE |
| v0.27.0 | Habit grace days/skips/pauses, mood `#tags`, mood journal CSV export |
| v0.28.0 | Weekly review overlay + reviews table, correlations, offline PNG infographic, Overview widgets |
| v0.29.0 | Automations overlay/rules, `Alt+1…9`, CLI `--capture`, WAL pragmas/indexes/optimize |
| v0.30.0 RC1 | Temp-database integration tests for archive, FTS, smart lists, snapshots, repair |
| **v1.0.0** | Public release; final gate, tag `v1.0.0`, fresh-install + upgrade verification |

### Final gate

`cargo check --offline` · **101 tests passing** (unit + temp-database integration) ·
`cargo build --release --offline` · in-place upgrade of the real database · fresh-install smoke
on an empty data directory (34 user tables + FTS5 index, seeded ledger, responsive window) ·
CLI `--version` → `1.0.0`. Details are in [Release candidate hardening](#release-candidate-hardening).

---

## Feature tour video

<p align="center"><a href="videos/lattice-1-0-feature-tour/renders/lattice-1.0-feature-tour.mp4"><img src="videos/lattice-1-0-feature-tour/renders/poster.png" alt="Lattice 1.0 feature tour video poster — command palette, quick capture and smart lists" width="100%"></a></p>
<p align="center"><sub><em>Lattice 1.0 — Feature Tour · 1 min 51 s · 1920×1080 · 30 fps · H.264 + AAC · <a href="videos/lattice-1-0-feature-tour/renders/lattice-1.0-feature-tour.mp4">watch / download MP4</a></em></sub></p>

The video is authored as a HyperFrames composition in
[`videos/lattice-1-0-feature-tour/`](videos/lattice-1-0-feature-tour) (`index.html`, copied UI
screenshots + diagrams, embedded fonts and a synthesized ambient music bed). Every chapter uses
real Lattice screenshots and real feature copy, baked to an editable HTML timeline and rendered
with HyperFrames (Chrome headless, 30 fps). Silent-safe: voice is not needed; all explanations are
on-screen, and the gentle background bed is generated locally with FFmpeg.

| Time | Chapter | What it shows |
| --- | --- | --- |
| `0:00–0:06` | **Title** | Brand mark, "A quiet place for what matters", Rust + GPUI, one SQLite file, 2 skins |
| `0:06–0:18` | **01 · The desk** | Overview dashboard, widget strip, 17 pages and Midnight Brass skin switch |
| `0:18–0:31` | **02 · Flow** | Command palette, quick capture grammar + live preview, shortcut sheet, FTS5 full-text, smart lists |
| `0:31–0:45` | **03 · Planning** | Due/start dates, validation, Today agenda, snooze, dependencies + cycle guard, templates, bulk undo, automations |
| `0:45–0:56` | **04 · Tasks & Board** | 22 statuses + custom auto-columns, nesting, Markdown + FiraCode, mentions, time, tags, reminders, notification bell |
| `0:56–1:10` | **05 · Habits & Wellbeing** | Three modes, 1900–2200 calendar, grace/skip/pause, 30-week heatmap, reading progress + highlights, mood journal |
| `1:10–1:22` | **06 · Insights & Review** | Stat tiles, status bars/families, correlations, CSV + offline PNG export, weekly review, Overview widgets |
| `1:22–1:33` | **07 · Safety & Portability** | Verified snapshots, KEEP 8 rotation, portable JSON archive, repair database, revisions, cloud/folder copies |
| `1:33–1:43` | **08 · Platform & Automation** | Automation rules overlay, page shortcuts, CLI `--capture`, browser bridge, SQLite tuning, 101 tests |
| `1:43–1:51` | **Finale** | Lattice 1.0.0 summary, `github.com/Marin-Kitagawa/lattice`, tag `v1.0.0` |

**Regenerate the video:**

```powershell
cd videos/lattice-1-0-feature-tour
npx --yes hyperframes@0.10.46 check
npx --yes hyperframes@0.10.46 render --output renders/lattice-1.0-feature-tour.mp4 --fps 30 --quality high --workers 4
```

The project carries `BRIEF.md`, `STORYBOARD.md` and a `.gitignore` for preview caches; the
`renders/` folder holds the rendered MP4 (33 MB) and poster. See
[`videos/lattice-1-0-feature-tour/README.md`](videos/lattice-1-0-feature-tour/README.md) for the
chapter-by-chapter feature checklist.

---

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

<p align="center" id="data-model">
  <img src="assets/diagrams/data-model.svg" alt="Lattice 1.0 entity relationship diagram: identity and organisation, tasks and planning, wellbeing, library, reviews and system, search and safety tables" width="100%">
</p>
<p align="center"><sub><em>Data model — 34 user tables plus the <code>search_index</code> FTS5 virtual table; join tables hold every M:N edge.</em></sub></p>

Each account keeps a default profile (**Personal**), default workspace (**Everyday**) and default
project, so the first thing you write never asks you to configure an org chart first.

**What is in the 1.0 schema.** Beyond the original org tree:
`task_dependencies(task_id, depends_on_id)` records blockers; `task_templates(account_id, name,
payload JSON)` holds saved drafts; `saved_views` holds smart lists as JSON; `revisions` keeps the
previous task row before each save (newest 80 per account); `reviews(account_id, week_start, note)`
stores weekly reflections; `automation_rules(account_id, rule_key, enabled)` stores rule toggles;
`habits.grace_days` and `wellbeing_pauses` plus `habit_skips` drive flexible habit scoring;
`reading_items.progress` (0–100) and `highlights` extend the library; `notifications` stores the
toast/reminder log. `search_index` is an FTS5 virtual table rebuilt from live rows; its shadow
tables are excluded from archive exports. All user tables are account-scoped, every write is a
SQLite transaction when it touches multiple rows, and legacy `*_id` single-value mirrors stay in
sync with the link tables for old data.

<p align="center" id="library-model">
  <img src="assets/diagrams/library-model.svg" alt="Library and wellbeing model: reading lists/items with progress and highlights, journeys/entries, moods with tags, attachments and reviews" width="100%">
</p>

The library is deliberately separate from the task tree: reading lists and journeys are calm
collections with their own dated rows, moods are timestamped entries with optional notes and SVG
marks, and attachments are optional files that point at a task, a habit day or a mood entry.
Reading items carry `progress` (0–100, stepped ±10, auto-marked read at 100) and one `highlights`
string edited inline; moods derive `#tags` from notes at export; weekly `reviews` and monthly
mood/reading data all flow into the FTS5 index where relevant.

### Deleting is reversible

| Action | What happens |
| --- | --- |
| Delete a profile, workspace or project | Its children are re-homed to the default container; nothing is lost |
| Delete a task | The whole subtree moves to **Trash** |
| Delete anything inside a default container | It moves to **Trash** |
| Restore from Trash | Returns to its exact old place, re-attaching tasks and remapping ids if the old id was taken |
| Empty Trash / `x` on an item | Permanent deletion |

Deleting a task does **not** silently detach its subtasks: they travel with the subtree and come
back together. Task subtree snapshots carry title, description, notes, status, priority, time
label, repeat rule, **due date, start date and snooze date**, plus project and tag links;
restoring re-inserts them and remaps ids when the original id was reused. Dependencies on a
deleted task are cleaned up by foreign-key cascade; deleting a habit cascades its logs and skips,
and deleting a custom status moves its tasks back to to-do.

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
`Esc` closes any modal; `Ctrl/Cmd + V` pastes into token fields; **`Ctrl+K`** opens the command
palette, **`Ctrl+Shift+Space`** opens quick capture, **`F1`** (or `Ctrl+/`) shows the shortcut
sheet and **`Alt+1…9`** jump to Overview, Today, Tasks, Board, Habits, Mood, Reading, Journeys and
Insights.

**Command line (same binary):**

```powershell
.\target\release\lattice.exe --version
.\target\release\lattice.exe --help
.\target\release\lattice.exe --capture "Outline launch #work !p1 @Inbox due:tomorrow"
```

`--capture` opens `lattice.db` directly, uses the signed-in session, parses the quick-capture
grammar and prints `Captured #<id>`; it never opens a window. Set `LATTICE_DATA=<folder>` to run the
app or CLI against a separate data directory. Run tests with `cargo test --offline` (101 tests).

---

## The seventeen pages

Every page shares the shell: sidebar navigation with live counts on the left, the account and org
rail on the right, a top bar with date pill / command button / notification bell / page search /
page-aware primary action, and a bottom status line. The main column scrolls; modals, overlays and
toasts render above the shell. All pages read from the same `Lattice` state and write through the
same `Database` file, so counts, charts and search stay consistent everywhere.

### Overview

<p align="center"><img src="assets/screenshots/overview.png" alt="Overview dashboard" width="100%"></p>

The landing page. With widgets shown (default) a **THIS WEEK** strip across the top displays the
week's settled count, week-start date, week rhythm percent, 7-day mood average and a
**WEEKLY REVIEW** shortcut; toggle the strip from the palette (**Toggle Overview widgets**) and the
choice is stored in `settings.overview_widgets_<account>`. Below it sits a two-column grid:

- **Mood today** quick row of six moods + **Mood · the last 30 days** chart with average.
- **Focus this week** day bars and **Status mix** donut with flow/signal/life/motion counts.
- **Habits · N today** card with every top-level habit's ring, progress bar, value and target.

Nothing on Overview is a second database: each widget reads the same rows every other page writes.

### Today

<p align="center"><img src="assets/screenshots/today.png" alt="Today page" width="100%"></p>

A calm slice of the day, not the whole database:

- Greeting/hero, open and settled counts, week rhythm, and three summary tiles.
- The top of the task tree (capped at six top-level entries) with full row actions and expansions.
- **Agenda** card: all open, started (start date empty or ≤ today), non-snoozed tasks due in the
  past, today or within the next seven days, sorted by due date then manual order. Overdue tasks
  come first, the header counts overdue vs due-within-7-days, rows show due/status/blocked badges,
  and **New dated task** opens the task editor. See [planning flow](#planning-flow).
- A seven-day feeling strip with average mood, day streak and a link to the Mood page.

### Tasks

<p align="center"><img src="assets/screenshots/tasks.png" alt="Tasks page" width="100%"></p>

The full lattice. Search, All/Open/Settled filters, priority filters, tag chips with counts,
active facet chips with clear actions, nested rows, inline actions (pin, time, priority, edit, add
subtask, trash), and a **SMART LISTS** strip for saving/restoring/reusing search + filter views.
`SELECT` toggles checkbox mode and reveals the bulk action bar (**COMPLETE**, **REOPEN**,
**SNOOZE 1D**, **HIGH PRIORITY**, **UNDO** when available, **CLEAR SELECTION**). The top-bar
**New task** button opens the full task editor; there is no bottom quick-add composer. Chosen tags
stack at the front; `#travel #savings` means **both**.

Every row also shows due chips (`4d late`, `Yesterday`, `Today`, `Tomorrow`, `In 4d`, `Dec 24`),
`BLOCKED · N` when open blockers exist, `SNOOZED` while a snooze date is in the future, repeat
badges, category badges, priority chips, tracked time and project name.

**Chevron details.** Clicking the chevron expands an inline panel under a row with the complete
record: status, priority, category, projects, tags, repeat rule, tracked time, nested-task count,
created/updated/completed timestamps, dated reminders, description and Markdown notes rendered
with headings, paragraphs, bullets, numbered and task lists, quotes, fenced code blocks with
syntax highlighting, inline code with ligatures, rules, emphasis, strikethrough, links and
clickable mentions. **OPEN IN EDITOR** opens the full modal. The editor itself edits the Markdown
source.

**Markdown titles.** Task titles render bold, italic, strikethrough, inline code, links and live
`@mentions` on rows, subtasks, agenda rows and board cards; the editor title field edits source.

**Syntax highlighting.** Fenced blocks naming a language colour keywords/control flow, types,
strings, numbers, comments, functions, macros/attributes and markup; Rust, Python, JavaScript,
TypeScript, C, C++, Java, C#, Kotlin, Swift, Dart, Go, Zig, PHP, Ruby, Lua, Bash/Shell,
PowerShell, SQL, JSON/JSONC, YAML/TOML/INI, HTML/XML/SVG, CSS/SCSS/LESS, Haskell, Elixir, Erlang,
R, Julia, Scala, Dockerfile, Makefile, GraphQL, diff and Markdown are covered. Fenced and inline
code use the bundled **FiraCode Nerd Font** with OpenType ligatures; unknown languages stay plain.

**Mentions.** Write `@<kind>-<id>` in Markdown notes — `@task-44`, `@habit-10`, `@journey-2`,
`@journey-entry-5`, `@reading-2`, `@reading-item-8`, `@mood-32`, `@category-17`, `@project-9`,
`@profile-1`, `@workspace-1`. Resolvable handles in the current account render as clickable accent
pills with icon and title, opening the matching editor/page; unknown handles stay plain. Mention
pills never inherit task strikethrough and truncate inside narrow cards. A copyable `@kind-id`
chip sits beside entities (task details/editor, habit cards/editor, journey and moment headers,
reading panels/items, recent moods, category cards, structure rows) — click to copy the handle and
toast confirmation.

### Board

<p align="center"><img src="assets/screenshots/board.png" alt="Board page with 22 status columns" width="100%"></p>

The 22 built-in statuses plus any custom statuses you add are columns. Cards are top-level tasks
only; nested work counts in an `N nested` badge. Columns wrap and drag-and-drop changes a card's
status. Clicking a column title opens its editor. The top-bar button is **New** with two choices:
**Task** (opens the task editor) and **Status** (opens the status builder; saving a custom status
automatically creates its board column). New tasks come from that dropdown, not inline column
composers.

### Habits

<p align="center"><img src="assets/screenshots/habits.png" alt="Habits page with week cells" width="100%"></p>

The first card is **this week in cells**: a sliding seven-day window, one row per habit, full tone
for a met goal, wash for partial progress, empty for a missed day, today outlined. Below: per-habit
rings, seven-day bars, 30-day consistency, reminder times and `EDIT`. On the Habits page the
top-bar date pill opens a month calendar picker (month arrows, year jump via **Go to month**, TODAY,
future locked). The whole page reads/writes the active anchor day: cards, rings, direct numeric
input, `-`/`+`, Boolean toggles, checklist ticks and the header kicker/count. Past dates can be
logged independently. Habit editor also carries **GRACE** days (0–3), mode (Quantity/Boolean/
Checklist), reminders, categories and a full month calendar for arbitrary history back to 1900.
Wellbeing controls (grace, skip today, pause/resume) are described under
[Wellbeing](#wellbeing).

### Mood

<p align="center"><img src="assets/screenshots/mood.png" alt="Mood page with quick moods and the month's weather" width="100%"></p>

A single feeling, timestamped. The quick row holds six core moods; tapping one logs it at once.
The top-bar **New mood** opens the editor for a note and optional SVG mark. **ALL 78 MOODS** opens
the searchable picker of 78 moods in 9 families (Core, Bright, Warm, Steady, Low, Tired, Anxious,
Angry, Complex) with emoji, label, score 1–6 and a written line. The page shows the month's average,
weather line, distribution bars, 32-day streak and recent entries with edit pencils. Notes can
contain `#tags`, which are parsed at export time and included in the mood journal CSV and palette
full-text index. See [Wellbeing](#wellbeing) for tags, CSV and the wellbeing flow diagram.

### Reading list

<p align="center"><img src="assets/screenshots/reading.png" alt="Reading list page" width="100%"></p>

A queue of pages worth coming back to. Lists sit on the left (Inbox by default, create/remove),
saved links on the right; each row can be marked read (`✓` toggle), opened in the browser, removed,
copied as an `@reading-item-id` mention chip, and carries a date, host, progress bar and optional
highlight. The page also holds the extension bridge token and the `New link` composer.

- **Reading progress.** Every row has a 0–100% bar with `−` / `+` buttons that step by 10% and save
  to SQLite immediately; reaching 100% automatically marks the row read. Existing databases migrate
  in place, adding `progress` and `highlights` with 0 and empty defaults.
- **Highlights.** Each item holds one highlight or note. Click **ADD HIGHLIGHT** (or the pencil
  next to an existing one), type inline, press `Enter` to save or `Esc` to cancel. Saved highlights
  show with a star and can be edited in place; the text is indexed by FTS5 and exported in
  archives.

<p align="center"><img src="assets/screenshots/reading-progress.png" alt="Reading list rows with progress bars, plus/minus controls and inline highlight editor" width="100%"></p>

### Journeys

<p align="center"><img src="assets/screenshots/journeys.png" alt="Journeys page with dated moments" width="100%"></p>

A journey is a collection with a timeline: a name, a note, a colour, a start date and dated moments
with a day (`YYYY-MM-DD`), a title, a note and an optional link. Days sort newest first; each moment
can be opened or removed, copied as `@journey-entry-id`, and imported from the browser extension.
Use journeys for trips, projects and seasons of a life — anything that reads as a sequence rather
than a checklist.

### Insights

<p align="center"><img src="assets/screenshots/insights.png" alt="Insights page with status counts and widgets" width="100%"></p>

Quietly measured: four stat tiles (settled ratio, habits today, 30-day mood average, week rhythm),
a bar for every built-in/custom status, status-family donut, this week's habit bars, day-by-day
kept bars, thirty-day mood curve, thirty-week habit heatmap and mood-routine correlations. The
header carries **EXPORT CSV**, **PNG**, **REVIEW** and days tracked. **EXPORT CSV** writes and copies
a structured spreadsheet; **PNG** writes a 1040×620 offline infographic; **REVIEW** opens the weekly
review overlay. Full details and the pipeline diagram are in the [Insights](#insights) reference
section below.

### Categories

<p align="center"><img src="assets/screenshots/categories.png" alt="Categories page with seeded, coloured category cards" width="100%"></p>

Categories are reusable coloured labels shared by tasks and habits; each account is seeded with 15
(Quit a bad habit, Art, Task, Meditation, Study, Sports, Entertainment, Social, Finance, Health,
Work, Nutrition, Home, Outdoor, Other). Create/edit/delete from the page or top-bar **New category**;
deleting keeps tasks/habits and leaves them uncategorised. Every category has a name, glyph and one
of nine palette colours (Clay, Olive, Plum, Rose, Pink, Magenta, Coral, Lavender, Amber). The
searchable **111-glyph inline vector icon library** supports names/synonyms (fitness, sleep, money,
quit), group chips (Sports, Health, Food, Money, Study, Work, Travel, Home, Nature, Media, Social,
Tech, Art, Habits, Weather, Symbols), fuzzy typo tolerance, live preview, `Enter` save and `Esc`
close. Categories appear on task rows, habit cards, editors and counts.

<p align="center"><img src="assets/screenshots/category-editor.png" alt="Category editor with name field, icon picker and colour swatches" width="100%"></p>

### Statuses

The status manager. Every built-in and custom status is listed in its family card (Flow, Signal,
Life, Motion) with badge, bracket code, settled flag, task count and board-column state.
**New status** opens the builder (name, searchable icon, glyph fallback, colour, group, settled).
Each row has **REMOVE COLUMN** / **ADD COLUMN**; custom statuses carry a pencil to edit and a
delete button that moves their tasks back to to-do. Removing a custom status's column keeps it
available under `+ COLUMN`.

### Structure

<p align="center"><img src="assets/screenshots/structure.png" alt="Structure page showing many-to-many chips" width="100%"></p>

The membership editor. Every profile, workspace and project lists memberships as clickable chips
(profile_workspaces, workspace_projects); chips toggle relationships. `NEW PROFILE / NEW
WORKSPACE / NEW PROJECT` create at that level; rename/delete sit at row edges; default containers
are labelled.

### Trash

<p align="center"><img src="assets/screenshots/trash.png" alt="Trash page in its empty state" width="100%"></p>

The recovery surface. Deleting a profile/workspace/project re-homes children; deleting a task moves
the whole subtree here as a serialized snapshot (including due/start/snooze/planning fields,
projects, tags). Restore returns items to their exact place and remaps ids if the original ids were
reused; permanent delete is explicit.

### Profile

<p align="center"><img src="assets/screenshots/profile.png" alt="Profile page with photo, accent and account details" width="100%"></p>

The account itself: photo (native async picker, crop modal square or circle), name/email (duplicate
emails rejected), password change (verifies current), ledger totals, accent swatches and sign
out. Avatars live in `avatars/`; the accent applies across both skins and all pages.

### Sync

<p align="center"><img src="assets/screenshots/sync.png" alt="Sync page with cloud, backups and folder sync" width="100%"></p>

Everything that leaves the local ledger: direct Google Drive/OneDrive/Dropbox sync, local snapshots
with `CHECK LIVE`, `VERIFY LATEST`, per-row `CHECK`, `RESTORE`, `KEEP 8`, **PORTABLE ARCHIVE**
(`EXPORT ARCHIVE`, `IMPORT LATEST`) and **REPAIR DATABASE**, plus no-account folder/WebDAV
fallback. Full operational details, formats and the safety flow diagram are under
[Backups and direct cloud sync](#backups-and-direct-cloud-sync).

### Settings

<p align="center"><img src="assets/screenshots/settings.png" alt="Settings page" width="100%"></p>

App-level behaviour: **PINNED FIRST** moves pinned tasks to the top of Tasks, Today and Board
(stored in `settings.pinned_first`); intentionally separate from account/Profile and Sync.

### About

<p align="center"><img src="assets/screenshots/about.png" alt="About page with updates and project links" width="100%"></p>

The mark, current version (`1.0.0`), GitHub release checks and install, project and extension links.
See [Automatic updates](#automatic-updates).

---

---

## Browser extension

<p align="center" id="bridge-and-cli"><img src="assets/diagrams/browser-bridge.svg" alt="Browser extension talks to a token-guarded localhost bridge that writes into Lattice's SQLite file; the CLI writes directly to SQLite" width="100%"></p>
<p align="center"><sub><em>Bridge and CLI — the browser popup uses a token-guarded localhost bridge; the terminal CLI writes straight to the ledger.</em></sub></p>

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
binds to loopback only and forwards operations to the app event loop over an `mpsc` channel. It
writes the same SQLite reading/journey tables as the UI and reloads views; the FTS index refreshes
on the next reload. Full install notes live in [`extensions/README.md`](extensions/README.md).

**CLI counterpart.** `lattice --capture "<line>"` writes tasks directly to SQLite (signed-in
account, quick-capture grammar, planning dates); `--version` and `--help` exit immediately without a
window. See [Automations, shortcuts, CLI and performance](#automations-page-shortcuts-cli-and-performance).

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

### Custom statuses and boards

Any account can add or edit its own statuses from **Board → New → Status**, from **Statuses**, or
with the pencil on any custom status row:

- **Name, icon, glyph, colour, group.** Give the status a name (for example *blocked*, *waiting*,
  *review*), pick an icon from the same searchable 111-glyph vector library used by categories
  (search by meaning or filter by group chip, or choose **NO ICON**), optionally keep a one-character
  glyph fallback (`◆ ● ▲ ■ ★ ✦ ⚑ ✓ ◐ → ♦ ☐`), a tone (Accent, Olive, Blue, Plum, Teal, Rose) and the
  family it belongs to (Flow, Signal, Life, Motion). Custom status badges show the chosen icon
  tinted in the status colour everywhere; built-in statuses stay fixed.
- **Edit any custom status.** The pencil in the Statuses page or in the builder's existing-status
  list reopens the builder prefilled; saving updates the name, icon, glyph, colour, group and
  settled flag in place without touching its board column or tasks.
- **Settled toggle.** Mark a custom status as settled to make it stop counting toward open, like
  `done` and `canceled`; otherwise it behaves like an open status.
- **Automatic board column.** Saving writes the definition to `custom_statuses` and immediately
  appends its column (`custom-<id>`) to `board_columns` - no extra step to create the board.
- **Everywhere statuses live.** Custom statuses appear in the task editor's status grid, the inline
  row chooser, board columns and the MOVE menu, insights counts, search/filter lists, and their
  code is shown as `[glyph]` (for example `[◆] blocked`). Removing a column keeps the custom status
  available under `+ COLUMN`; removing the custom status itself in the status builder moves its
  tasks back to to-do and deletes its column.

### Priorities

| Code | Meaning |
| --- | --- |
| `P0` | critical |
| `P1` | high |
| `P2` | medium |
| `P3` | low |
| `P4` | someday |
| `P5` | unset |

### Nesting

Nesting is unbounded. Add a nested task from the task editor or with the row's `+` action;
the editor lists children and lets you nest under any task. A task row shows its
parent/child relationship, and deleting a parent sends the whole subtree to Trash.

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

- Title, one-line description and a scrollable Markdown note (written in Markdown and rendered
  from the task row's chevron - see below), with a copyable `@task-<id>` mention chip beside the
  modal header once the task exists.
- All 22 built-in statuses plus any custom statuses (the four families are visually grouped).
- All six priorities.
- Project chips (many-to-many) belonging to the current account.
- Category chip (one per task) picked from the account's categories - or create them on
  Categories.
- Tag field with search, multi-select and create-many.
- Subtasks: add, edit and remove without leaving the parent.
- Time: timer state and manual minutes.
- **REMINDERS**: add as many dated reminders as needed (`YYYY-MM-DD HH:MM`) with an optional note
  per reminder; each can be removed independently.
- **PLANNING** (after Repeat): DUE and START fields (`YYYY-MM-DD`, digit/hyphen filtered, max 10
  chars), quick chips TODAY / TOMORROW / NEXT WEEK / CLEAR DUE and START TODAY / START TOMORROW /
  CLEAR START, plus SNOOZE 1D / SNOOZE 3D / CLEAR SNOOZE, a due badge and `SNOOZED UNTIL date`
  when active. Save validates shapes and start ≤ due; errors appear in the toast and inline error.
- **TEMPLATES**: chips for saved templates (click to apply, `x` to remove) and **SAVE AS
  TEMPLATE**, which serialises the current draft under its title.
- **DEPENDS ON** (existing tasks): toggles listing other open tasks and chosen blockers; cycles are
  refused with a toast. New drafts show “save the task first”.
- **Automations** run after saving an open task when enabled (add `#focus`, add `#due-soon`, pin
  P0). Every save of an existing task first writes the previous row into `revisions`.
- `Create task` / `Save task`, `Cancel`, `Esc`. The title is Markdown source; description/notes are
  plain/Markdown drafts committed only when saved.

The custom title bar's maximize button toggles between maximized and restored using the native
window state, so a maximized window can always be restored with another click.

### Recurring tasks

<p align="center"><img src="assets/screenshots/recurring-task.png" alt="Task editor with repeat rules, interval and weekday picker" width="100%"></p>

Any task can repeat. Open the task editor and use the **REPEAT** section:

- **Never / Daily / Weekly / Monthly / Yearly** - pick a cadence.
- **Every N days, weeks, months or years** - step the interval from 1 to 999.
- **Weekly weekdays** - for Weekly, tap any of M T W T F S S to choose the days; leave them empty
  to repeat on the same weekday the task was completed. `NEXT` previews the date of the next copy.
- **Done creates the next copy.** When a recurring task is marked Done (from the row picker, board
  drag or task editor), the original stays in Done and a fresh copy is created in To-do. The copy
  keeps the title, description, markdown notes, projects, tags, priority, category, time label and
  repeat rule, and gets a new anchor date. Cancelling a recurring task does not spawn anything.
- **No backlog flood.** The next date is computed from the anchor (or today, whichever is later),
  so completing an overdue task creates one future occurrence, not a pile of missed ones.
- Recurring tasks carry a teal repeat badge on their row, e.g. `WEEKLY · Mo/We/Fr` or `EVERY 2 WEEKS`.

---

### Due dates, start dates and the agenda

<p align="center"><img src="assets/screenshots/task-planning.png" alt="Task editor PLANNING section with due and start date fields, quick date chips and due badge" width="100%"></p>

The task editor carries a **PLANNING** section right after Repeat. **DUE** and **START** accept
strict `YYYY-MM-DD` dates, with quick chips for today, tomorrow, next week and clearing either
field. Dates are validated before saving (`validate_plan_dates`): bad shapes are rejected with a
toast + inline error, and a start date after the due date is refused. Both fields are stored on the
task (`due_date`, `start_date`) via `set_task_planning`, survive snapshot restore and travel with
tasks to Trash and back through `TaskNode` (`#[serde(default)]` fields keep older trash snapshots
loadable).

<p align="center" id="planning-flow"><img src="assets/diagrams/planning-flow.svg" alt="Task planning flow: capture and validation, row badges and agenda, snooze, dependency cycle guard, automation rules, templates and bulk undo" width="100%"></p>
<p align="center"><sub><em>Planning flow — from typed date to Today agenda, with blockers, snooze, automations, templates and bulk undo around the same task row.</em></sub></p>

| Field | Format / values | Behavior |
| --- | --- | --- |
| `due_date` | `YYYY-MM-DD` or empty | Days until/since due drives chip text and tone; overdue tasks count in Agenda header |
| `start_date` | `YYYY-MM-DD` or empty | Empty = started; future start hides the task from Agenda until that day |
| `snooze_until` | `YYYY-MM-DD` or empty | Future date hides from Agenda; equality → visible again |

**Editor quick chips.** DUE row: TODAY, TOMORROW, NEXT WEEK, CLEAR DUE. START row: START TODAY,
START TOMORROW, CLEAR START. SNOOZE row: SNOOZE 1D, SNOOZE 3D, CLEAR SNOOZE. Chips set the draft
only; nothing is written until **Save changes**. `date_iso(offset)` resolves relative days from
local today in the UI.

**Row badges.** Every task row shows a compact due chip computed by `due_badge(due, today)`:
`4d late` / `Yesterday` in accent red for overdue, `Today`, `Tomorrow` / `In 4d` in plum or teal
for soon, and `Dec 24` / `Jan 2 2027` in muted ink for later dates. The chip has a calendar icon
and lives beside project, tags, repeat badge, time label and priority.

**Today Agenda.** `agenda_tasks()` builds the list:

- include only tasks where `!status.settled()`, `due_date` is non-empty, `due_date ≤ today + 7`,
  `!is_snoozed(snooze_until, today)`, and start date is empty or ≤ today;
- sort by `(due_date, position, id)` so overdue tasks come first, then soonest due date and manual
  order;
- show up to eight rows with full task-row actions; header shows overdue count and total due within
  seven days; footer link reveals “+N more dated” and **New dated task** opens the task editor.

**Quick capture.** `due:` and `start:` accept `today`, `tomorrow`, `yesterday`, `next-week`/`nextweek`,
`none` or a strict ISO date; resolved values become live `DUE`/`START` preview chips and are saved
right after the task insert. Invalid values stay as title words.

**Deletion / restore.** Task `TaskNode` snapshots carry `due_date`, `start_date`, `snooze_until`,
so restoring from Trash re-inserts planning fields; archives and snapshots preserve them too.

### Snooze and dependencies

<p align="center"><img src="assets/screenshots/task-dependencies.png" alt="Today task rows and agenda showing due badges, BLOCKED counters and snoozed tasks hidden from the agenda" width="100%"></p>

**Snooze.**

- `snooze_until(today, days)` computes `today + max(days, 1)`; `SNOOZE 1D` / `SNOOZE 3D` set the
  draft date and `CLEAR SNOOZE` empties it. `is_snoozed(snooze, today)` is true only while the date
  is strictly in the future, so a snoozed task returns on the day itself.
- While snoozed, the task is excluded from the Today Agenda; its row shows `SNOOZED`; the editor
  shows `SNOOZED UNTIL <date>`. Snoozing never changes status, due date, priority or tags.
- Snooze is persisted with `set_task_snooze`; `TaskNode` and archives include `snooze_until`.

**Dependencies.**

- `task_dependencies(task_id, depends_on_id)` has a composite primary key and cascading foreign
  keys. It is loaded into each `TaskItem.blocked_by` in `load_tasks`; `set_task_dependencies`
  replaces the set on save.
- Existing tasks show **DEPENDS ON** chips listing up to 28 other open tasks (plus any already
  chosen closed blocker so it can be removed). Clicking an unchosen chip adds the blocker; clicking
  a chosen chip removes it. New unsaved tasks show “save the task first”.
- `would_create_cycle(task, depends_on, edges)` performs a depth-first walk from the candidate
  through existing blocker edges; self-dependencies, direct loops and indirect loops are refused
  with the toast `That dependency would create a loop`. A diamond graph is allowed because it has
  no cycle.
- `open_blocker_count(task)` counts blockers whose status is not settled. Rows with one or more
  open blockers show `BLOCKED · N` with a ban icon; when the blocker is completed/canceled the
  count drops on the next reload. Dependencies are preserved across snapshots and archive imports;
  task deletion cascades dependency rows.

**Tests.** Pure helpers cover snooze date rollover across month/year/leap boundaries, future-only
hiding, cycle detection for chains, diamonds, unreachable edges and self edges, plus UI QA verified
Agenda exclusion and badges.

### Templates and bulk actions

<p align="center"><img src="assets/screenshots/task-bulk.png" alt="Tasks page in select mode with row checkboxes and the bulk action bar" width="100%"></p>

**Task templates.**

| Template field | Stored as | Applied to |
| --- | --- | --- |
| `name` | Template key, title of saved draft | Chip label and palette command |
| `title`, `description`, `notes` | Strings | Title, description, notes |
| `status_key`, `priority_key` | Enum key strings | Status and priority |
| `tags` | String array | Tags (existing tags preserved on apply) |
| `project_ids` | Id array | Project memberships |
| `category_id` | Optional id | Category selection |
| `repeat`, `repeat_interval`, `repeat_days` | Repeat rule | Repeat settings (anchor resets on save) |

- Templates live in `task_templates(account_id, name, payload JSON)` with `UNIQUE(account_id,name)`;
  `save_task_template` upserts by name. `SAVE AS TEMPLATE` in the editor requires a non-empty title
  and shows `Template saved · <name>`; applying overwrites draft fields but keeps the task id,
  due/start/snooze dates, reminders and subtasks.
- Each template also appears in the palette as **New from template · name**: `open_template_editor`
  opens a brand-new task editor, then applies the template. Clicking `x` on a chip removes the
  template from SQLite.

**Bulk actions and undo.**

- `SELECT` on the Tasks page toggles `bulk_mode`; every row shows an 18×18 checkbox after the
  chevron. Selected rows persist while scrolling and filtering until **CLEAR SELECTION** or leaving
  bulk mode.
- The bulk bar exposes:

| Action | Effect on each selected task |
| --- | --- |
| `COMPLETE` | status → Done (sets done_at; no recurring duplicate spawned) |
| `REOPEN` | status → To Do (clears done_at) |
| `SNOOZE 1D` | `snooze_until = today + 1` |
| `HIGH PRIORITY` | priority → P1 High |

- Before applying, `bulk_apply` snapshots `(id, status, priority, snooze_until)` for every selected
  task. After success it reloads data, flashes `Bulk <action> · N tasks · Undo available`, and
  reveals **UNDO**. `bulk_undo_last` takes the snapshot, calls `set_status`, `set_priority` and
  `set_task_snooze` for each row, reloads and flashes `Undid bulk action · N tasks restored`.
  Selection is kept after an action so it can be undone or repeated.

### Smart lists and full-text search

<p align="center"><img src="assets/screenshots/smart-lists.png" alt="Command palette showing a FULL TEXT match from a task description above the Tasks smart list strip" width="100%"></p>

<p align="center" id="search-pipeline"><img src="assets/diagrams/search-pipeline.svg" alt="Search pipeline: indexed source rows, FTS5 virtual table, prefix AND query builder, bm25 snippets, palette merge and saved smart lists" width="100%"></p>
<p align="center"><sub><em>Search pipeline — live rows feed an FTS5 index rebuilt on reload; prefix queries return ranked snippets merged into palette results, while smart lists store Tasks facets.</em></sub></p>

**Smart lists.**

- The Tasks page has a **SMART LISTS** strip. **SAVE THIS VIEW AS A SMART LIST** / **SAVE VIEW**
  opens a one-line name field prefilled from the active search (or “All/Open/Settled tasks”), focused
  for typing. `Enter` submits, `Esc` cancels.
- A saved view stores `{name, query, filter, priority, project_id, tag}` plus an id in
  `saved_views(account_id, name, payload JSON)` with `UNIQUE(account_id,name)`; saving an existing
  name updates it in place.
- Clicking a chip applies all facets at once: `go(Page::Tasks)`, `search = query`, `filter` from
  `all|open|settled`, `priority_filter` from key (`unset` omitted), `project_filter = project_id`,
  and `tag_filter` set to the single stored tag. `x` on a chip deletes the view. The palette also
  lists every view under **Smart lists** as **Open smart list · name**.
- Smart lists survive reloads, account switches, snapshots and archive round-trips.

**Full-text search.**

| Piece | Behavior |
| --- | --- |
| Index storage | SQLite FTS5 virtual table `search_index(account_id UNINDEXED, entity_kind UNINDEXED, entity_id UNINDEXED, title, body, tokenize='unicode61')` |
| Indexed rows | Tasks (title, description, note), habits (name, note), reading items (title, note, highlights, url), journeys (name, note), journey entries (title, note, url), moods (emoji + mood label + line, note), categories (name), projects (name) |
| Rebuild | `rebuild_search_index(account)` runs at the end of every `reload()`: collect entries, delete index rows for the account, insert fresh rows; FTS shadow tables are excluded from archive exports |
| Query builder | `fts_match_query(raw)`: split whitespace, keep alphanumeric + `_`, turn each surviving word into `term*`, join with ` AND `; punctuation/quotes/operators are stripped; no usable terms → no hits |
| Ranking/snippets | `search_fts(account, needle, 14)` filters `account_id` and `MATCH`, orders by `bm25(search_index)`, returns `snippet(search_index, 4, '«', '»', '…', 12)` with match markers |
| Palette merge | fuzzy commands + live entities rank first (cap 60); FTS `FULL TEXT` items use kind icon/label + snippet hint, appended while under cap, deduplicated by `PaletteAction` equality |

Unit tests cover prefix terms, operator/punctuation stripping, Unicode terms, saved-view JSON and
the temp-database integration test proves a body-only word (`xylophone` in a task description) is
returned with its title.

---

## The board

The board's columns are not a fixed workflow: they start with all 22 built-in statuses, grow
automatically with each custom status created via **+ NEW STATUS**, and each column can be
edited, moved, removed or re-added.

<p align="center"><img src="assets/screenshots/column-editor.png" alt="Board column editor" width="100%"></p>

The column editor exposes:

- **EDIT** — the full task modal for that card.
- **MOVE** — a status picker that moves the task to another column.
- **REMOVE** — sends the task to Trash.
- The column header's pencil opens the same editor; the `x` removes a column; `+ COLUMN` restores
  a missing one (the button only appears while a status is missing).

Only top-level tasks are cards; nested tasks are visible in the task editor and counted in the
`N nested` badge.

---

## Habits

A habit has a colour, a category, a weekday schedule, any number of daily reminder times, a note
and one of three **modes**: Quantity (a unit and goal), Boolean (one tap a day) or Checklist
(nested habit items).

### Three modes: Quantity, Boolean and Checklist

Every habit editor starts with a mode switch:

- **Quantity** - the classic counted habit: a unit (`pages`, `bottles`, `minutes`, `entries`), a
  goal, a step and optional backfilled calendar history.
- **Boolean** - one tap a day: done or not done. Tap the card or `MARK DONE` to toggle today
  between done and not done; no unit, goal or step to configure. Week cells, month history,
  consistency, insights and overview all treat it as a 1 / 0 goal.
- **Checklist** - a nested checklist of habits. Completing the main habit means ticking every leaf
  item. There is no unit or goal to configure on the parent; its progress is derived from its items.

<p align="center"><img src="assets/screenshots/habit-checklist.png" alt="Checklist habit editor with nested items that are habits themselves" width="100%"></p>

Checklist habits in detail:

- **Items are real habits.** Each checklist item is stored as a habit with a parent, so it can be
  opened with the pencil to become a counted Quantity habit (e.g. *Read - 20 pages*) or even its
  own nested Checklist.
- **Nest as deep as you like.** The composer adds an item to the root of the checklist; tap `+` on
  any row to add a sub-item under it. The label shows where the next item will land, and
  `ADD TO ROOT` returns to the top. Remove a row with its bin; children go with it.
- **Ticking.** On the Habits page, every leaf has a checkbox. Ticking a group row toggles every leaf
  beneath it. Tick all leaves and the parent habit rings complete; the card shows `done / items`
  and partial progress (`1 / 2 items`, 50%) along the way. `TICK ALL` / `CLEAR ALL` does the branch
  in one click.
- **Derived progress everywhere.** Week cells show `done/total` for checklist days, month
  consistency and insight bars use leaf completion, and the reminder fires until every leaf is
  ticked.
- **Draft trees for new habits.** Before the first save, items and nested sub-items live in the
  editor as a draft tree and are written in order when you press **Save habit**.
- **Switching back.** Turning a Checklist into Quantity promotes its direct children to top-level
  habits instead of hiding or deleting them. The past-progress backfill calendar remains a Quantity
  feature; checklist history comes from ticking items day by day.

### This week, in cells

The Habits page opens with a sliding seven-day window:

- **full tone** — the day met the goal;
- **wash** — partial progress;
- **empty** — no progress;
- today outlined; weekday initials and day numbers on top; the amount inside each cell.
- **Click a cell to go back in time and edit that day.** Clicking any cell opens an inline editor
  under the header: Quantity habits show a numeric field pre-filled with that day's amount plus
  **SET** / **CLEAR** (`Enter`, `Tab`, `Esc` work too); Boolean and Checklist habits offer
  **MARK DONE / TICK ALL** and **CLEAR**. Saving writes directly to that day's habit log and every
  ring, bar, consistency cell and insight updates. The arrow buttons beside the week label page back
  through earlier weeks (up to 10 years), so any past day can be corrected.
- **Year shown everywhere it matters.** The top-bar date pill includes the year
  (`Wednesday 16 December 2026`), and the Habits calendar header shows the displayed week's year
  in accent just to the left of the week label (`2026 THIS WEEK`).
- **Jump to any date with the top-bar calendar pill.** On the Habits page (and only there) the
  pill is clickable. It opens a month calendar popover with previous/next month arrows and a
  **TODAY** shortcut. Click the `December 2026` title
  inside the popover to open **Go to month**: type a four-digit year (1900-2200) directly, step the
  year with its arrows, and pick any of the twelve month chips to jump straight to that month's day
  grid - no repeated month-by-month clicking. Choosing a past date updates the pill to that day and
  moves the seven-day window so it ends on the chosen date, ready to click and edit any habit on any
  of those days; the earlier-week arrows keep paging backwards from there. Future dates are dimmed
  and locked, and the pill stays a plain label on every other page.

- **The selected date is the logging day.** Everything on the Habits page follows the date pill:
  habit cards, rings, the header percentage/count, the seven-day bars and every control - direct
  numeric input, `-` / `+`, Boolean toggles and checklist ticks - read and write that chosen day
  only. Logging today and then picking another date leaves each day's logs independent; returning to
  **TODAY** shows today's logs untouched. The week-cell editor still edits whichever cell day you
  click, independently of the active day. While a past date is active the kicker and counter say
  `Habits · logging for Friday 14 February 2025` so there is no ambiguity.

Below it, every habit has a ring, seven-day bars, a 30-day kept strip, its reminder times and
`EDIT`. The progress number on a Quantity card is editable: type a value such as `24` and press
`Enter`, `Tab` or click away to set that day's progress directly; `-` and `+` still step it by the
habit's configured step (for example 5 pages at a time). Every habit can carry a shared category
chip; the category icon and colour appear on its card and in the habit editor.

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

Habits and tasks both support **multiple reminders**, stored in the `reminders` table
(`kind = habit | task`, `owner_id`, `at`, optional `note`, `last_fired`, `position`).

<p align="center"><img src="assets/screenshots/habit-reminders.png" alt="Habit editor with several daily reminder times" width="100%"></p>

**Habits: several times a day.** The habit editor's **REMINDERS** section holds a list of `HH:MM`
times. Tap **ADD TIME** (it suggests 08:00, 12:00, 18:00, 21:00, then 09:00) or press `Enter` in a
time field; remove any row with its x. That matches a ritual split across the day: for example a
walk at 08:00, 12:00, 18:00 and 21:30. The weekday schedule applies to every time in the list.

- A quiet in-app toast is checked every 20 seconds.
- Each time fires at most once per day on scheduled weekdays, and only while the habit is still
  incomplete (Quantity amount below goal, or Checklist leaves not all ticked).
- If the app was closed through several times, the latest due time fires once and the earlier due
  rows for that habit are marked together, so there is no pile of late toasts.
- Existing single habit reminders migrate automatically into this list; the first time is mirrored
  in `habits.reminder` for compatibility.

<p align="center"><img src="assets/screenshots/task-reminders.png" alt="Task editor with multiple dated reminders and notes" width="100%"></p>

**Tasks: several dated reminders.** The task editor's **REMINDERS** section has one row per reminder:
a date-time field (`YYYY-MM-DD HH:MM`) and an optional note. **ADD REMINDER** starts with the next
whole hour. Each row is independent; remove it with the bin.

- Task reminders fire once when their local date-time is reached; `last_fired` stores the firing
  stamp.
- Done or Canceled tasks stay quiet, and any overdue reminders for a task fire together once.
- Reminders belong to the account and are deleted with a habit (including nested checklist items)
  or when a task goes to Trash.
- In-app only: there is no OS notification service.

### Notification center

<p align="center"><img src="assets/screenshots/notifications.png" alt="Notification center with reminders and toast log" width="100%"></p>

Every toast the app shows - quiet reminder alerts, saved confirmations, copies, imports and error
messages - is also collected in a notification log. A bell button sits in the top bar beside search:

- **Red dot for unread activity.** When a toast or reminder fires, the bell shows a red dot and the
  button border tints red. Opening the center marks everything read and clears the dot; new toasts
  that arrive while the panel is open turn the dot back on immediately.
- **Scrollable log, newest first.** Each row has its type icon (a red bell for `REMINDER`, accent
  sparkles for `NOTIFICATION`), a type label, the timestamp and the full message text. The last 300
  entries are kept per account in the `notifications` SQLite table, so the history survives closing
  and reopening the app and switching accounts.
- **Always visible.** The bell lives in the top bar on every page, including Settings and About.
  Click it again, click the backdrop, or press `Esc` to close the panel; **CLEAR ALL** deletes the
  saved log for the current account, and **MARK READ** appears if new unread entries arrived while
  the panel was open.
- **Toasts still behave normally.** The brief bottom toast still appears and fades after a couple of
  seconds exactly as before; the notification center is an additional durable log, not a replacement.

---

## Wellbeing

<p align="center"><img src="assets/screenshots/wellbeing.png" alt="Command palette showing wellbeing commands: pause habit tracking and export mood journal" width="100%"></p>

Wellbeing is where Lattice makes consistency kind. Two independent systems — flexible habit
scoring and the mood journal — feed the same Insights formulas, so a planned rest or a vacation
never looks like a failure.

<p align="center" id="wellbeing-flow"><img src="assets/diagrams/wellbeing-flow.svg" alt="Wellbeing flow: habit inputs, ratio and grace engine, mood entry, #tags and CSV export, habit and mood surfaces across the app" width="100%"></p>
<p align="center"><sub><em>Wellbeing flow — habit logs, skips, pauses and grace feed one ratio engine; mood notes feed tags, CSV export and the journal surfaces.</em></sub></p>

### Flexible habit scoring

**Habit logs.** `habit_logs(habit_id, day, amount)` stores one amount per habit per local calendar
day. Quantity habits compare amount to `goal`; Boolean and Checklist modes use amount ≥ 1 on a leaf.
Checklist parents derive progress from leaves (done leaves / total leaves). Every past day can be
edited from the Habits week cells, the month calendar (1900–2200), or direct progress inputs.

**Grace days (0–3).** A habit carries `grace_days` set from the **GRACE** row in the habit editor.
Grace changes the weekly rate only, not the raw logs:

```text
habit_rate(id) = grace_average(7 daily ratios, grace_days)
grace_average(ratios, n):
  sort ratios ascending; drop the lowest min(n, len - 1) days;
  return the mean of the remaining days (at least one day always kept)
```

A grace of 1 turns `[1,1,1,1,1,0,0]` into 5/6; grace 2 into 1.0. Zero grace is the plain mean.

**Skips and pauses.**

| Mechanism | Table | Scope | How it is set |
| --- | --- | --- | --- |
| Skip today | `habit_skips(habit_id, day)` PK both | One habit on one day | Palette command **Skip / Unskip today · habit** toggles today's row |
| Pause | `wellbeing_pauses(id, account_id, start_day, end_day, label, created_at)` | Whole account, inclusive day range | Palette **Pause habit tracking · 7 days** adds `today … today+6`; **Resume habit tracking** clears pauses |
| Grace | `habits.grace_days` | One habit's weekly average | Habit editor **GRACE** chips 0, 1, 2, 3 |

`habit_exempt(habit_id, day)` is true when a skip row exists for that habit/day or any pause range
covers the day. `habit_day_ratio` returns **1.0** for exempt days, so streaks, check-in days,
week rhythm, Today/Overview rings, week cells, consistency bars and the Insights heatmap all
treat a visited day as kept instead of missed. Because exemptions are evaluated inside the single
ratio helper, every surface stays consistent without special cases.

**Where it shows up.** Habits page (modes, history calendar, cards), Today and Overview habit
rings, Insights weekly bars / kept-by-day / thirty-week heatmap, plus palette status labels
(`Skip`, `Unskip`, `Paused`) and toasts.

### Reading progress and highlights

Reading items gained `progress` (whole percent 0–100) and `highlights` (one text string):

- Row controls `−` / `+` step by 10 and save immediately (`set_reading_progress`), clamping to
  0–100; reaching 100 automatically flips `read = 1`. A steady `100%` bar turns olive; partial
  bars use the accent.
- **ADD HIGHLIGHT** (or the pencil beside an existing highlight) opens an inline text field focused
  for typing; `Enter` saves to `highlights` (`set_reading_highlights`), `Esc` cancels. Saved
  highlights render with a star and remain editable.
- Existing ledger files migrate in place: both columns are added with defaults, so old items appear
  at 0% with empty highlights. Both fields are indexed by FTS5 and included in archives and
  snapshots.

### Mood journal tags and CSV export

Any mood note can carry hashtags: `Slow morning #calm #work, #deep_work!`.

- `extract_mood_tags(note)` scans `#` tokens, keeps Unicode alphanumerics plus `_` and `-`,
  lower-cases, trims edge `_`/`-`, removes duplicates and sorts. Bare `#` and `###` produce
  nothing; `#café` and `#日本` survive.
- **Export mood journal CSV** (palette -> Wellbeing) writes
  `exports/lattice-mood-journal-YYYYMMDD-HHMMSS.csv` with columns
  `Day, Timestamp, Mood, Score, Tags, Note` and every mood entry oldest first.
  `Tags` joins the extracted tags as `#tag #tag`; notes pass through standard CSV quoting
  (quotes doubled, commas/newlines quoted) and CRLF rows. The same CSV is copied to the clipboard
  and a toast confirms `Mood journal exported · exports/... · N entries · copied`.
- Mood notes are indexed by FTS5, so a word in a journal note is also discoverable through the
  command palette's **FULL TEXT** results.

---

## Mood

Mood is a first-class record, not a tag: each entry is timestamped, can carry a note and an SVG
mark, and can be edited or deleted later.

<p align="center"><img src="assets/screenshots/mood-editor.png" alt="Mood editor with 78 moods grouped by family" width="100%"></p>

- **78 moods in 9 families** — Core, Bright, Warm, Steady, Low, Tired, Anxious, Angry, Complex.
- The quick row holds six core moods; **ALL 78 MOODS** opens the full picker with search.
- Each mood carries an emoji, a label, a score (1–6) and a written line (“Good, gently.”).
- Entries are timestamped in local time (`moods`: id, account_id, ts, day, key, emoji, note, svg);
  the page computes the month's average, a weather line, distribution bars and a 32-day streak.
- Recent entries expose a pencil for re-opening; deletion is available in the editor.
- An SVG mark can be pasted inline or referenced with a `file://` path; the editor previews it.
- `#tags` in notes become journal tags at export/CSV time; notes feed FTS5 search.
- Mood averages flow into Overview, Today's seven-day strip, Insights (30-day curve and
  correlations), the weekly review stat and the Overview widget strip.

---

## Insights

No dashboards that lie. Every chart is computed from the same rows the other pages show, and every
report can leave the machine as a plain local file.

<p align="center" id="insights-pipeline"><img src="assets/diagrams/insights-pipeline.svg" alt="Insights pipeline: source facts and metrics, correlations, PNG infographic, CSV export, Insights page surfaces, weekly review and Overview widgets" width="100%"></p>
<p align="center"><sub><em>Insights pipeline — one set of metrics feeds the page cards, correlation card, CSV and PNG exports, weekly review and Overview widgets.</em></sub></p>

### The page, from top to bottom

1. **Header pills:** `EXPORT CSV`, `PNG`, `REVIEW`, and `30 DAYS TRACKED`.
2. **Four stat tiles:** Settled (`settled / total tasks`), Habits today (`habits done / root
   habits`), Mood avg (30-day mean mood score, 1–6), Week rhythm (mean habit ratio across roots
   for the last seven days, as a percent). Each has a coloured dot and a small footer.
3. **Every status, counted:** one progress bar per built-in status and every custom status, with
   badge icon, label, count and bar scaled to the largest count.
4. **Status families donut:** Flow / Signal / Life / Motion segments from status groups, with
   counts. Center shows total tasks.
5. **This week's habits:** per-root-habit seven-day mini bars, percentage from `habit_rate`
   (grace-aware, exemption-aware), and the configured target (`N items` for checklist, `yes / no`
   for boolean, `goal unit` for quantity).
6. **Kept, day by day:** seven vertical bars for the last seven days averaged across root habits,
   with the percent printed above and today highlighted.
7. **Thirty days of feeling:** area chart of the 30-day mood series, smoothed on days without an
   entry by carrying the last average; shows avg mood.
8. **The habit heatmap** and **correlations** cards below (see next sections).

### Habit heatmap

<p align="center"><img src="assets/screenshots/habit-heatmap.png" alt="Habit heatmap card with thirty weeks of daily completion cells" width="100%"></p>

The heatmap is a thirty-week, Monday-first calendar. Each cell averages `habit_day_ratio` for every
root habit on that date:

- Five intensity levels: `0` (no progress), `1` (<34%), `2` (34–66%), `3` (67–99%), `4` (≥99%,
  a perfect day). Today is outlined; days after today and outside the range are inactive muted
  cells; month labels appear when a week's Monday starts a new month; `M/W/F/S` weekday markers
  sit on the left and a LESS → MORE legend on the right.
- Header shows **perfect days** (level 4 count) and **average over logged days** (days with any
  progress), so untouched days do not drag the average down. No habits or logs simply renders a
  clean empty grid.
- `build_heatmap(today, weeks, ratio_for_day)` is pure and unit-tested: shape, Monday column
  starts, active counts, future placeholders, month labels, thresholds, perfect/logged averages.

### Export as CSV

**EXPORT CSV** in the Insights header (or palette **Export insights CSV**) writes
`exports/lattice-insights-YYYYMMDD-HHMMSS.csv` beside the database, copies the same text to the
clipboard, and confirms both in a toast. Repeated exports within one second receive `-1`, `-2` …
suffixes; an unwritable folder reports an error toast instead of crashing.

| CSV section | Columns / contents |
| --- | --- |
| Header | `Lattice insights,<generated>` · `Account,<name>` |
| Metrics | `Tasks total`, `Tasks settled`, `Tasks open`, `Settled ratio %` (1 decimal), `Habits done today` (`x of y`), `Habits today %`, `Mood average (30 days)` (2 decimals), `Week rhythm %`, `Days with a check-in (30 days)` |
| Statuses | `Status,Count` — one row for every built-in and custom status, including zeros |
| Habits | `Habit,Mode,Target,7-day %,Days kept` — root habits; target is `N items`, `yes / no` or `goal unit`; percent is `habit_rate * 100`; kept days counts days at 100% |
| Moods | `Day,Timestamp,Mood,Score,Note` — entries from the last 30 calendar days |

All rows use CRLF line endings and standard CSV field escaping: fields containing a comma, quote,
CR or LF are wrapped in double quotes and embedded quotes are doubled. Empty data still exports
all section headers. Unit tests cover escaping, CRLF invariants, empty ledgers, special characters
and row order; the temp-database integration tests verify round-trips of related data.

### Weekly review, correlations, PNG export and widgets

<p align="center"><img src="assets/screenshots/weekly-review.png" alt="Weekly review overlay with week stats and multi-line reflection field" width="100%"></p>

**Weekly review overlay.** Opened by the REVIEW pill on Insights, the **Open weekly review** palette
command, or the **WEEKLY REVIEW** button in the Overview widget strip:

- The card is anchored to the Monday of the current week (`week_start_iso(today)` -> `YYYY-MM-DD`,
  e.g. Wednesday 16 Dec 2026 -> `2026-12-14`).
- Five stat cards: settled this week (settled tasks whose `done_at` date is ≥ Monday), open count,
  overdue count (open tasks in Agenda whose due date is before today), week rhythm percent and
  7-day mood average.
- A multi-line reflection field (`What shaped this week? What will you carry forward?`) accepts
  newlines; `Esc` or Cancel closes without saving, `Save review` trims and upserts the note into
  `reviews(account_id, week_start, note)` via `ON CONFLICT(account_id, week_start)`; earlier
  reflections (up to three, newest week first) are listed in the overlay. Reviews persist across
  reloads, snapshots and archives.

**Correlations.** The bottom Insights card, *How mood moves with routines*, computes Pearson's
`r` over the last 30 days where at least one mood was logged:

| Pair | X series | Y series |
| --- | --- | --- |
| Mood ↔ habits kept | Daily mean mood score (1–6) | Mean `habit_day_ratio` across root habits that day |
| Mood ↔ tasks settled | Daily mean mood score | Count of tasks with `done_at` on that day |

`pearson(xs, ys)` requires at least three pairs with matching lengths and non-zero variance in both
series; constant series or too-shared days returns `None` (“Not enough shared days yet”).
Otherwise `r` is clamped to −1..1 and paired with `correlation_label`: strong ≥ 0.7, moderate
≥ 0.4, slight ≥ 0.15, otherwise near zero, combined with positive/negative direction. Tests cover
perfect positive/negative, zero correlation, short arrays and constant inputs.

**PNG infographic export.** **EXPORT PNG** on Insights (or palette **Export insights PNG**) renders
a standalone **1040 × 620** RGBA infographic with the `image` crate and no GPU or browser:

- a tiny built-in 3×5 bitmap font (uppercase A–Z, digits, `% . , - + / : !`) draws the title,
  version, tiles and labels;
- header and timestamp line; four headline tiles (settled %, habits today %, mood avg, week
  rhythm %) with coloured top rules; a top-ten status bar panel; a 30-day mood line chart with
  gridlines; and a 30-week habit heatmap with mixed accent levels and a LESS → MORE legend;
- writes `exports/lattice-insights-YYYYMMDD-HHMMSS.png` with collision suffixes; the toast reports
  the path and dimensions. Unit tests render empty and populated data and verify dimensions,
  background pixels and drawn accent pixels.

**Overview widget strip.** When enabled, Overview shows a horizontal row above its grid: a
**THIS WEEK** card (week-start date and settled count), **RHYTHM** percent, **MOOD 7D** average and
a **WEEKLY REVIEW** button. Run **Toggle Overview widgets** from the command palette to show or
hide it; `toggle_overview_widgets` persists `settings.overview_widgets_<account>` = `1`/`0`, and
`reload()` reads it back for the signed-in account.

### Automations, page shortcuts, CLI and performance

<p align="center"><img src="assets/screenshots/automations.png" alt="Automations overlay with three built-in rules and toggle switches" width="100%"></p>

<p align="center" id="platform-flow"><img src="assets/diagrams/platform-flow.svg" alt="Platform flow: keyboard navigation, per-account automations, CLI and localhost browser bridge, SQLite performance settings and quality gates" width="100%"></p>
<p align="center"><sub><em>Platform &amp; automation — keyboard everywhere, opt-in rules on save, direct CLI and token-guarded bridge writes, SQLite tuning and test gates.</em></sub></p>

**Automation rules.** The palette command **Automations** opens a per-account overlay of three
toggle rows (`automation_rules(account_id, rule_key, enabled)`, PK both columns). Clicking the
switch immediately saves and reloads the map; a toast confirms `Automation enabled/disabled`.
Rules run in `apply_task_automations` after saving an **open** task in the editor (settled tasks are
skipped):

| Rule key | Trigger on save | Action |
| --- | --- | --- |
| `high_focus` | Priority is P0 Critical or P1 High | Add tag `focus` via `add_task_tag` (no existing tags cleared) |
| `due_soon` | `due_date` is non-empty and ≤ tomorrow | Add tag `due-soon` |
| `critical_pin` | Priority is P0 Critical | `set_task_pinned(id, true)` |

Automations never delete fields; they only add tags or pin. Toggling a rule off stops it on the next
save. The overlay closes on `Esc`, the `x`, or a backdrop click.

**Keyboard page navigation.** Nine global actions are bound in `Lattice::new` and dispatched from
`main.rs` through a deferred window update:

| Key | Page | Key | Page |
| --- | --- | --- | --- |
| `Alt+1` | Overview | `Alt+6` | Mood |
| `Alt+2` | Today | `Alt+7` | Reading |
| `Alt+3` | Tasks | `Alt+8` | Journeys |
| `Alt+4` | Board | `Alt+9` | Insights |
| `Alt+5` | Habits | | |

The same deferred pattern handles `Ctrl+K`, `Ctrl+Shift+Space`, `F1` and `Ctrl+/`; `F1` sheet now
lists six groups: Global, Pages, Command palette, Quick capture, Editors and fields. All key
targets respect modal focus guards.

**Command-line interface.**

| Command | Behavior |
| --- | --- |
| `lattice --version` / `-V` | Prints `lattice 1.0.0` and exits 0 without opening a window |
| `lattice --help` / `-h` | Prints usage and the quick-capture grammar, exits 0 |
| `lattice --capture "<line>"` / `-c` | Opens `lattice.db`, reads `settings.session`, loads the account's org projects, parses the line with `parse_quick_capture`, inserts the task (+ tags, task_projects, project mirror), applies due/start dates, prints `Captured #<id>` and exits 0; errors print to stderr and exit 1 |
| No arguments / other args | Launches the normal GPUI window |

The CLI shares `Database::open_at` with the app (schema, migrations, seeds, indexes, pragmas) so it
works on the same portable file; it never opens a window.

**Browser bridge.** The existing extension support remains: `bridge::start` binds
`127.0.0.1:47822` and forwards token-guarded requests over an `mpsc` channel to the app event loop.
Endpoints: `GET /state`, `POST /save` (reading item or journey entry), `POST /list` (create reading
list), `POST /journey` (create journey); CORS preflight is answered; a missing/wrong token or bad
JSON returns an error. The receiving app writes reading lists/items and journeys/entries to SQLite
and reloads the reading/journey views. The Chrome MV3 and Firefox MV2 popups are in `extensions/`.

**Performance and quality.**

- SQLite opens with `PRAGMA foreign_keys=ON`, `journal_mode=WAL`, `synchronous=NORMAL`,
  `cache_size=-8000` (8 MB), `temp_store=MEMORY`.
- Indexes cover task parent/position ordering, habit logs, mood account/day, reminder owners, task
  projects, task tags, dependencies and FTS shadow indexes; startup runs `PRAGMA optimize`.
- FTS5 search and filters are in-process; hot lists are held in `Lattice` and reloaded from one
  shared `Database` pass after mutations.
- **101 tests** pass: pure helpers (parser, date tokens, cycle DFS, grace, Pearson, PNG, CSV,
  FTS sanitizer, HTML/SVG validators) plus six temp-database integration tests covering archive
  round-trip, foreign archive rejection, FTS, smart-list upsert/delete, snapshot verify/rotate and
  repair cleanup. `cargo check --offline`, `cargo build --release --offline`, real-database upgrade,
  fresh-install smoke and CLI `--version` form the 1.0 gate.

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

Everything here lives on the **Sync** page, separate from the account Profile. The app is local-first:
cloud is an optional copy, never the source of truth. Snapshots and archives stay on disk until you
explicitly move them.

<p align="center" id="safety-flow"><img src="assets/diagrams/safety-flow.svg" alt="Safety and export flow: snapshots verify and rotate, portable JSON archive export and import, repair database, revisions and cloud or folder copies" width="100%"></p>
<p align="center"><sub><em>Safety flow — verify before trust, snapshot before restore or import, and repair orphans without losing good rows.</em></sub></p>

### Local snapshots

- **`SNAPSHOT NOW`** runs `VACUUM INTO backups/lattice-YYYYMMDD-HHMMSS.db` — a consistent copy made
  while the app keeps running. Collisions in the same second get `-1`, `-2`, … suffixes.
- Attachment binaries stay in `attachments/`; copy that folder too if you need them on another
  machine. Revisions, templates, saved views, reviews and FTS are inside the database (FTS rebuilt
  from live tables on next reload).
- **RESTORE** on a row takes a fresh safety snapshot first, then copies every table from the
  snapshot over the live database. Column lists are intersected (`table_columns(&conn, "main"…)`
  vs `snap`), so a snapshot taken by an older build restores cleanly even when new columns were
  added later. A missing account signs out cleanly instead of corrupting state.
- **× / delete** is restricted to the `backups/` folder (`path.starts_with(&backup_dir)`).
- **CHECK LIVE** runs `PRAGMA integrity_check` on the live database and toasts the result.
- **CHECK** on each row opens that snapshot read-only (`SQLITE_OPEN_READ_ONLY`) and runs
  `PRAGMA integrity_check`; only `backups/*.db` files are accepted (path and extension are both
  checked). **VERIFY LATEST** checks the newest snapshot in one click.
- **KEEP 8** calls `prune_snapshots(8)`: `select_prune_names` keeps only app-created
  `lattice-*.db` files, sorts by `(timestamp, numeric collision suffix)` — so `…-100000.db` sorts
  before `…-100000-1.db` — and deletes the oldest beyond the newest eight. Hand-placed files such
  as `manual-copy.db` and non-`.db` files are never touched; keep 0 still protects the newest.

<p align="center"><img src="assets/screenshots/backup-health.png" alt="Sync page backup card with CHECK LIVE, VERIFY LATEST, KEEP 8 and per-snapshot CHECK buttons" width="100%"></p>

### Portable archive, revisions and repair

<p align="center"><img src="assets/screenshots/backup-archive.png" alt="Backups card with PORTABLE ARCHIVE export, import latest and repair database buttons" width="100%"></p>

**EXPORT ARCHIVE** walks every user table (`sqlite_%` and `search_index%` shadow tables excluded)
and writes `exports/lattice-archive-YYYYMMDD-HHMMSS.json`:

```json
{
  "format": "lattice-archive-v1",
  "exported_at": "2026-12-16T16:20:33",
  "tables": {
    "tasks": {
      "columns": ["id", "account_id", "title", "due_date", "..."],
      "rows": [[1, 1, "Outline launch", "2026-12-17", "..."]]
    }
  }
}
```

- Values map to JSON null/boolean/number/string; blobs become `{ "__hex": "…" }` and round-trip
  back to `Value::Blob`. Column order is preserved; every user table is included (including
  settings, templates, saved views, reviews, revisions, automation rules, skip/pause tables).
- The toast reports the file name and byte size. Repeated exports in one second get suffixes.

**IMPORT LATEST** finds the newest `lattice-archive-*.json` in `exports/`:

1. If none exists, toasts “No archive in exports/ — export one first”.
2. Takes a safety snapshot (`create_snapshot`).
3. Parses the file, rejects anything whose `format` is not `lattice-archive-v1`, opens one
   transaction with `PRAGMA foreign_keys=OFF`, and for each live table intersects archive columns
   with the live schema (older archives simply omit new columns). Matching rows are inserted via
   parameterized `INSERT INTO "table" (cols) VALUES (?1, …)`; tables in the archive that no longer
   exist are ignored; empty intersection keeps the existing table.
4. Re-enables foreign keys, refreshes snapshots, restores the current account if it still exists
   (otherwise signs out cleanly), reloads state and rebuilds FTS. Toast:
   `Archive imported · N rows from <file>`.

The round-trip is covered by the temp-database integration test: export -> mutate/delete -> import
restores planning dates, snooze, tags, templates and revisions.

**REPAIR DATABASE** is an explicit healing pass:

1. Reads `PRAGMA integrity_check` before.
2. Runs `REINDEX` across every index.
3. Deletes orphan rows: `task_tags` whose task or tag is missing, `task_projects` whose task or
   project is missing, `task_dependencies` with missing tasks, task/habit `reminders` whose owner
   disappeared, `notifications` for missing accounts, and sets `reading_items.list_id = NULL` when
   the list no longer exists.
4. Runs `VACUUM`, reads `integrity_check` after, and reports
   `integrity <before> → <after> · cleaned N orphan rows · reindexed and vacuumed` in a toast.

**Conflict-ready revisions.** On every save of an existing task, `record_task_revision(account,
task_id)` reads the current row before `update_task_details` writes: title, description, note,
status, priority, due_date, start_date and snooze_until as JSON in
`revisions(account_id, kind='task', entity_id, payload, created_at)`. The newest 80 rows per account
are kept (`DELETE … NOT IN (SELECT id … ORDER BY id DESC LIMIT 80)`). Revisions are included in
snapshots and archive exports and give a future merge/conflict UI real previous states; new tasks
do not record a revision.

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
cargo test --offline          # 101 tests: unit + temp-database integration
cargo build --release --offline
.\target\release\lattice.exe
```

Linux needs an X11 or Wayland session (both backends are compiled in; Wayland is chosen when
`WAYLAND_DISPLAY` is present) plus Vulkan drivers and xkbcommon. Fonts are embedded, so the binary
is self-contained. The CLI shares the same executable: `lattice.exe --version`, `--help` and
`--capture "<quick capture line>"` work without launching a window. The 1.0 feature tour video has
its own reproducible HyperFrames project under `videos/lattice-1-0-feature-tour/`.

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
| Database | `lattice.db` beside the executable (portable folder while developing); `VACUUM INTO` snapshots in `backups/` beside it |
| Fallback | `%APPDATA%\Lattice\lattice.db` when the executable folder is not writable |
| Override | `LATTICE_DATA=<folder>` (app + CLI; read before the database opens) |
| Snapshots | `backups/lattice-YYYYMMDD-HHMMSS[-N].db` |
| Exports | `exports/lattice-archive-*.json`, `exports/lattice-insights-*.csv/.png`, `exports/lattice-mood-journal-*.csv` |
| Attachments | `attachments/` beside the database (metadata rows in `attachments`) |
| Avatars | `avatars/` beside the database; cropped file name in `settings.avatar_<account>` |
| Session | `settings.session` |
| Skin | `settings.skin` |
| Accent | `settings.accent_<account>` |
| Avatar shape | `settings.avatar_shape_<account>` (square / circle) |
| Cloud tokens | `settings.cloud` (JSON) |
| Folder/WebDAV config | `settings.sync` |
| Extension token | `settings.bridge_token` |
| Pinned-first preference | `settings.pinned_first` |
| Pause widget preference | `settings.overview_widgets_<account>` (`1`/`0`) |
| Last update check | `settings.update_checked` |
| Board columns meta | `settings.board_all_v2_<account>` (one-time migration to all 22) |
| Search index | `search_index` FTS5 virtual table inside `lattice.db` (rebuilt per reload) |
| Schema | `SCHEMA` + `migrate()` in `src/db.rs`; 34 user tables, WAL + foreign keys |

The database is a normal SQLite file: back it up by copying it or a `VACUUM INTO` snapshot, inspect
it with any SQLite tool, and move it between machines. WAL is on, so close the app or use a
snapshot for a clean cold copy. Archive exports are portable JSON; cloud/folder copies move snapshot
`.db` files only. `revisions`, `reviews`, `task_templates`, `saved_views`, `automation_rules`,
`habit_skips`, `wellbeing_pauses` and all new columns live in the same file and are included in
snapshots, archives and the FTS rebuild.

---

## Project map

| Path | What lives there |
| --- | --- |
| `src/main.rs` | CLI (`--version`, `--help`, `--capture`) and GPUI window bootstrap, global key action wiring |
| `src/app.rs` | shell: titlebar, sidebar, top bar (command button, bell, search, page action), right rail, overlays, toasts |
| `src/state.rs` | `Lattice` state, editor drafts, focus handles, bulk selection/undo, palette/quick-capture controllers, automations, correlations, review, exports |
| `src/db.rs` | schema, additive migrations (`migrate`), seeds, M:N helpers, trash snapshots, revisions, FTS5 index rebuild/search, archives, repair, snapshots/verify/rotate, SQLite pragmas/indexes |
| `src/model.rs` | domain types: statuses, tasks, templates, saved views, habits, logs, pauses, moods, reviews, categories |
| `src/text_input.rs` | custom text editor component (selection, clipboard, IME/multiline behavior, focus callbacks) |
| `src/bridge.rs` | token-guarded localhost HTTP bridge (127.0.0.1:47822) for the browser extensions |
| `src/cloud.rs` | direct Google Drive / OneDrive / Dropbox / WebDAV / folder snapshot movement |
| `src/files.rs` | native file picker, opener and size formatting |
| `src/update.rs` | GitHub release check, download, unpack, self-replace helper |
| `src/theme.rs` | Organico + Midnight Brass palettes, accents, semantic roles, color mixing |
| `src/charts.rs` | canvas charts (rings, area, bars, donut) |
| `src/icons.rs` | inline vector UI icons plus the 111-glyph category/status icon library |
| `src/fonts.rs` | bundled Bricolage, Instrument, DM Mono, IBM Plex, Outfit, Cormorant, FiraCode Nerd Font loading |
| `src/views/mod.rs` | shared task rows, chevron Markdown details, mentions, tag/category chips, row actions |
| `src/views/palette.rs` | command palette fuzzy scoring, FTS merge, palette overlay and command items |
| `src/views/quick_capture.rs` | quick-capture grammar parser and capture overlay |
| `src/views/shortcuts.rs` | shortcut sheet groups and overlay |
| `src/views/planning.rs` | date tokens, validation, due badges, snooze helpers, cycle detection |
| `src/views/heatmap.rs` | 30-week habit heatmap grid builder, intensity levels and month/weekday labels |
| `src/views/wellbeing.rs` | grace average, mood `#tags` extraction |
| `src/views/export.rs` | insights CSV + mood journal CSV builders with RFC escaping, clipboard/file export helpers |
| `src/views/png_export.rs` | offline 1040×620 RGBA infographic renderer and bitmap font |
| `src/views/review.rs` | weekly review helpers, Pearson correlation, correlation labels and review overlay |
| `src/views/automations.rs` | built-in automation rule table and toggle overlay |
| `src/views/reading.rs` | reading list rows, progress ±10/highlight editor |
| `src/views/editor.rs`, `habit_edit.rs`, `mood_edit.rs`, `status_modal.rs`, `category_modal.rs`, … | modal editors and pages |
| `src/views/{overview,today,tasks,board,habits,mood,journeys,insights,categories,statuses,structure,trash,profile,sync,settings,about}.rs` | the seventeen pages |
| `assets/diagrams/` | 12 SVG diagrams: architecture, feature-map, command-flow, search-pipeline, planning-flow, wellbeing-flow, insights-pipeline, safety-flow, platform-flow, data-model, library-model, browser-bridge |
| `assets/brand/` | the Lattice mark (PNG + Windows ICO) |
| `assets/fonts/` | bundled TTF fonts (including FiraCode Nerd Font) |
| `assets/screenshots/` | every screenshot in this README |
| `videos/lattice-1-0-feature-tour/` | HyperFrames 1.0 feature tour: editable `index.html`, assets, `BRIEF.md`, `STORYBOARD.md`, `renders/lattice-1.0-feature-tour.mp4` + poster |
| `extensions/chrome/` | Manifest V3 popup |
| `extensions/firefox/` | Manifest V2 popup |
| `extensions/README.md` | install and token instructions |
| `tools/` | QA and automation helpers (`shot.ps1`, `crop.ps1`, `click.ps1`, `type.ps1`, `scrollwheel.ps1`, `dbq.py`) |
| `.github/workflows/` | Windows, Linux, macOS and Android release pipelines |

---

## Release candidate hardening

**v0.30.0 (RC1)** added a temp-database integration suite on top of the unit tests; it is part of
the **1.0.0** final gate. Each test opens a fresh SQLite file through the same schema, migration and
seed path as the app:

- portable archive export → mutate → import round-trip preserving task planning dates, snooze,
  tags, templates and the revision log;
- foreign/invalid archive rejection;
- FTS5 rebuild and body/prefix matching;
- smart-list upsert, reload and delete;
- snapshot creation, read-only integrity verification, path restriction and same-second rotation;
- repair removing orphaned link rows while keeping good rows and reporting integrity `ok`.

The full gate before RC1: `cargo check --offline`, **101 tests passing** (unit + DB integration),
`cargo build --release --offline`, upgrade of a previous release database in place, and launch of
the release binary against the real ledger.

---

## Design notes

### Text fields

Every text field in Lattice uses the same custom editor so typing behaves the way people expect:

- Text wraps inside multi-line fields and stays confined to its box; single-line fields scroll
  horizontally with the caret instead of spilling out of the app.
- Real caret and selection: arrow keys, Home/End, Ctrl/Alt+Left/Right word jumps, Shift+selection,
  wrapped-aware Up/Down, Ctrl/Cmd+A, C/X/V, Ctrl/Cmd+Z and Ctrl/Cmd+Y (Shift+Ctrl/Cmd+Z redoes).
- Mouse click places the caret exactly where clicked; drag selects; double-click selects a word and
  triple-click selects a visual line.
- Tab moves to the next field and Shift+Tab moves back; Enter advances or submits as each form
  expects; Esc closes the modal.
- Password and token fields render as masked bullets while keeping real cursor movement and paste.
- Multi-line editors keep the caret in view by scrolling the field internally.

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

- **No account server, telemetry, analytics or crash reporting.** Accounts are rows in your local
  SQLite file; nothing phones home. Cloud sync only runs when you paste a token and press a button.
- **No browser engine and no JavaScript inside the app.** GPUI draws native Rust views; the only
  JavaScript is the separately installed browser-extension popup and the documentation's video
  project. The browser bridge is loopback-only and token-guarded.
- **No OS notification daemon or background tray service.** Habit/task reminders fire as in-app
  toasts while Lattice is open and persist in the notification center log; they do not wake the OS.
  Automation rules run only when the task editor saves in the running app.
- **No real-time multi-device merge sync yet.** Lattice 1.0 is local-first with verified snapshots,
  portable JSON archives, optional cloud/folder copies, and a conflict-ready `revisions` log as the
  foundation for a future merge UI. There is no hidden background sync.
- **No native Android APK yet.** The Termux:X11 route is the honest working path while GPUI's
  mobile backend catches up.
- **No plugin marketplace or arbitrary scripting console.** Extension surfaces are the automation
  rules, templates, quick-capture grammar, CLI `--capture`, localhost bridge, and the fixed 17-page
  UI with 22 built-in + custom statuses, six priorities, categories and icons.

---

<p align="center"><sub>Built with Rust, GPUI and a certain amount of affection for paper.</sub></p>






