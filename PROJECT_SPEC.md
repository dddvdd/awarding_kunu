# `PROJECT_SPEC.md` — PESO Cagayan Awarding Reveal (Rust + WASM)

## 1. Tech Stack & Architecture

* **Language & Target:** Rust (2021) → `wasm32-unknown-unknown`
* **UI & Rendering:** **Leptos (`0.7`, CSR)** + HTML5 `<canvas>` (`web-sys`, `requestAnimationFrame`) + Web Audio API procedural sound effects
* **Bundler:** `trunk` (`trunk build --release` + `scripts/build-standalone.ps1` producing a standalone, 100% offline single-file HTML bundle for the venue laptop)
* **Persistence:** `gloo-storage` (`localStorage`) so custom lists, pre-set winner queues, and already-called winners survive accidental refreshes (`F5`)

---

## 2. Shared Stage UI & Pre-Set Engine (Across All 4 Modes)

### A. Live Contender Board (Persistent Visibility)

* Every contender in the active award category is visibly displayed on screen before and during the draw so the crowd always sees who is competing.
* **Auto-Elimination:** Previously revealed winners in multi-winner categories stay dimmed with a gold badge so they are never drawn twice.
* **Single-Winner Decoy Padding:** For single-winner awards, the pool automatically pads with fellow LGU/partner names so the race/grid/slot remains thrilling while locking the result to the true winner.

### B. Stealth Pre-Set Winner Engine (`src/engine/selector.rs`)

* **Ordered Queue (Operator Drawer — `Ctrl + Shift + O`):** Pre-set the exact winner sequence (`1`, `2`, `3`...) before the ceremony starts, paste custom lists, or import a `.csv` roster with `winner`/`filler` roles and `winner_order`.
* **Live Stealth Hotkeys:** Pressing `1`–`9` (or `0` for #10) silently queues that contender index for the *next* trigger without showing any UI change to the audience.
* **Unified `DrawPlan` Output:** Generates a deterministic `DrawPlan` containing `visible_index`, `entry`, `source`, `near_miss_indices` (2–3 decoys to tease right before the finish), and `duration_ms` so every reveal mode delivers peak suspense.

---

## 3. The 4 High-Suspense Reveal Modes

### Mode 1: Classic PESO Roulette Wheel (`src/components/roulette.rs`)
* Radial segmented wheel in **Province of Cagayan Royal Blue (`#0B3D91`), Cagayan Gold (`#F4C430`), and PESO Crimson (`#CE1126`)** with metallic gold pins and flapping pointer physics.
* Uses exact angular deceleration physics to tease 2–3 neighboring slices before settling squarely on `winner_index`.

### Mode 2: 5×5 Multi-Payline Slot Matrix (`src/components/slot_matrix.rs`)
* **Layout:** A 5-column × 5-row grid (25 cells) where each vertical column acts as an independent spinning reel cycling rapidly through the visible contender names.
* **7 Possible Winning Paylines (Randomized per Spin):**
  * Horizontal Rows 1 to 5 (`row 0..4, col 0..4`)
  * 2 Main Diagonals (`(0,0)→(4,4)` OR `(4,0)→(0,4)`)
* **Suspense Mechanics:** Locks columns left-to-right (`Col 1` → `Col 5`) with escalating pitch chimes, slowing Column 5 dramatically before snapping the 5th matching cell into place and illuminating the winning payline in glowing Cagayan Gold.

### Mode 3: Cagayan River Derby (`src/components/derby.rs`)
* **Layout:** Horizontal multi-lane race track (*Cagayan River Regatta / Sprint*) where every contender has their own visible lane, racer icon, and name banner at the starting gate.
* **Suspense Mechanics:** Dynamic rubber-banding velocity curves where decoy racers surge ahead early and trade leads at 50% and 80%, followed by a slow-motion finish-line surge where the pre-set winner crosses first.

### Mode 4: Elimination Spotlight Grid (`src/components/elimination_grid.rs`)
* **Layout:** Every contender in the active category is displayed as an illuminated stage tile in a responsive grid.
* **Suspense Mechanics:** A high-voltage gold/crimson spotlight hops rapidly from tile to tile, shattering/dimming decoy tiles with a bass thud until down to the **Final 2 tiles** (winner + 1 decoy), ping-ponging for 3 seconds before locking onto the winner.
