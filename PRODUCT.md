# Product

<!-- impeccable:product-schema 1 -->

## Platform

native — Linux desktop (X11/Wayland), iced 0.14. No web or mobile surface.

## Stack

Existing Rust workspace; the launcher is the `s4/launcher` crate (`s4launcher`) using iced with the tiny-skia renderer. The game itself is untouched.

## Users

Returning owners of *The Settlers IV Gold* (GOG 2.50.1516) on Linux who already have the game and a built port. Their job: start playing quickly with their preferred resolution and scaling. A secondary audience is a first-time user who needs the folder validated, the code translated, and `s4play` built before they can play.

## Product Purpose

The launcher is the front door to the native, Wine-free port. It finds the game, checks the exact supported GOG build, runs the project's setup, and starts `s4play` with the picture settings the game actually accepts. Success is a short, confident path from desktop to main menu without a terminal, and a clear account of what is missing when the path is blocked.

## Positioning

It is the only launcher that drives the real lifted Settlers IV engine: it validates the 2.50.1516 GOG executables, exposes the engine's own resolution and scaling contract, and turns the project's lift/build scripts into a visible readiness state. A generic game launcher or a Wine wrapper cannot truthfully copy that.

## Operating Context

The game folder can live anywhere: a GOG install, a Lutris prefix, an extracted copy, or `extracted/s4` in a checkout. Setup is a long-running local build (`tools/setup.sh`: version check, translation, cargo build) that must be watched; it is rerunnable and may need `--force` for an otherwise usable build. The launcher runs on a desktop session, uses the user's own game icon at run time, and never asks for sudo. Paths are detected on every start and are not stored; resolution and scaling are remembered.

## Capabilities and Constraints

- Detection: `S4_GAME`/`S4_ROOT`/`S4PLAY`, repository marker, `extracted/s4`, a bounded `$HOME/Games` scan, the Lutris default, then `s4play` on `PATH`.
- Screen contract: `auto`, `keep`, the game's small modes, or any `WxH` from 800×600 to 7680×4320; scaling `pixelart`, `linear`, `nearest`, `integer`.
- Setup: `tools/setup.sh` with a non-mutating `--check`; streamed output; process-group cancellation; no privileged installs.
- Launch: `s4play` with the game folder, resolution and scaling; streamed output; exit status.
- Constraints: Linux desktop only; dynamically linked X11/Wayland through iced/winit; no game assets or third-party interface art committed; the window icon is the user's own game icon modified in memory. S3, save browsing, LAN shortcuts and packaging beyond a desktop entry are out of scope.

## Brand Commitments

**Keep Settlers IV style.** The user has explicitly pinned the in-game menu language: carved stone, dark iron, parchment, gold bevels, heraldic accents and a weighty serif display voice. All artwork must be original work inspired by that language; no game art, logos, textures or UI graphics may be copied. The fixed commitment is the world, not a game-menu layout: the surface stays a working launcher.

The interaction commitment is a **setup-first readiness ritual** for a returning player: readiness is checked first, and the path becomes one dominant action once the gate is open.

## Evidence on Hand

- The game is installed at `/home/rouven/Games/Settlers 4 Gold`; the main menu and its stone/gold visual language were observed directly.
- A verified 2.50.1516 copy produces a built `s4play`; `tools/check_game.sh` validates the executables; `tools/setup.sh --check` is the readiness check.
- No game screenshots, textures or icons are committed. The launcher's committed icon is original; the runtime icon comes from the user's own copy.

## Product Principles

1. **Readiness before spectacle.** Show what is true and what is missing before offering the entrance.
2. **One gate, not a form.** When the path is clear, one dominant action opens the game; everything else supports it.
3. **State is evidence.** Checks, builds, launches and failures are shown from real process state; force never masquerades as support.
4. **A Settlers room, not a Settlers costume.** The world lives in type, palette, density and one carved readiness seal; controls remain standard, legible desktop controls.
5. **Original craft only.** Every ornament is made for this project; the game supplies the idiom, never the pixels.

## Accessibility & Inclusion

Keyboard-reachable controls, visible focus, contrast suitable for a dim desktop, and a resizable window down to 820×640. No formal audit has been run; future work should preserve these.

## Open Decisions

- None. The built typefaces, palette and ornamental construction are recorded in DESIGN.md and `.impeccable/design.json`.
