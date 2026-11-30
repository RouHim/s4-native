---
version: 1
slug: "s4-launcher-src-app-rs"
primary_target: "s4/launcher/src/app.rs"
related_targets: []
---

# Surface brief — Settlers IV native launcher

Scope: the native desktop launcher window (`s4/launcher`, iced). Mode: Operate.
Audience/job: a returning GOG Settlers IV owner on Linux who wants to launch fast; a first-time user when the gate is blocked.
Must preserve: detection order, resolution/scaling contract, `--check`, setup with logs/force/cancel, launch/stop, no path persistence, original assets, standard desktop controls.
Primary action: a setup-first readiness gate whose one dominant action follows the state — check, set up, enter, stop.

## Direction contract

THESIS: The launcher is a readiness gate, not a settings form: it states whether the game can be entered, names the missing step, then turns into one carved entrance. It refuses the generic dark settings-page arrangement.

OWN-WORLD: deep olive-basalt ground, iron seams, parchment-warm cream, old-gold bevels, moss/amber/rust state gems. Cinzel caps with a carved dark under-edge for headings; Alegreya Sans for working UI; monospace only in the chronicle. Compact RTS density. The one signature is a riveted circular seal with three state gems that serves as the full primary hit area.

STORY: recognise the game, read the readiness, fix the one missing step, enter. A returning player passes in one glance; a first-timer gets explicit numbered steps.

FIRST VIEWPORT: 1000×720 default (minimum 820×640). Header: wordmark, subtitle, status pill. Left column: a readiness tablet with three numbered rows (Game folder; Version and requirements; Build) and a picture strip directly beneath it; standard controls. Right column: the Chronicle log in a dark iron panel above the 196px seal; bottom status line. Built adaptation: the seal moved from the 148px sketch to 196px because the primary action read too quietly; the tablet stretches to keep its settings attached.

FORM: standard desktop command surface — header, two work areas, action shelf. Iced inputs, buttons and pick lists keep their familiar behavior; the world enters through type, palette, density and the seal. No game-menu replica and no invented navigation.

CROSS-SURFACE: tokens and the seal’s state language can carry to an S3 launcher later.

RISK: ornament can crowd a task surface; confine it to the seal, the carved headings and thin gold seams, and verify the 820×640 minimum.

seed: pinned (user: “keep settler IV style”; ornate in-game menu, rendered originally)
