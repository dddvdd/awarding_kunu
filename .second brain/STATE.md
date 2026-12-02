# STATE.md — PESO Cagayan Awarding Reveal

- **Phase:** Complete — 4 High-Suspense Reveal Modes + Live Contender Board + Unified `DrawPlan` + CSV Import
- **Active Spec:** `PROJECT_SPEC.md` & `AGENTS.md` (2026-12-01)
- **Reveal Modes:**
  1. `src/components/roulette.rs` — Classic PESO Roulette Wheel
  2. `src/components/slot_matrix.rs` — 5×5 Multi-Payline Slot Matrix (5 rows + 2 diagonals)
  3. `src/components/derby.rs` — Cagayan River Derby
  4. `src/components/elimination_grid.rs` — Elimination Spotlight Grid ("Squid Game" Hop)
- **Shared Stage:** `src/components/contender_board.rs` (Live Contender Board) + `src/engine/selector.rs` (`DrawPlan`)
- **Dataset & Import:** 14 Award Categories (13 official + Custom/Ad-Hoc) + CSV template download & `.csv` roster upload in `src/components/operator_drawer.rs`
- **Build Output:** `dist/peso-cagayan-awarding-reveal-standalone.html` (2,042.6 KB, 100% offline, 0 crate warnings)
- **Unit Tests:** `cargo test` — 12/12 passed (`2026-12-01`)
- **Latest Fixes:**
  - `state.rs`, `operator_drawer.rs`: Added **Randomize Order** button (`shuffle_active_entries`) in **Active Roster & Pre-Set Winner Queue** to shuffle list order while preserving queue/decoy/revealed states.
  - `awards.rs`, `state.rs`, `operator_drawer.rs`: Retained exact uploaded `.csv` row order on import and added an on-demand **Sort by Queue #** button (`sort_entries_by_queue`).
  - `operator_drawer.rs`, `state.rs`, `styles.css`: Replaced `↑`/`↓` arrows in **Active Roster & Pre-Set Winner Queue** with native drag-and-drop reordering (`⋮⋮` drag handle, drag/drop highlight, `reorder_entry`).
  - `selector.rs`, `derby.rs`, `winner_modal.rs`, `operator_drawer.rs`, `state.rs`: Added simultaneous multi-winner support when a CSV lists `winner_order = 1` for 2+ winners—auto-switches to **River Derby**, races all tied winners across the finish line at the same time, holds for a **3-second** delay, and flashes all winning names together in small cards inside the Winner Modal.
  - `slot_matrix.rs`, `styles.css`: Upgraded Slot Matrix cabinet with chasing marquee bulbs, flanking `R1`–`R5`/`↘`/`↗` payline rails, 5 recessed vertical reel drums with snap physics, color-coded contender accent pips, Reel 5 anticipation pulse, and glowing SVG gold payline beam + non-winner dimming.
  - `operator_drawer.rs`, `header.rs`, `state.rs`: Added **Event & Organization Branding** (live-editable Organization Name, Office Name, and Event Title) and **Add Awards / Recognitions** (add, inline edit, and delete any award including defaults; restorable via Factory Reset).
  - `main.rs`: Added `R` hotkey to reset the active award category (all awarded back to 0) when idle.
  - All 4 modes: Primary CTA button unified to `"Start"`.
  - `slot_matrix.rs` & `state.rs`: Renamed marquee/tab label to `"SLOT MATRIX"` / `"Slot Matrix"`.
  - `elimination_grid.rs`: Fixed off-by-one elimination timing so strictly 2 tiles remain lit during the Final 2 ping-pong showdown.
  - `derby.rs`: Replaced `#1/#2` badges with colorful inline SVG racing boat sprites + water wake, shuffled lane order so the winner isn't always in the top lane, and switched to pre-integrated monotonic `SmoothTrackProfile` curves for seamless forward-only 60fps racing.
