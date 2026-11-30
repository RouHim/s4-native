---
name: Settlers IV Launcher
description: A readiness gate into the native Settlers IV port, carved in stone and old gold.
colors:
  old-gold: "#c8a44d"
  gold-light: "#e6ca7e"
  gold-dark: "#654d20"
  moss: "#83a252"
  amber: "#d9a342"
  rust: "#d97152"
  sapphire: "#4073a6"
  basalt: "#13160e"
  stone: "#252a1b"
  stone-raised: "#303622"
  iron: "#0f120b"
  cream: "#efe4c3"
  muted: "#a09878"
typography:
  display:
    fontFamily: "Cinzel, serif"
    fontWeight: 400
  body:
    fontFamily: "Alegreya Sans, sans-serif"
    fontWeight: 400
    fontSize: "15px"
  label:
    fontFamily: "Alegreya Sans, sans-serif"
    fontWeight: 500
    fontSize: "11px"
  mono:
    fontFamily: "monospace"
    fontSize: "11px"
rounded:
  panel: "14px"
  control: "6px"
  chip: "4px"
  seal: "98px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
components:
  button-seal:
    backgroundColor: "{colors.old-gold}"
    textColor: "{colors.basalt}"
    rounded: "{rounded.seal}"
    padding: "0"
    size: "196px"
  button-secondary:
    backgroundColor: "{colors.iron}"
    textColor: "{colors.cream}"
    rounded: "{rounded.control}"
    padding: "6px 12px"
  input-text:
    backgroundColor: "{colors.iron}"
    textColor: "{colors.cream}"
    rounded: "{rounded.control}"
    padding: "8px"
    height: "34px"
  chip-ready:
    backgroundColor: "rgba(131, 162, 82, 0.14)"
    textColor: "{colors.cream}"
    rounded: "{rounded.chip}"
    padding: "2px 6px"
  panel:
    backgroundColor: "{colors.stone}"
    textColor: "{colors.cream}"
    rounded: "{rounded.panel}"
    padding: "14px"
---

# Design System: Settlers IV Launcher

## Overview

**Creative North Star: "The Readiness Gate"**

The launcher treats starting the game as a gate you pass, not a form you fill. The screen reads in one order: the game folder, the version and requirements, the build. Three state gems sit on a riveted ring; the gold seal at the bottom right is the only entrance, and its face changes from CHECK to SET UP to ENTER to STOP. The stone room is quiet until the gate opens.

The world comes from the Settlers IV in-game menu without copying it. Deep olive stone, near-black iron, warm cream, old gold, and small state gems supply the material. Cinzel caps carry the carved voice; Alegreya Sans keeps the working labels plain. Every ornament is original: the ring, rivets, bevels, and seal are drawn in code, and the only image is the user's own game icon read at run time.

**Key Characteristics:**
- Readiness before spectacle; the three steps are always visible.
- One primary action, expressed as a carved seal whose label follows state.
- Standard desktop controls inside a stone-and-gold room.
- Tone lives in borders, fills, and gems; labels stay cream for contrast.
- No copied game art, no textures, no glass, no gradient text.

## Colors

A restrained Settlers palette: olive stone and iron carry the surface, old gold carries the entrance, and muted state colors carry readiness.

### Primary
- **Old Gold** (#c8a44d): the seal disk, focus borders, active handles, and the wordmark's light layer. It is the only large gold field on the screen.
- **Gold Light** (#e6ca7e): the carved top edge of headings and the seal center.
- **Gold Dark** (#654d20): panel borders, inactive handles, and the dark under-edge of carved lettering.

### Secondary
- **Moss** (#83a252): ready state, successful checks, the first and third gems.
- **Amber** (#d9a342): working or waiting state.
- **Rust** (#d97152): attention, mismatch, failure, and the running Stop seal.
- **Sapphire** (#4073a6): text selection and the one cool accent inherited from the game frame's blue gems.

### Neutral
- **Basalt** (#13160e): the app shell's deepest ground.
- **Stone** (#252a1b): working panels and the tablet body.
- **Raised Stone** (#303622): the lit top of panel gradients.
- **Iron** (#0f120b): inputs, the chronicle, and secondary buttons.
- **Cream** (#efe4c3): primary text and chip labels.
- **Muted** (#a09878): hints, paths, subtitle, and disabled labels.

**The One Gate Rule.** Old Gold as a large fill belongs to the seal alone. Other actions are iron with a gold seam; a second gold button would split the entrance.

**The State-in-the-Edge Rule.** State color sits in the chip border and fill, never in the chip label. Chip text is always Cream; the gem or border carries the tone.

## Typography

**Display Font:** Cinzel (with serif fallback)
**Body Font:** Alegreya Sans (with sans-serif fallback)
**Label/Mono Font:** Alegreya Sans for labels; system monospace for the chronicle

**Character:** Cinzel gives the launcher its carved, inscriptional voice; Alegreya Sans keeps the controls humanist and readable at 11–15px. The pairing is ceremonial at the top and practical in the work area.

### Hierarchy
- **Display** (400, 26px): the SETTLERS IV wordmark, with a 1px iron under-edge.
- **Headline** (400, 18px): the seal's state word, ENTER / SET UP / STOP.
- **Title** (400, 12–13px, uppercase): READINESS, PICTURE, CHRONICLE; carved with the same under-edge.
- **Body** (400, 11–15px): step titles, hints, and log lines; step titles are 15px.
- **Label** (500, 10–11px, uppercase): state chips, the seal's second line, and the status pill.

**The Carved Word Rule.** A heading is Gold Light text over a 1px Iron copy shifted down one pixel. Never a gradient, never a soft glow; the shadow is a hard carved edge.

## Layout

A 1000×720 desktop window, minimum 820×640. A tiling compositor may give the window more height; the content board caps at 1000×720 and centers on a basalt backdrop, so the composition never stretches. A 16px shell pad holds a header, two work areas, and a single footer line. The header carries the wordmark and a status pill. The body is a wide left column and a fixed 330px right column. The left column holds the readiness tablet and the picture strip directly beneath it; the tablet stretches to keep those related settings attached. The right column holds the chronicle and the 196px seal, with the seal at the bottom right. The footer names the last status and the next action.

Spacing rhythm: 4px inside chips, 6–8px inside controls, 8–10px between related rows, 12–16px between regions. Step rows sit inside the tablet with a 2px gold seam between them; the pull toward the seal is vertical, not a card grid.

## Elevation & Depth

Tonal layering, not card shadows. Basalt ground, Stone panels, Iron insets, and a 2px Gold Dark border define depth. The only cast shadow is under the seal, where a physical object earns one. A 1px Iron copy under each heading supplies carved depth. No glass, blur, beveled divs, or repeated drop shadows.

## Shapes

Panels use a 14px outer radius and 12px inner radius. Controls and buttons use 6px, chips 4px, and the seal is a true 196px circle with a 98px hit radius. Borders are 1–2px old gold; the ring is iron with eight rivets. Gold seams are single 2px rules, never side stripes.

## Components

### The Seal
The signature entrance. A 196px hit area contains a 140px visible disk inside an iron ring. The ring carries eight gold rivets and three state gems at the crown: game, version, build. Ready uses the gold disk; running uses a dark rust disk with Cream STOP. The whole 196px circle is clickable, not just the center; Enter and Space activate it when no field consumes the key.

### Buttons
Secondary actions are iron rectangles with a 1px Gold Dark border, 6px radius, and 6px/12px padding. Hover lifts the border to Old Gold; pressed returns to Gold Dark; disabled halves the border and uses Muted. Standard desktop buttons, never game-menu plaques.

### Chips
A 4px-radius capsule with a tone-tinted fill, a tone border, and Cream text at 11px. Ready is moss, supported is moss, mismatch is rust, working is amber, not-checked is muted. The tone never replaces the label's contrast.

### Inputs and Selects
Iron fields with a 1px Gold Dark border and 6px radius; value Cream, placeholder Muted, selection Sapphire. Focus raises the border to Old Gold. Standard text input and pick-list behavior.

### Panels and Chronicle
Stone panels with 2px Gold Dark borders and 14px radius; the chronicle is Iron with a 12px radius. The log uses 11px monospace with gold `==` markers, rust for errors, moss for OK lines, and Cream for everything else. Scrollbars are iron rails with gold-dark scrollers.

## Do's and Don'ts

### Do:
- **Do** keep the seal as the only large gold field and the only primary action.
- **Do** use Cream for chip and status labels; carry state in the border, fill, and gem.
- **Do** keep controls standard: text inputs, pick lists, checkboxes, and buttons behave like desktop controls.
- **Do** carve headings with the 1px Iron under-edge and Gold Light face.
- **Do** preserve the full 196px seal hit area and the 820×640 minimum layout.

### Don't:
- **Don't** copy game art, textures, logos, icons, or UI graphics; the world is type, palette, density, and the original seal.
- **Don't** add a second gold button or a second ornamental focal point.
- **Don't** use gradient text, glass, blur, side stripes, glyph icons, or card grids.
- **Don't** label an action "Press Enter" unless the key is wired; name the seal instead.
- **Don't** let a chip's tone color its text below 4.5:1; Cream is the label voice.
