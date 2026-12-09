# Lattice

A calm, native desktop ledger for nested tasks, habits and moods - written in Rust with
[GPUI](https://gpui.rs), storing everything in a single local SQLite file.

Windows, Linux and macOS build natively. Android runs the same UI through Termux:X11 while
GPUI's native mobile backend catches up (see `README-ANDROID.md`).

## The shape of it

```
Account
 └─ Profiles            (many-to-many)
     └─ Workspaces      (many-to-many)
         └─ Projects    (many-to-many)
             └─ Tasks   (infinitely nested, many projects)
```

A workspace can belong to several profiles, a project to several workspaces, and a task to
several projects. The **Structure** page (the atlas) is where those memberships are made: every
row shows its parents and children as clickable chips, with rename and delete at the edge.

Each account always keeps a default profile (“Personal”), a default workspace (“Main”) and a
default project.

### Deleting

| Delete | What happens |
| --- | --- |
| a profile / workspace / project | its children move to the default one — nothing is lost |
| anything inside a default container | it moves to **Trash** |
| a task | its whole subtree moves to **Trash** |
| an item in Trash (`×` or *Empty trash*) | it is gone for good |

Restoring from Trash puts the item back exactly where it was, including re-attaching the tasks
that had been re-homed to the default project/workspace when its parent was deleted. Restored
ids are remapped when the old id has been taken.

## Tasks

- 22 statuses, from `[ ]` to-do through `[/]`, `[x]`, `[>]`, `[*]`, `["]`, `[l]`, `[b]`, `[i]`,
  `[S]`, `[I]`, `[p]`, `[c]`, `[f]`, `[k]`, `[w]`, `[u]`, `[d]`, and more — all shown in the
  status chooser and in *The 22 marks* legend.
- Nested subtasks, inline composer grammar: `Buy ink #studio #supplies !p2`.
- Six priority labels, free-form tags (including nested `parent/child` tags), text search, and
  filters by tag, priority and project.
- On **Tasks**, the `PRIORITY` and `TAGS n` rows list every priority and every tag in the current
  scope, with counts. Click any number of tags to narrow (all chosen tags must match, so
  `#travel #savings` finds tasks carrying both); selected tags stay first, and a `clear tags ×`
  chip appears while any tag is active.
- Today shows a capped, calm slice of the open tree; Tasks holds the full lattice.

## Board

- **Board** turns every one of the 22 statuses into its own column, for every profile. Columns
  wrap; remove one with `×` and bring it back with `+ COLUMN` (the button only appears while a
  status is missing).
- Drag a card and drop it over another column to change the task's status; drop it back where it
  was to cancel.
- Click a column's title (or its pencil) to open the **column editor**: every task in that column
  with `EDIT` (the full task modal), `MOVE` (a status picker that moves the task to another
  column), and `REMOVE` (to trash). `ADD TASK TO THIS COLUMN` jumps straight into the column's
  composer.
- Every column has its own composer — writing a task there files it under that status
  immediately, and it shows up in **Tasks** like any other.
- Only top-level tasks appear as cards; nested tasks show as an `N nested` count and are edited
  from the task modal.

## Task editor

**New task** (the top-bar button, which adapts to the current page) opens the create modal; a
task's title or pencil opens the same modal in edit mode.

- title, one-line description, status (all 22 marks in a grid), priority, and any number of
  projects;
- a tag dropdown listing every tag with multi-select, plus a “new tags” field that splits on
  commas/spaces and creates several at once (`print, errands, ideas`);
- markdown notes (`# heading`, `- bullets`, `> quote`, `**bold**`, `*italic*`, `` `code` ``) with
  an in-place preview toggle;
- the direct subtask list plus an “add a nested task” field;
- tracked time for the task, a minute entry (`25`, `90m`, `1.5h`, `1:30`) and start/stop.

Nothing is written until **Save changes**; Esc or Cancel discards the draft.

## Time tracking

- Every task row and board card carries a clock + total. Click it to open a small time drawer:
  enter minutes and **LOG**, or **START** a live timer. The timer ticks in the title bar of the
  drawer and in the row chip, and only one timer runs at a time per account.
- With a project selected on **Tasks**, a project strip appears under the header with the rolled-up
  time of its tasks, a project timer, and **LOG TIME** for direct project entries.
- Project rows in **Structure** show the same total and expose the same drawer.
- Time is stored as spans in `task_time`; deleting a task or project takes its spans with it.
- Deleting a profile/workspace/project re-homes tasks (and their time roll-up follows the task).

## Habits and mood

- **Habits** have a name, a free-form amount and unit ("50 pages", "4 bottles", "1 entry"), a
  goal and a step, a colour, a weekday schedule, an intention note, and a 30-day consistency
  strip. `New habit` opens the full create modal; each card's `EDIT` opens the same modal to
  change, delete or re-schedule it.
- **Calendar** is the first thing on the page: the last seven days as a sliding window of cells
  per habit. Satisfied days are filled in the habit's tone, partially done days are a lighter
  wash, and days with no progress stay empty; today is outlined. The habit modal adds a full
  month calendar so past progress can be entered or backfilled — click a day, type the amount,
  and `SET` (or `CLEAR`). The `GO TO` row takes any year (1900–2200), month and day and jumps
  straight there, so history can be filled in from as far back as needed (`TODAY` returns). In
  the create modal the calendar stays locked until both unit and goal
  are filled, and those backfilled days are written when the habit is saved.
- Reminders: switch **REMINDER ON** and set a time. At that minute (on a scheduled day) an in-app
  notification appears once, and only if the habit is still short of its goal. Editing the
  reminder resets the day's notification.
- **Mood** carries 78 named feelings grouped into Core, Bright, Warm, Steady, Low, Tired, Anxious,
  Angry and Complex — each with its own emoji. The page keeps a six-mood quick row; `ALL 78
  MOODS` and the top-bar `New mood` open the full picker with search, note, SVG mark and (for an
  existing entry) delete. Recent entries have a pencil to re-open them.
- Mood entries are timestamped, carry a note, and accept an optional SVG "mark" as inline SVG
  or a `file://` path (shown as a preview in the mood editor).
- Insights charts every status, the mood month, the habit week and the rhythm of days kept.

## Accounts

Sign in, or create as many ledgers on this machine as you like.

A fresh install seeds one demo ledger:

| Name | Email | Password |
| --- | --- | --- |
| Amara | `amara@lattice.local` | `lattice` |

Additional ledgers (the local test database also has Nadia and Iris) are created from
*Begin a ledger* on the sign-in card.

Passwords are salted and stretched (20 000 SHA-256 rounds) in `src/db.rs`. The session is
remembered in `settings.session`; sign out from the Profile page or the account card.

## Profile, backups and sync

The account card at the bottom of the sidebar and **Profile** in the navigation open *Your
corner*: rename the account, change the email, change the password, see the ledger totals, and
manage history.

- **Snapshots** are complete, consistent copies of the SQLite file, written with `VACUUM INTO`
  into `backups/` beside the database. *SNAPSHOT NOW* makes one, *RESTORE* copies every table
  back from a chosen snapshot (columns a snapshot does not have are skipped, so old files still
  restore), and the `x` removes it. A fresh safety snapshot is taken before every restore.
- **Sync** sends the newest snapshot to Google Drive, OneDrive or Dropbox by copying it into
  that provider's desktop sync folder, to any plain folder, or to a WebDAV endpoint with
  `curl` (URL + user + password). *RESTORE FROM SYNC* pulls the last remote snapshot back and
  restores it. Settings live in `settings.sync`; for cloud drives, point *SYNC FOLDER* at the
  folder the desktop client already mirrors.

## Two skins

- **Organico** — bone and clay, Bricolage Grotesque + Instrument Serif + DM Mono, rounded cards.
- **Midnight Brass** — night, brass rules, Cormorant Garamond + Outfit + IBM Plex Mono, square
  panels.

Switch with the pill at the bottom of the sidebar; the choice persists in `settings.skin`.

## Build and run

```powershell
cd lattice
cargo build --release --offline
.\target\release\lattice.exe
```

Fonts are embedded with `include_bytes!`, so the release binary is self-contained.

On Linux the same binary targets both display servers: the app builds with both the X11 and
Wayland backends enabled and picks Wayland when `WAYLAND_DISPLAY` is present, otherwise X11.
Vulkan drivers and xkbcommon are required either way (Mesa provides them on most desktops).

The database lives beside the executable (`target\release\lattice.db` while developing). If
that folder is not writable it falls back to `%APPDATA%\Lattice\lattice.db`. Set `LATTICE_DATA`
to choose a folder explicitly.

## Android

GPUI's desktop platform has no native Android (APK) backend at this pin, so the Android pipeline
does not pretend to produce one. `release-android.yml` builds the real UI for 64-bit ARM Linux
on an arm64 runner and publishes `lattice-<tag>-android-arm64-termux.tar.gz`; on a phone it runs
inside Termux:X11 with a proot-distro Ubuntu userland. The asset and step-by-step instructions
are in `README-ANDROID.md`. When `gpui-pre-mobile` tracks the GPUI snapshot used here, a native
APK job can replace this bundle without touching the other release pipelines.

## Prebuilt releases

Push a tag like `v0.1.0` and four GitHub Actions workflows build the app on their own runner
and attach the result to the matching GitHub Release:

| Workflow | Runner | Asset |
| --- | --- | --- |
| `release-windows.yml` | `windows-latest` | `lattice-<tag>-windows-x86_64.zip` |
| `release-linux.yml` | `ubuntu-22.04` | `lattice-<tag>-linux-x86_64.tar.gz` |
| `release-macos.yml` | `macos-14` | `lattice-<tag>-macos-universal.zip` |
| `release-android.yml` | `ubuntu-24.04-arm` | `lattice-<tag>-android-arm64-termux.tar.gz` |

All four can also be started by hand from **Actions → Run workflow** (build-only, no release
is published unless the ref is a `v*` tag). The macOS binary is unsigned; the first launch
needs *Right click → Open*, or clear the quarantine flag:

```bash
xattr -dr com.apple.quarantine /path/to/lattice
```

Linux runs on either X11 or Wayland (both backends are compiled in); Vulkan drivers are
required (Mesa on most desktops).

## Layout of the source

| Path | What lives there |
| --- | --- |
| `src/app.rs` | shell, titlebar, sidebar, right rail |
| `src/views/` | `today`, `tasks`, `habits`, `mood`, `insights`, `structure`, `trash`, `profile`, `auth`, shared `mod` |
| `src/state.rs` | `Lattice` state and every mutation/query |
| `src/db.rs` | schema, migrations, seeds, M:N helpers, trash snapshots and restore |
| `src/model.rs` | plain data types |
| `src/theme.rs` | both palettes and tone helpers |
| `src/charts.rs` | canvas charts |
| `src/icons.rs` | inline SVG icon bodies |
| `mockups/` | the HTML design studies the two skins came from |

`tools/` holds the PowerShell helpers used to screenshot, click and type into the running window
during visual QA, plus `dbq.py` for ad-hoc SQLite queries.
