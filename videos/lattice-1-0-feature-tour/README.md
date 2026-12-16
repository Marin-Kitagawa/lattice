# Lattice 1.0 — Feature Tour (HyperFrames video)

A 1 min 51 s, 1920×1080, 30 fps showcase of **every Lattice 1.0 feature**, authored as an editable
HyperFrames composition and rendered to MP4. All screenshots are real Lattice UI captures; the
background music is an original locally synthesized ambient pad (no third-party samples).

- **Watch:** [`renders/lattice-1.0-feature-tour.mp4`](renders/lattice-1.0-feature-tour.mp4)
  (33 MB, H.264 High / yuv420p, AAC 48 kHz stereo, 30 fps, 111 s)
- **Poster:** [`renders/poster.png`](renders/poster.png)
- **Composition:** [`index.html`](index.html) — single standalone root with ten `.clip` scenes and
  one paused GSAP root timeline on `window.__timelines["main"]`.
- **Brief & storyboard:** [`BRIEF.md`](BRIEF.md), [`STORYBOARD.md`](STORYBOARD.md).

## Chapters

| Time | Chapter | Features demonstrated |
| --- | --- | --- |
| 0:00–0:06 | Title | Brand, tagline, native Rust + GPUI, one SQLite ledger, 17 pages, 2 skins, 101 tests, zero telemetry |
| 0:06–0:18 | 01 · The desk | Overview dashboard, widget strip + palette toggle, 30-day mood chart, habit rings, status mix, 17-page shell, Midnight Brass skin |
| 0:18–0:31 | 02 · Flow | Command palette (fuzzy + FTS5 FULL TEXT, `>` prefix, cap 60), quick capture grammar/live chips, shortcut sheet, smart lists, key chords |
| 0:31–0:45 | 03 · Planning | Due/start dates + validation + row badges, quick chips, Today agenda, snooze, dependency loop guard + BLOCKED counts, templates, bulk select/undo, automation rules |
| 0:45–0:56 | 04 · Tasks & Board | 22 statuses + custom auto-columns, 111-glyph icons, unlimited nesting, Markdown + syntax highlighting + FiraCode ligatures, clickable @mentions, priorities/tags/categories/time/repeat/reminders, notification center |
| 0:56–1:10 | 05 · Habits & Wellbeing | Quantity/Boolean/Checklist modes, calendar 1900–2200, grace days, skip + pause exemptions, 30-week heatmap, reading progress ±10 + auto-read + highlights, mood journal tags + CSV export, reminder logs |
| 1:10–1:22 | 06 · Insights & Review | Stat tiles, all-status bars, status families, week bars + kept days, mood curve, correlations (Pearson r), CSV export + clipboard, offline 1040×620 PNG infographic, weekly review overlay + saved reflections, Overview widgets |
| 1:22–1:33 | 07 · Safety & Portability | VACUUM INTO snapshots, CHECK LIVE / per-row CHECK / VERIFY LATEST, KEEP 8 rotation, portable lattice-archive-v1 JSON export/import with safety snapshot, REPAIR DATABASE orphan cleanup, conflict-ready revisions, cloud/folder copies |
| 1:33–1:43 | 08 · Platform & Automation | Per-account automation rules, Alt+1…9 page navigation, CLI `--version` / `--capture`, token-guarded localhost browser bridge, SQLite WAL/cache/indexes/PRAGMA optimize, 101-test gate |
| 1:43–1:51 | Finale | Lattice 1.0.0 summary, stats pills, repository URL and tag `v1.0.0` |

## Project layout

```
lattice-1-0-feature-tour/
├── index.html              editable composition (all scenes, CSS, GSAP timeline)
├── hyperframes.json        registry/path/authoring skill metadata
├── package.json            pinned hyperframes@0.10.46 dev/check/render scripts
├── BRIEF.md                intent, look, audio, must-haves
├── STORYBOARD.md           time-coded scene plan and handoffs
├── assets/
│   ├── fonts/              Bricolage, Instrument Serif, DM Mono (copied from repo assets)
│   ├── shots/              17 real Lattice screenshots used in the video
│   ├── logo_lattice*.png   brand mark (two copies to keep media discovery unique)
│   └── bgm.mp3             original synthesized ambient pad (111 s, 48 kHz stereo)
└── renders/
    ├── lattice-1.0-feature-tour.mp4
    └── poster.png
```

## Regenerate

Requirements: Node.js ≥ 20, FFmpeg on PATH, HyperFrames 0.10.46 (fetched via `npx --yes`),
Chrome headless shell (HyperFrames downloads it on first render).

```powershell
cd videos/lattice-1-0-feature-tour
npx --yes hyperframes@0.10.46 check
npx --yes hyperframes@0.10.46 snapshot --at=1,10,23,36,49,61,75,88,97,107 --no-end --out .\snapshots
npx --yes hyperframes@0.10.46 render --output renders/lattice-1.0-feature-tour.mp4 --fps 30 --quality high --workers 4
```

The render is deterministic: GSAP timeline is paused and registered on `window.__timelines["main"]`;
no clocks, network, random values or input state; all fonts and screenshots are local.

## Verification

- `hyperframes check`: **ok**, 0 errors across lint, layout, runtime, contrast, motion, audio and
  craft. Remaining warnings are structural suggestions (single monolithic composition with 10
  nested scenes and a few text-contrast/dead-stretch advisories) — zero blocking findings.
- Snapshots at 1, 10, 23, 36, 49, 61, 75, 88, 97 and 107 s were inspected visually for overlap,
  clipping and readability.
- `ffprobe`: 1920×1080, 30 fps, H.264 High yuv420p + AAC stereo 48 kHz, 111.000 s, 34.67 MB
  (2.5 Mb/s); audio bed present (generated pad mixed at low level).
- Source audio `assets/bgm.mp3`: 111.0 s, 160 kb/s MP3; four-chord ambient pad crossfaded with
  fades and limiter, mixed at `data-volume="0.32"`.

## Editing notes

- Scenes are `<section class="clip scene" data-start=… data-duration=…>`; the root duration is
  111 s. Each scene is self-contained with absolute positions on a 1920×1080 canvas.
- Animate children inside scenes (never `.clip` with `autoAlpha`/`visibility`). Keep the single
  paused root timeline registered at `window.__timelines["main"]` and `tl.seek(0)` at the end.
- Assets referenced with relative paths; do not add external network assets. Keep BGM/animation
  deterministic if re-rendering.
