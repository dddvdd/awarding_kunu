# PESO Cagayan Awarding Reveal

> **100% offline Rust + WebAssembly ceremony reveal app** with 4 high-suspense reveal modes, procedural Web Audio SFX, and a hidden Operator Drawer.

---

## Pick Your Path

### 1. Just Test It Right Now (Zero Setup)
Open this file directly in Chrome or Edge (double-click it—no server needed):

```text
dist/peso-cagayan-awarding-reveal-standalone.html
```

---

### 2. Run Locally with Live Reload (For Developers)

**Prerequisites:** [Rust](https://rustup.rs/) + [Trunk](https://trunkrs.dev/) (`cargo install trunk`)

Run these two commands in the project root:

```powershell
rustup target add wasm32-unknown-unknown
trunk serve --open
```

- Opens in your browser at **`http://127.0.0.1:8080`** (configured in `Trunk.toml`).
- Automatically recompiles and reloads when you edit files in `src/`, `styles.css`, or `index.html`.

---

### 3. Build the Single-File Offline Venue Bundle

```powershell
trunk build --release
powershell -ExecutionPolicy Bypass -File scripts/build-standalone.ps1
```

Outputs **`dist/peso-cagayan-awarding-reveal-standalone.html`** (self-contained CSS, JS, and WASM—works from a USB drive or `file://` with zero internet).

---

## Stage Cheat Sheet (Keyboard Shortcuts)

| Key | What It Does | When |
| --- | --- | --- |
| **`Space`** | Start spin / draw | Idle on stage |
| **`Enter`** or **`Esc`** | Close winner modal & mark winner revealed | Winner modal open |
| **`1`–`9`**, **`0`** | Silently queue contender #1–#10 for next spin | Idle on stage (no UI cue!) |
| **`Ctrl + Shift + O`** | Open / close hidden **Operator Control Drawer** | Anytime |
| **`R`** | Reset active award category (all winners back to 0) | Idle on stage |
| **`F11`** | Browser fullscreen for stage/projector | Anytime |

---

## The 4 Reveal Modes

Switch modes from the stage header at any time:

1. **Roulette Wheel** — Canvas wheel with gold pins, flapping pointer, and near-miss deceleration.
2. **Slot Matrix (5×5)** — 5 spinning columns locking left-to-right onto 1 of 7 randomized paylines (5 rows + 2 diagonals).
3. **River Derby** — Multi-lane Cagayan River boat race with dynamic lead changes and a finish-line surge (also handles simultaneous tied CSV winners).
4. **Elimination Grid** — Spotlight hops across contender tiles, eliminating decoys down to a **Final 2** ping-pong showdown.

---

## Hidden Operator Drawer (`Ctrl + Shift + O`)

Click the bottom-right **Operator** pill or press **`Ctrl + Shift + O`** to manage the show behind the scenes:

- **Event & Org Branding:** Live-edit Organization Name, Office Name, and Event Title.
- **Awards Manager:** Switch between the 14 pre-loaded categories, or add/edit/delete awards.
- **CSV Roster Import:** Download the `.csv` template (`name,subtitle,notes,role,winner_order`) and upload custom rosters with `winner` / `filler` roles.
- **Pre-Set Winner Queue:** Drag-and-drop (`⋮⋮`) to reorder contenders, **Randomize Order**, or **Sort by Queue #**.
- **Single-Winner Decoys & Seals:** Toggle decoy padding and upload custom seal images.
- **Persistence:** Everything auto-saves to `localStorage` so accidental `F5` refreshes won't wipe your setup (use **Factory Reset** in the drawer to restore defaults).

---

## Project Map (Where Things Live)

```text
├── index.html                  # Trunk entry HTML
├── styles.css                  # Full offline styling (no CDN/Tailwind)
├── Trunk.toml                  # Trunk build & dev server config (127.0.0.1:8080)
├── scripts/
│   └── build-standalone.ps1    # Packages dist/ into 1 offline HTML file
└── src/
    ├── main.rs                 # App shell, stage layout, global hotkeys
    ├── state.rs                # Reactive AppStore + localStorage persistence
    ├── data/awards.rs          # 14 default award categories + CSV/bulk parsers
    ├── engine/
    │   ├── selector.rs         # Deterministic DrawPlan + stealth winner queue
    │   └── audio.rs            # Procedural Web Audio API sound effects
    └── components/             # Header, 4 reveal modes, contender board, modal, drawer
```

---

## Quick Fixes

- **`error[E0463]: can't find crate for std` / missing WASM target:**
  Run `rustup target add wasm32-unknown-unknown` first.
- **Tests:**
  Run `cargo test` to verify the selector engine, CSV parser, payline integrity, and derby physics.
- **Weird cached state after edits:**
  Open **Operator Drawer (`Ctrl + Shift + O`) → Factory Reset** to clear saved `localStorage` data.
