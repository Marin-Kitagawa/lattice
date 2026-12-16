---
duration: 111
format: 1920x1080
fps: 30
music: original ambient pad (assets/bgm.mp3)
---

# STORYBOARD — Lattice 1.0 Feature Tour

One standalone HyperFrames composition (`index.html`, root `data-composition-id="main"`,
`data-duration="111"`). One paused GSAP root timeline registered on
`window.__timelines["main"]`. Ten contiguous `section.clip.scene` chapters; every animation targets
child elements, never `.clip` visibility/autoAlpha. No narration is required; the on-screen copy
carries the full story. Audio is a single host `<audio id="bgm">` bed.

## 0:00–0:06 · Title (Organico)

- Warm paper background, three concentric fine rings right, soft clay/olive glows, dot grain.
- Logo tile top-left, kicker `LATTICE 1.0.0 · A CALM NATIVE DESK`, Instrument Serif headline
  “A quiet place / for what matters.” and italic clay “Grow gently.”
- Lead: “Tasks, habits, moods, reading, journeys and weekly reviews — one local ledger, two
  finished skins, zero telemetry.”
- Pills: Rust + GPUI · One SQLite ledger · 17 pages · 2 skins · 101 tests.
- Motion: logo drop-in, ring breathe, headline lines rise, pill stagger.

## 0:06–0:18 · 01 · The Desk — Overview & skins

- Left: real Overview screenshot in a soft-shadow frame, caption “ORGANICO SKIN · LANDING PAGE:
  OVERVIEW”. Right: “Your day, quietly measured.” + three dot items explaining the Overview widget
  strip (persisted toggle), the calm instrument panel, and the 17-page shell.
- Bottom-left inset pops in at ~9.5 s: Midnight Brass `today-brass.png` with pill label
  “MIDNIGHT BRASS · SAME ROWS, SECOND SKIN”.
- Keycaps: Ctrl + K palette · Alt + 1…9 pages · F1 shortcuts.

## 0:18–0:31 · 02 · Flow (Midnight Brass dark)

- Big serif “Capture anything. Find everything.” + subtitle.
- Three overlapping screenshot frames: command palette (left, `palette.png`), quick capture with
  live chips (right top, `quick-capture.png`), smart lists/FTS result (right bottom,
  `smart-lists.png`).
- Three copy rows: palette scoring/FTS merge/cap 60; quick capture grammar and preview; smart list
  filters + shortcut sheet groups.
- Keycaps: Ctrl+K · Ctrl+Shift+Space · Alt+1…9 · F1 / Ctrl+/.

## 0:31–0:45 · 03 · Planning (Organico)

- Headline “From a typed date to a calm agenda.”
- Right top: PLANNING editor screenshot (`task-planning.png`); right bottom overlapping:
  Agenda + BLOCKED/SNOOZED badges (`task-dependencies.png`), with slow image push-in.
- Five numbered feature rows: Due&start, Today agenda, Snooze&dependencies (loop guard),
  Templates&bulk with snapshot Undo, Automations on save.

## 0:45–0:56 · 04 · Tasks & Board (Organico)

- Left: Board screenshot with all 22 status columns (`board.png`), slow zoom.
- Right: “A board that bends to your workflow.” + four dot items: 22 statuses + custom auto-column
  with 111 icons; unlimited nesting; Markdown titles/notes, syntax highlighting + FiraCode
  ligatures and live @mentions; priorities, tags, categories, time, repeat, reminders, bell log.
- Bottom pill strip summarizes the chapter.

## 0:56–1:10 · 05 · Habits & Wellbeing (Organico)

- Left headline “Small things, kept gently.” + five dot items: three modes + calendar to 1900;
  grace/skip/pause exemption; 30-week heatmap; reading progress + highlights and mood tags/CSV;
  reminders and notification log.
- Right screenshot collage: Habits page, reading-progress/highlights, Mood page, habit heatmap
  wide strip. Each frame fades/slides in, mood continues a slow zoom.
- Bottom band pills: modes, calendar, heatmap, reading, mood CSV.

## 1:10–1:22 · 06 · Insights & Review (Organico)

- Left headline “Numbers that tell the truth.” and Insights screenshot (`insights.png`, slow zoom).
- Right four feature rows: correlations Pearson r + labels/shared-day guard; CSV + clipboard and
  1040×620 offline PNG; weekly review anchored to Monday with saved reflection; Overview widget
  strip toggle.
- Bottom right small frame of the weekly review overlay (`weekly-review.png`) pops in.

## 1:22–1:33 · 07 · Safety & Portability (Midnight Brass dark)

- Headline “Verified backups. Portable archives. A repairable ledger.” + lead.
- Four dark glass cards: Snapshots/verify/rotate; portable `lattice-archive-v1` JSON import; repair
  database orphan cleanup; conflict-ready revisions + optional cloud/folder copies.
- Two dark-framed screenshots below: `backup-health.png`, `backup-archive.png`, slow zooms.
- Bottom guarantee strip: pre-action safety snapshot, read-only verification, column intersection,
  34 tables + FTS5, exports/backups/attachments/avatars.

## 1:33–1:43 · 08 · Platform & Automation (Organico)

- Headline “Quiet leverage, programmable.”
- Right top: automations overlay (`automations.png`) slow zoom. Bottom right: terminal card
  showing `lattice --version` → `1.0.0` and `lattice --capture "Outline launch #work !p1 @Inbox
  due:tomorrow"` → `Captured #60` with explanation.
- Left four feature rows: automation rules; keyboard/page shortcuts; CLI + browser bridge; SQLite
  performance + 101 tests.
- Bottom keycaps: Alt+1…9, Ctrl+K, Ctrl+Shift+Space, 101 tests.

## 1:43–1:51 · Finale (Midnight Brass dark)

- Glow breathes; logo tile centered, giant Instrument Serif “Lattice 1.0.0”, italic brass
  “grow gently.”
- Stat pills: 17 pages · 34 tables + FTS5 · 101 tests · 2 skins · 1 SQLite file · 0 telemetry.
- Footer: github.com/Marin-Kitagawa/lattice · tag v1.0.0 · Windows-first, source builds for
  Linux/macOS/Android; tiny credit line Rust 2024 · GPUI + gpui-kit 0.12 · SQLite with FTS5.

## Handoffs

Every chapter starts as a clean scene cut on a deliberate background contrast switch (paper ↔
night). No element visibly continues across a boundary; each scene opens with its own anchored
screenshot/text entrance rather than carrying a shared object.
