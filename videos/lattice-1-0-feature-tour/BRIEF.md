# BRIEF — Lattice 1.0 Feature Tour

- **Deliverable:** 16:9 showcase MP4 (1920×1080, 30 fps, H.264 + AAC) for Lattice 1.0.0.
- **Intent:** show-it-as-is feature tour — real Lattice screenshots and real feature copy, arranged
  as a motion-led product showcase. No invented UI, no fake data claims.
- **Audience:** existing Lattice daily drivers and people evaluating Lattice 1.0 for the first time.
- **Length:** 111 seconds (under the 3-minute hard cap; ten chapters).
- **Narration:** none — every explanation is on-screen kinetic typography. Silent-safe.
- **Audio:** an original, locally synthesized ambient pad (`assets/bgm.mp3`, four slow chords with
  low-pass filter, fades and limiter) mixed at low bed volume; no third-party music or samples.
- **Look:** warm paper `#FBF3E9` and clay `#9D4B2E` from Organico, alternating with Midnight Brass
  night `#0B0E13` and brass `#C9A961` for Flow, Safety and Finale chapters.
- **Type:** Instrument Serif display, Bricolage Grotesque UI, DM Mono for labels, keys and CLI.
- **Tooling:** HyperFrames 0.10.46 (`hyperframes check`, `hyperframes snapshot`, `hyperframes render`),
  GSAP paused root timeline, Chrome headless shell capture, bundled local fonts.

## Must-haves covered

1. Command palette, quick capture grammar, shortcut sheet, FTS5 full-text and saved smart lists.
2. Due/start dates, Today agenda, snooze, dependencies, templates, bulk actions + undo, automations.
3. Tasks/Board: 22 statuses + custom auto-columns, nesting, Markdown + FiraCode, mentions, time,
   tags, categories, priorities, reminders, notification center.
4. Habits & Wellbeing: three modes, arbitrary calendar, grace/skip/pause, 30-week heatmap,
   reading progress + highlights, mood journal + tags + CSV.
5. Insights & Review: stat tiles, status counts/families, correlations, CSV/PNG exports, weekly
   review, Overview widgets.
6. Safety & Portability: verified snapshots, rotation, portable JSON archive, repair, revisions,
   cloud/folder copies.
7. Platform: automation rules, Alt+1…9 navigation, CLI --capture, browser bridge, SQLite tuning,
   101 tests, final 1.0.0 summary.
