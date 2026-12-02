# AGENTS.md — PESO Cagayan Awarding Reveal (Rust/WASM)

## Core Directives
1. **Pure Rust + WASM Offline-First:** Build exclusively with Rust (`leptos` CSR + `web-sys` + `trunk`). Do NOT introduce Node.js, npm, Tailwind CLI, or external CDN links (fonts, audio, images must be self-contained/inline so the compiled `dist/index.html` and standalone HTML run 100% offline on venue laptops).
2. **Session Memory Protocol:** Read and update `.second brain/STATE.md` and `.second brain/session-log.md` at the start and end of every milestone. Log completed modules, data verification against the 14 PESO Cagayan award categories, and build checks.
3. **Deterministic Suspense Engine:** All 4 reveal components (`roulette.rs`, `slot_matrix.rs`, `derby.rs`, `elimination_grid.rs`) MUST consume `DrawPlan` from `src/engine/selector.rs`. Never use unseeded randomness to pick the final winner; the final winner is strictly governed by the Stealth Pre-Set Queue / Hotkey Override (`1`–`9`, `0`), falling back to random selection only when no override is set.
4. **5×5 Slot Payline Integrity:** In `slot_matrix.rs`, when generating the 5×5 grid for a spin, randomly select 1 of the 7 valid paylines (Row 0–4, Main Diagonal TL→BR, or Anti-Diagonal BL→TR), place the `winner` in all 5 coordinates of that line, and fill the remaining 20 cells with non-winning contenders such that no unintended 5-in-a-row line is formed.
5. **Stage Accessibility & Hotkeys:**
   - `Spacebar`: Trigger draw/spin (when modal is closed and operator drawer is closed).
   - `Enter` / `Escape`: Close the celebratory winner modal and mark winner as revealed.
   - `1`–`9`, `0`: Silently pre-select contender index `0`–`9` for the next spin (zero visual toast/indicator on stage).
   - `Ctrl + Shift + O`: Toggle the hidden Operator Control Drawer (for pasting custom lists, CSV roster import, ordering pre-set winners, toggling decoy padding, and resetting categories).
