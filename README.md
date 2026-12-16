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
- [Command palette](#command-palette)
- [Quick capture and shortcuts](#quick-capture-and-shortcuts)
- [One ledger, many memberships](#one-ledger-many-memberships)
- [Quick start](#quick-start)
- [The seventeen pages](#the-seventeen-pages)
- [Tasks, in full](#tasks-in-full)
- [The board](#the-board)
- [Habits](#habits)
- [Wellbeing](#wellbeing)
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

- **Shell → seventeen views.** The left sidebar is only navigation and counts; the right rail carries
  the account, profiles, workspaces, projects and the skin switch; the top bar holds search and a
  page-aware *New* button. **Overview** is the landing page, with mood, habits, focus and status mix.
- **One in-memory state.** Editing drafts, the tag picker, kanban drag state, time timers,
  reminders and every mutation live in `Lattice`. Views read it; they never own it.
- **One SQLite file.** Tasks, tags, projects, habits, categories, habit logs, reminders, moods, reading lists, journeys,
  attachments, time entries, settings and trash all live in `lattice.db`, with foreign keys and
  transactions on.
- **Snapshots.** `VACUUM INTO` writes a consistent copy into `backups/` while the app keeps
  running. A restore always takes a fresh safety snapshot first.
- **Optional cloud.** Google Drive, OneDrive and Dropbox are reached directly through their REST
  APIs with `curl`; WebDAV and plain folders remain available as a no-account fallback.
- **Self-updating.** Lattice checks GitHub releases once a day and can download, replace and
  restart itself from the About page.

---

## Command palette

<p align="center"><img src="assets/screenshots/palette.png" alt="Command palette searching for Walk across habits, tasks and commands" width="100%"></p>

Press **`Ctrl+K`** anywhere (or click the command button in the top bar, beside the bell) to open
one search box for the whole app.

- **Empty query**: the command list — every page, every **New …** editor (task, habit, mood, link,
  journey, status, category), skin toggle and notification center.
- **Commands only**: start the query with `>` to search just pages and actions.
- **Everything**: any other query fuzzy-searches commands plus live entities — tasks (Markdown
  stripped), habits, reading lists and items, journeys and moments, moods, categories, projects,
  profiles and workspaces. Multi-word queries match every word in any order; word starts and
  contiguous runs score higher.
- **Run**: `↑`/`↓` move the selection, `Enter` runs it, `Esc` or clicking the dimmed backdrop
  closes. Running an entity opens it through the same mention path used by `@kind-id` chips.
- **Never gets in the way**: if another editor or form is open, the palette stays closed until it
  is dismissed. Opening it does not touch the page's search field. **Quick capture** and
  **Keyboard shortcuts** are also commands in the palette.
- **Full-text matches.** Behind the fuzzy title search sits an FTS5 index rebuilt from the live
  ledger on every reload: task titles plus descriptions and notes, habit notes, reading highlights
  and URLs, journey moments, mood notes, categories and projects. Matching body text appears as a
  **FULL TEXT** result with a contextual snippet, and every word is prefix-matched (`morning* AND
  pages*`); quotes, parentheses and punctuation are stripped safely.
- **Smart lists.** Saved Tasks views also appear in the palette as **Open smart list · name**.

---

## Quick capture and shortcuts

<p align="center"><img src="assets/screenshots/quick-capture.png" alt="Quick capture overlay with live title, tag, priority and project chips" width="100%"></p>

**`Ctrl+Shift+Space`** opens a compact capture box from any page (or run **Quick capture** from the
palette). Type one line; the preview strips the grammar and shows the task that will be created:

- Plain words become the task title.
- `#tag` adds lower-cased tags to the new task.
- `!p0` … `!p5` sets priority — critical, high, medium, low, someday or unset.
- `@project` files the task under a matching project; `Deep Work` matches `@deep-work`,
  `@deep_work` or `@deepwork`. Without a match, or without an `@project`, the task lands in the
  current workspace's first project (usually Inbox).
- `due:today`, `due:tomorrow`, `due:next-week` or `due:2026-12-24` sets the due date; the same
  tokens work with `start:` for the start date. Invalid tokens stay in the title.
- `Enter` creates the task, closes the box, refreshes the page counts and shows a `Captured · #id`
  toast (also recorded in the notification center). `Esc`, the backdrop or clicking outside closes
  it and clears the line.

<p align="center"><img src="assets/screenshots/shortcuts.png" alt="Keyboard shortcuts sheet with global, palette, capture and editor chords" width="100%"></p>

**`F1`** or **`Ctrl+/`** opens the keyboard shortcut sheet, listing every chord in four groups:
global overlays, command palette navigation, quick capture grammar and editor fields. `Esc`,
`Enter`, `F1`, the close button or the backdrop dismisses it. Every shortcut is also reachable from
the command palette.

---

## 1.0.0

Lattice is now at **1.0.0**: one native Rust + GPUI desktop ledger, one SQLite file, two skins and
every feature in the 0.16–0.29 train — command palette, quick capture, shortcut sheet, FTS5 search,
saved smart lists, due/start dates and Today agenda, snooze and dependency guards, task templates
and bulk actions with undo, verified rotating backups, portable JSON archive export/import, repair
and revisions, reading progress and highlights, habit heatmap, grace days / skips / pauses, mood
journal hashtags and CSV export, weekly review, correlations, offline PNG infographic export,
Overview widgets, per-account automations, `Alt+1…9` navigation and a `--capture` CLI.

Final gate: `cargo check --offline`, **101 tests passing** (unit + temp-database integration),
`cargo build --release --offline`, in-place upgrade of the real database, fresh-install smoke on an
empty data directory (34 tables, seeded ledger, process responsive), and CLI `--version` → `1.0.0`.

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
  <img src="assets/diagrams/data-model.svg" alt="Entity relationship diagram for accounts, profiles, workspaces, projects, tasks, tags, categories, habits and moods" width="100%">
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
`Esc` closes any modal; `Ctrl/Cmd + V` pastes into token fields; **`Ctrl+K`** opens the command
palette, **`Ctrl+Shift+Space`** opens quick capture and **`F1`** (or `Ctrl+/`) shows the shortcut
sheet.

---

## The seventeen pages

Every page shares the shell: navigation on the left, the account and org rail on the right, search
and a page-aware action on top, and a bottom status line. **Overview** carries the mood, habit,
focus and status widgets; the other pages keep the full working surface.

### Overview

<p align="center"><img src="assets/screenshots/overview.png" alt="Overview dashboard" width="100%"></p>

The landing page, and the new home of the old right rail. Mood today, a 30-day mood chart, every
habit's progress for today (all top-level habits, not just the first few), focus for the week and the
month's status mix sit in a calm two-column grid. Nothing here is a second dashboard: the widgets are
the same rows every other page writes.

### Today

<p align="center"><img src="assets/screenshots/today.png" alt="Today page" width="100%"></p>

A calm slice of the day, not the whole database:

- Open / settled counts and the week's rhythm.
- The top of the task tree, capped so the page stays a page.
- The seven-day feeling line and a small rhythm ring.

### Tasks

<p align="center"><img src="assets/screenshots/tasks.png" alt="Tasks page" width="100%"></p>

The full lattice. Search, status filters, priority filters, tag chips with counts, nested rows,
inline actions (pin, time, priority, edit, add subtask, trash). The top-bar **New task** button is
the single creation entry; there is no bottom quick-add composer. Chosen tags stack at the front;
`#travel #savings` means **both**. A `clear tags` chip appears while a filter is active.

**Chevron details.** Every task and subtask row starts with a chevron. Clicking it expands an
inline panel right under that row - the complete record for the task: status, priority, category,
projects, tags, repeat rule, tracked time, nested-task count, created/updated/completed timestamps,
dated reminders, description, and the Markdown notes rendered as a preview (headings, paragraphs,
bullets, numbered and task lists, quotes, fenced code blocks with preserved indentation and
syntax highlighting, rules, **bold**, *italic*, ~~strike~~, `inline code` and links). The chevron
turns down while open and right again when collapsed; **OPEN IN EDITOR** inside the panel opens the
full task modal. The chevron is not part of the edit/create modal - the modal only holds the
Markdown source field.

**Task titles are Markdown too.** Titles are rendered instead of shown raw, on task rows, subtask
rows, board cards and column cards: **bold**, *italic*, ~~strike~~, `code`, [links](url) and live
`@mentions` all work in a title. The editor's title field still edits the Markdown source.

**Syntax highlighting.** When a fenced code block names a language, its tokens are coloured in the
preview: keywords and control flow, types, strings, numbers, comments (italic), function names,
macros/attributes and markup tags. Every verbatim piece - fenced code blocks under triple
backticks and inline `code` spans under single backticks - is set in the bundled **FiraCode Nerd
Font** with OpenType ligatures (`calt` + `liga`) enabled, so `->`, `=>`, `>=`, `!=`, `::` and
friends render as their ligature glyphs. Languages covered include Rust, Python, JavaScript, TypeScript,
C, C++, Java, C#, Kotlin, Swift, Dart, Go, Zig, PHP, Ruby, Lua, Bash/Shell, PowerShell, SQL,
JSON/JSONC, YAML/TOML/INI, HTML/XML/SVG, CSS/SCSS/LESS, Haskell, Elixir, Erlang, R, Julia, Scala,
Dockerfile, Makefile, GraphQL, diff and Markdown. Unknown or unlabelled fences stay plain.

**Mentions.** Write `@<kind>-<id>` anywhere in Markdown notes to mention an entity - for example
`@task-44`, `@habit-10`, `@journey-2`, `@journey-entry-5`, `@reading-2`, `@reading-item-8`,
`@mood-32`, `@category-17`, `@project-9`, `@profile-1` or `@workspace-1`. Handles that resolve in the
current account render as clickable inline pills with the entity's icon, handle and title, all
highlighted in the account's chosen accent colour; clicking one jumps to the task editor, habit
editor, journey, reading list, mood editor, or the matching page.
Unknown handles remain plain text. Mention pills never inherit strikethrough from a completed task
title (the rest of the title is still struck through), and they truncate with an ellipsis so a long
mention never spills out of a board card or narrow column. A copyable `@kind-id` chip sits next to
the entity itself - in the task details header, task editor, habit cards and habit editor, journey
and moment headers, reading-list panel and reading items, recent mood entries, category cards, and
structure rows for profiles, workspaces and projects - click it to copy the handle and show a
confirmation toast.

### Board

<p align="center"><img src="assets/screenshots/board.png" alt="Board page with 22 status columns" width="100%"></p>

The 22 built-in statuses plus any custom statuses you add are columns. Cards are top-level tasks
only; nested work is shown as an `N nested` count. Columns wrap and drag-and-drop changes the
status. Click a column title to open its editor. On the board the top-bar button is **New** - a
dropdown with two choices: **Task** (opens the task editor) and **Status** (opens the status
builder; saving a custom status automatically creates its new board column). New tasks come from
that dropdown, not from inline column composers.

### Habits

<p align="center"><img src="assets/screenshots/habits.png" alt="Habits page with week cells" width="100%"></p>

The first card is **this week in cells**: a sliding seven-day window, one row per habit, a full
tone for a met goal, a wash for partial progress, and an empty cell for a missed day. Today is
outlined. Below it: per-habit rings, seven-day bars, 30-day consistency, the reminder times, and
`EDIT`. The bottom quick-add habit form is gone; **New habit** in the top bar opens the full editor.

### Mood

<p align="center"><img src="assets/screenshots/mood.png" alt="Mood page with quick moods and the month's weather" width="100%"></p>

A single feeling, timestamped. The quick row holds six core moods and tapping one logs it at once;
the top-bar **New mood** button opens the editor where a note and an optional SVG mark can be
attached. **ALL 78 MOODS** opens the searchable picker. The month's weather line, distribution
bars, and recent entries (each with a pencil to re-open it) sit below. The old inline note/SVG
fields under the quick row are gone.

### Reading list

<p align="center"><img src="assets/screenshots/reading.png" alt="Reading list page" width="100%"></p>

A queue of pages worth coming back to. Lists sit on the left (Inbox by default), saved links on
the right; each row can be marked read, opened in the browser, or removed. The page also holds the
extension bridge token and the `New link` composer.

- **Reading progress.** Every row carries a 0–100% progress bar with `−` / `+` buttons that step by
  10% and save straight to SQLite. Reaching 100% marks the item read automatically; progress is
  preserved when an older database migrates (`progress` and `highlights` columns are added in
  place, so existing items start at 0% with clean highlights).
- **Highlights.** Each item can hold one highlight or note — click **ADD HIGHLIGHT** (or the pencil
  beside an existing one), type in the inline field, and press `Enter` to save or `Esc` to cancel.
  Saved highlights appear under the progress row with a star and can be edited in place.

<p align="center"><img src="assets/screenshots/reading-progress.png" alt="Reading list rows with progress bars, plus/minus controls and inline highlight editor" width="100%"></p>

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

---

### Categories

<p align="center"><img src="assets/screenshots/categories.png" alt="Categories page with seeded, coloured category cards" width="100%"></p>

Categories are reusable, coloured labels that tasks and habits share. Every new account is seeded
with fifteen: Quit a bad habit, Art, Task, Meditation, Study, Sports, Entertainment, Social,
Finance, Health, Work, Nutrition, Home, Outdoor and Other.

- **Create, edit and delete.** The page's card grid and the top-bar **New category** button open the
  editor. Deleting asks for confirmation and keeps every task and habit - they simply become
  uncategorised.
- **Name, icon and colour.** Each category has its own name, glyph and one of nine palette colours
  (Clay, Olive, Plum, Rose, Pink, Magenta, Coral, Lavender, Amber).
- **111-glyph picker with search.** The icon library is bundled inline as vector paths (no
  icon-font files, no network requests) and covers the same visual vocabulary as the Feather,
  Tabler, Remix, Boxicons, Octicons, Font Awesome and Simple Icons families: habits, art, study,
  sports, food, money, health, travel, home, nature, media, tools, weather, symbols and more.
- **Search every way you can think of.** Type an icon name, a meaning or synonym ("fitness",
  "sleep", "money", "quit"), a group label, several words, a plural or a typo ("grduation" finds
  graduation). Narrow with the sixteen group chips (Sports, Health, Food, Money, Study, Work, Travel,
  Home, Nature, Media, Social, Tech, Art, Habits, Weather, Symbols), clear the query with the x, or
  press `Enter` to pick the first match. Fuzzy spelling, stems and one-letter slips are tolerated.
- **Live preview.** The editor updates its preview chip as you type, pick an icon and choose a
  colour; `Enter` saves, `Esc` closes.
- **Used everywhere.** Assign a category in the task editor or habit editor, see it on task rows
  and habit cards, and see task/habit counts on each category card.

<p align="center"><img src="assets/screenshots/category-editor.png" alt="Category editor with name field, icon picker and colour swatches" width="100%"></p>

---

### Statuses

The status manager. Every built-in and custom status is listed in its family card (Flow, Signal,
Life, Motion) with its badge, bracket code, settled flag, task count and board-column state.
**New status** in the top bar opens the status builder (name, searchable icon, glyph fallback,
colour, group, settled). Each row has **REMOVE COLUMN** / **ADD COLUMN** to toggle its board
column; custom statuses also carry a pencil to edit every property and a delete button that moves
their tasks back to to-do. Removing a custom status's column keeps the status available under
`+ COLUMN` on the board.

---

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

The account itself: a photo (chosen from disk with a native picker running off the UI thread so
the window stays responsive, then cropped square or circle in a centered dialog before it is
saved), name and email, password change, ledger totals, the accent colour swatches, and sign out. Avatars live in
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
- **REMINDERS**: add as many dated reminders as you need (`YYYY-MM-DD HH:MM`) with an optional note
  per reminder; each can be removed independently.
- `Create task` / `Save task`, `Cancel`, `Esc`.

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

The task editor carries a **PLANNING** section right after Repeat. **DUE** and **START** accept strict
`YYYY-MM-DD` dates, with quick chips for today, tomorrow, next week and clearing either field. Dates
are validated before saving: bad shapes are rejected with a toast/error, and a start date after the
due date is refused. Both fields are stored on the task (`due_date`, `start_date`), survive
snapshot restore and travel with tasks to Trash and back through the serialized task nodes.

- Every task row shows a compact due chip: `4d late` / `Yesterday` in the accent red, `Today`,
  `Tomorrow` / `In 4d` in plum or teal, and `Dec 24` / `Jan 2 2027` in muted ink for later dates.
- The **Today** page gains an **Agenda** card listing every open, started task due in the past,
  today or within the next seven days — overdue first, then by due date and manual order. Settled
  tasks and tasks whose start date is still in the future stay out of the agenda. The header counts
  overdue and due-within-7-day tasks, and `New dated task` opens the task editor.
- Quick capture parses `due:` and `start:` tokens into the same fields (shown as live `DUE` and
  `START` preview chips).

### Snooze and dependencies

<p align="center"><img src="assets/screenshots/task-dependencies.png" alt="Today task rows and agenda showing due badges, BLOCKED counters and snoozed tasks hidden from the agenda" width="100%"></p>

- **Snooze.** The PLANNING row has `SNOOZE 1D`, `SNOOZE 3D` and `CLEAR SNOOZE` chips. A snoozed
  task is hidden from the Today agenda while its stored `snooze_until` date is in the future
  (`is_snoozed`), then returns on the day itself. Snoozed rows outside the agenda carry a
  `SNOOZED` label, and the editor shows `SNOOZED UNTIL <date>`.
- **Dependencies.** Every saved task gets a **DEPENDS ON** section listing other open tasks (and
  already-chosen blockers). Toggling a chip records that this task is blocked by the other in the
  `task_dependencies` link table. Self-dependencies, direct loops and indirect loops are refused
  with a toast (`would_create_cycle` walks the dependency graph); a diamond is fine.
- Task rows count still-open blockers and show `BLOCKED · N` beside the due chip. Settled blockers
  stop counting immediately. Dependencies and snooze survive snapshots and Trash snapshots keep
  the same fields through `TaskNode`.
- Quick tests cover snooze date rollover across month/year/leap boundaries, future-only snoozing
  and cycle detection on chains, diamonds and self edges.

### Templates and bulk actions

<p align="center"><img src="assets/screenshots/task-bulk.png" alt="Tasks page in select mode with row checkboxes and the bulk action bar" width="100%"></p>

- **Task templates.** The editor has a **TEMPLATES** section: **SAVE AS TEMPLATE** stores the
  current draft (title, description, notes, status, priority, tags, projects, category and repeat
  rule) under its title in the `task_templates` table as JSON. Click a template chip to apply it to
  the open draft, or `x` to remove it. Each template also appears in the command palette as
  **New from template · name**, which opens a fresh task editor pre-filled from it.
- **Bulk actions.** On the Tasks page, **SELECT** switches rows into checkbox mode and reveals a
  bulk bar: **COMPLETE**, **REOPEN**, **SNOOZE 1D** and **HIGH PRIORITY** act on every selected task
  (settled tasks included) and clear nothing until you choose **CLEAR SELECTION**. Counts update
  after each action.
- **Undo.** The last bulk action is snapshotted (status, priority and snooze date per task). An
  **UNDO** button appears in the bulk bar and restores those fields exactly, including tasks that
  had been snoozed before.

### Smart lists and full-text search

<p align="center"><img src="assets/screenshots/smart-lists.png" alt="Command palette showing a FULL TEXT match from a task description above the Tasks smart list strip" width="100%"></p>

- **Smart lists.** The Tasks page has a **SMART LISTS** strip. **SAVE THIS VIEW AS A SMART LIST**
  (or **SAVE VIEW**) opens a name field prefilled with the current search or filter. Saving stores
  the current search text, All/Open/Settled filter, priority, project and first tag in the
  `saved_views` table as JSON; click a chip to restore all of them at once, or `x` to delete it.
  Smart lists survive reloads, snapshots and account switches.
- **Full-text search.** `rebuild_search_index` repopulates a SQLite FTS5 virtual table
  (`search_index`) from tasks, habits, reading items, journeys, journey entries, moods, categories
  and projects on every reload. `search_fts` ranks hits with `bm25`, returns snippets with matched
  terms marked, and merges them into command palette results after fuzzy commands and entities,
  deduplicated by action. The query builder (`fts_match_query`) prefix-matches every alphanumeric
  word and strips operators so punctuation can never break the search.
- Unit tests cover prefix-term construction, operator/punctuation stripping, Unicode terms and the
  JSON round-trip of saved views; the live QA pass verified an FTS hit from a task description and
  a smart list saved from the Tasks strip.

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

**Flexible habit schedules, skips and pauses.** The Habits editor adds a **GRACE** row (0–3 days).
Grace affects the weekly completion rate: up to N lowest days of the week are forgiven
(`grace_average`), while at least one day always remains in the average. Grace is stored on the
habit as `grace_days`.

- **Skip today** is available from the command palette for every top-level habit; toggling it
  writes or removes a row in `habit_skips`. The palette labels the current state (`Skip`,
  `Unskip` or `Paused`).
- **Pause habit tracking · 7 days** stores an account-wide range in `wellbeing_pauses`; clear it
  with **Resume habit tracking** (which appears while a pause exists). Exempt days — skipped or
  inside any pause — are treated as kept by the same `habit_day_ratio` used everywhere, so
  streaks, weekly rhythm, averages and the heatmap do not punish a planned rest or vacation.

**Mood journal tags and export.** Any `#tag` written in a mood note becomes a journal tag:
tags are lower-cased, deduplicated, sorted, and may contain letters, digits, `_` or `-` (Unicode
included). **Export mood journal CSV** writes `exports/lattice-mood-journal-YYYYMMDD-HHMMSS.csv`
with `Day, Timestamp, Mood, Score, Tags, Note` columns (all moods, oldest first), copies the CSV
to the clipboard and confirms the entry count in a toast. Notes keep commas, quotes and newlines
through the same RFC-style CSV escaping as Insights exports.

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
- a count for every built-in and custom status;
- status-family composition (Flow / Signal / Life / Motion);
- this week's habit bars;
- day-by-day kept cells;
- a thirty-week habit heatmap.

### Habit heatmap

<p align="center"><img src="assets/screenshots/habit-heatmap.png" alt="Habit heatmap card with thirty weeks of daily completion cells" width="100%"></p>

The bottom of Insights carries a thirty-week, Monday-first calendar heatmap. Each cell averages the
completion ratio of every top-level habit for that day — quantity progress toward the goal, or a
ticked boolean / checklist — using the same `habit_day_ratio` the Habits page uses.

- Five intensities run from "nothing kept" to a perfect day; today is outlined and future days are
  muted placeholders.
- Month labels mark the first column of each new month, with `M / W / F / S` weekday markers on the
  left and a LESS → MORE legend on the right.
- The header counts perfect days and the average across days with any progress, so untracked days
  never drag the number down; no habits or logs simply renders an empty grid.

### Export as CSV

**EXPORT CSV** in the Insights header (or the **Export insights CSV** command in the palette) writes
`exports/lattice-insights-YYYYMMDD-HHMMSS.csv` beside the database, copies the same text to the
clipboard, and confirms both in a toast.

- CRLF line endings and standard CSV quoting (quotes doubled) keep commas, quotes and newlines in
  habit names, custom statuses and mood notes intact in any spreadsheet.
- Sections: timestamp and account; metrics (task totals, settled ratio, habits today, 30-day mood
  average, week rhythm, check-in days); every status and its count; each top-level habit with mode,
  target, 7-day completion and days kept; and the last 30 days of moods with scores and notes.
- Repeated exports within one second get a numeric suffix so nothing overwrites; an unwritable
  folder reports an error toast instead of crashing.

### Weekly review, correlations, PNG export and widgets

<p align="center"><img src="assets/screenshots/weekly-review.png" alt="Weekly review overlay with week stats and a multi-line reflection field" width="100%"></p>

- **Weekly review.** **Open weekly review** in the palette (or the Overview widget, or the REVIEW
  pill on Insights) opens a calm overlay anchored to the Monday of the current week. It shows
  settled-this-week, open, overdue, week rhythm and 7-day mood stats, plus a multi-line reflection
  field. Saving upserts the note into the `reviews` table by `(account, week_start)`; earlier
  reflections stay visible in the overlay and across reloads/snapshots.
- **Correlations.** The bottom of Insights reads **How mood moves with routines**: Pearson `r`
  between each day's mood average and that day's habit completion, and between mood and settled
  tasks, across the last 30 days where a mood was logged. Fewer than three shared days or a
  constant series shows "Not enough shared days yet"; otherwise a directional strength label
  ("strong positive", "moderate negative" and so on) accompanies the value. Pearson math, edge
  cases and labels are unit-tested.
- **PNG export.** **EXPORT PNG** on Insights (or the palette command) renders a standalone
  1040×620 infographic with a tiny built-in bitmap font: four headline tiles, top status bars, a
  30-day mood line chart and the habit heatmap. The file lands in
  `exports/lattice-insights-YYYYMMDD-HHMMSS.png` with no GPU or browser involved.
- **Overview widgets.** Overview carries a **THIS WEEK** widget strip with the week's settled
  count, rhythm and 7-day mood, plus a **WEEKLY REVIEW** shortcut. Toggle it from the palette
  (**Toggle Overview widgets**); the choice is stored per account.

### Automations, page shortcuts, CLI and performance

<p align="center"><img src="assets/screenshots/automations.png" alt="Automations overlay with three built-in rules and toggle switches" width="100%"></p>

- **Automations.** The palette's **Automations** command opens a per-account overlay of three
  built-in rules stored in `automation_rules`: tag P0/P1 tasks `#focus`, tag tasks due yesterday
  through tomorrow `#due-soon`, and pin P0 tasks. Enabled rules run whenever the task editor saves
  an open task, adding tags without disturbing existing ones or pinning without clearing fields.
- **Keyboard page navigation.** `Alt+1` through `Alt+9` jump to Overview, Today, Tasks, Board,
  Habits, Mood, Reading, Journeys and Insights from anywhere. The shortcut sheet (`F1` / `Ctrl+/`)
  documents the new **Pages** group alongside global overlays, palette keys, quick capture and
  editor fields.
- **Command-line interface.** `lattice --version` prints the version, `lattice --help` lists usage
  and `lattice --capture "<quick capture line>"` writes a task straight to the signed-in ledger's
  SQLite database (using the same title, `#tag`, `!pN`, `@project`, `due:` and `start:` grammar)
  without opening a window. The existing localhost bridge continues to power the browser
  extension's save/list/journey actions.
- **Performance.** SQLite opens with WAL, `synchronous=NORMAL`, an 8 MB page cache and
  `temp_store=MEMORY`; additional indexes cover task parent/position ordering, habit logs, mood
  days and reminder owners, and `PRAGMA optimize` runs at startup. The FTS index rebuild and
  insights/filters stay in-memory or indexed, keeping reloads and palette searches responsive.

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
- **CHECK LIVE** runs SQLite's `PRAGMA integrity_check` on the live database; **CHECK** on any row
  opens that snapshot read-only and checks it (only `backups/*.db` files are accepted).
  **VERIFY LATEST** checks the newest snapshot in one click and reports the result in a toast.
- **KEEP 8** rotates app-created snapshots (`lattice-YYYYMMDD-HHMMSS.db` and same-second `-N`
  suffixes) down to the newest eight. Hand-placed files such as `manual-copy.db` are never touched.

<p align="center"><img src="assets/screenshots/backup-health.png" alt="Sync page backup card with CHECK LIVE, VERIFY LATEST, KEEP 8 and per-snapshot CHECK buttons" width="100%"></p>

### Portable archive, revisions and repair

<p align="center"><img src="assets/screenshots/backup-archive.png" alt="Backups card with PORTABLE ARCHIVE export, import latest and repair database buttons" width="100%"></p>

- **EXPORT ARCHIVE** dumps every user table to `exports/lattice-archive-YYYYMMDD-HHMMSS.json`
  with a `lattice-archive-v1` header, per-table column names and rows. SQLite internals and FTS
  shadow tables are excluded; blobs round-trip as hex objects. The toast includes the file size.
- **IMPORT LATEST** finds the newest archive in `exports/`, takes a fresh safety snapshot, then
  replaces table contents in a transaction with foreign keys temporarily off. Columns are
  intersected with the live schema so archives made by older builds still import, and the FTS
  index is rebuilt on reload. A missing account signs out cleanly instead of corrupting state.
- **REPAIR DATABASE** runs `REINDEX`, removes orphaned task-tag / project / dependency /
  reminder / notification rows and dangling reading-list references, vacuums the file, then
  reports the before/after `integrity_check` plus how many orphan rows were cleaned.
- **Conflict-ready revisions.** Every existing-task save records the previous row (title,
  description, notes, status, priority, due/start dates and snooze) in the `revisions` table
  before writing the new one; the newest 80 revisions per account are kept. The table is a
  foundation for future merge/conflict UI and sync.
- Archive table filtering, scalar/blob JSON round-trips are covered by unit tests; the live QA
  pass exported a 73 KB archive with 53 tasks, imported 506 rows back with a safety snapshot and
  confirmed counts stayed intact.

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
| `src/model.rs` | domain types: statuses, tasks, habits, moods, categories |
| `src/cloud.rs` | direct Drive / Graph / Dropbox REST calls and token renewal |
| `src/bridge.rs` | token-guarded localhost bridge for the browser extensions |
| `src/files.rs` | native file picker, opener and size formatting |
| `src/update.rs` | GitHub release check, download, unpack and self-replace |
| `src/theme.rs` | both palettes and semantic roles |
| `src/charts.rs` | canvas charts |
| `src/icons.rs` | inline SVG icons and the 111-glyph category icon library |
| `src/views/` | overview, today, tasks, board, habits, mood, reading, journeys, insights, categories, structure, trash, profile, sync, settings, about, avatar crop, auth, editors |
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

- **No account server.** Accounts are local rows in the same SQLite file.
- **No telemetry, analytics or crash reporting.**
- **No hidden sync.** Cloud is an explicit button press and an optional token.
- **No OS-level notifications.** Habit and task reminders are in-app toasts.
- **No native Android APK yet.** The Termux:X11 route is the honest working path while GPUI's
  mobile backend catches up.
- **No plugin system, no scripting console.** The 22 built-in statuses (+ custom statuses),
  six priorities and tag grammar are the whole extension surface.

---

<p align="center"><sub>Built with Rust, GPUI and a certain amount of affection for paper.</sub></p>






