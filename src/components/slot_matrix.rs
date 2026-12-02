use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::engine::audio;
use crate::engine::selector::{build_draw_plan, generate_slot_matrix, Payline};
use crate::state::AppStore;

/// Distinct high-contrast contender accent colors so matching cells are instantly scannable from across the hall.
const CONTENDER_ACCENTS: &[&str] = &[
    "#0B3D91", // Royal Blue
    "#CE1126", // PESO Crimson
    "#D97706", // Deep Amber
    "#059669", // Emerald
    "#7C3AED", // Violet
    "#0284C7", // Sky Blue
    "#DB2777", // Rose
    "#0D9488", // Teal
    "#EA580C", // Burnt Orange
    "#4F46E5", // Indigo
];

/// Returns normalized (x1, y1, x2, y2) in 0..100 SVG viewBox coordinates for the winning payline laser beam.
fn payline_beam_coords(payline: Payline) -> (f64, f64, f64, f64) {
    match payline {
        Payline::Row(r) => {
            let y = 10.0 + (r.min(4) as f64) * 20.0;
            (6.0, y, 94.0, y)
        }
        Payline::MainDiag => (6.0, 8.0, 94.0, 92.0),
        Payline::AntiDiag => (6.0, 92.0, 94.0, 8.0),
    }
}

#[component]
pub fn SlotMatrix() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");

    // 5 rows x 5 cols grid of indices into `visible_stage_entries()`
    let grid_sig = RwSignal::new([[0_usize; 5]; 5]);
    let col_locked = RwSignal::new([false; 5]);
    let active_payline = RwSignal::new(Option::<Payline>::None);
    let payline_lit = RwSignal::new(false);
    let last_nonce = RwSignal::new(store.spin_nonce.get_untracked());

    // Initialize a varied visual matrix when category changes
    Effect::new(move |_| {
        let vis = store.visible_stage_entries();
        let len = vis.len().max(1);
        let mut init = [[0_usize; 5]; 5];
        for r in 0..5 {
            for c in 0..5 {
                init[r][c] = (r * 3 + c) % len;
            }
        }
        grid_sig.set(init);
        col_locked.set([false; 5]);
        active_payline.set(None);
        payline_lit.set(false);
    });

    // Spin & lock columns left-to-right (Col 0..4)
    Effect::new(move |_| {
        let nonce = store.spin_nonce.get();
        if nonce == last_nonce.get_untracked() {
            return;
        }
        last_nonce.set(nonce);

        let state = store.persisted.get_untracked();
        let cat = store.active_category_untracked();
        let visible = store.visible_stage_entries_untracked();
        if visible.is_empty() {
            return;
        }

        let hotkey = store.stealth_hotkey.get_untracked();
        let Some(plan) =
            build_draw_plan(&cat.entries, &visible, state.auto_eliminate, hotkey, 5100)
        else {
            return;
        };

        store.stealth_hotkey.set(None);
        store.is_spinning.set(true);
        col_locked.set([false; 5]);
        payline_lit.set(false);

        let mut rng = rand::thread_rng();
        let (payline, target_grid) = generate_slot_matrix(plan.winner_index, visible.len(), &mut rng);
        active_payline.set(Some(payline));

        let len = visible.len();
        let sound_enabled = state.sound_enabled;
        let winner_entry = plan.entry;

        let window = web_sys::window().expect("window");
        let start_ts = window.performance().map(|p| p.now()).unwrap_or(0.0);

        // Staggered column locks: Col 5 slows dramatically for peak crowd tension
        let stop_times = [1100.0_f64, 1950.0_f64, 2800.0_f64, 3700.0_f64, 5100.0_f64];
        let last_step_times = Rc::new(RefCell::new([0.0_f64; 5]));
        let locked_flags = Rc::new(RefCell::new([false; 5]));

        let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let raf_cb_clone = raf_cb.clone();

        *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |now_ms: f64| {
            let elapsed = (now_ms - start_ts).max(0.0);
            let mut cur_grid = grid_sig.get_untracked();
            let mut last_steps = last_step_times.borrow_mut();
            let mut locks = locked_flags.borrow_mut();

            for c in 0..5 {
                if locks[c] {
                    continue;
                }
                let stop_t = stop_times[c];
                if elapsed >= stop_t {
                    locks[c] = true;
                    for r in 0..5 {
                        cur_grid[r][c] = target_grid[r][c];
                    }
                    audio::play_slot_lock(sound_enabled, c);
                } else {
                    let progress = (elapsed / stop_t).clamp(0.0, 1.0);
                    let interval = 52.0 + progress.powi(3) * (if c == 4 { 320.0 } else { 155.0 });
                    if elapsed - last_steps[c] >= interval {
                        last_steps[c] = elapsed;
                        for r in 0..5 {
                            cur_grid[r][c] = (cur_grid[r][c] + 1) % len;
                        }
                        if c == 4 || (!locks[0] && c == 0) {
                            audio::play_tick(sound_enabled, (1.0 - progress) as f32);
                        }
                    }
                }
            }

            grid_sig.set(cur_grid);
            col_locked.set(*locks);

            if !locks.iter().all(|&l| l) {
                if let Some(win) = web_sys::window() {
                    if let Some(cb) = raf_cb_clone.borrow().as_ref() {
                        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                    }
                }
            } else {
                payline_lit.set(true);
                let winner_for_modal = winner_entry.clone();
                let timeout_cb = Closure::once_into_js(move || {
                    store.announce_winner(winner_for_modal);
                });
                if let Some(win) = web_sys::window() {
                    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                        timeout_cb.unchecked_ref(),
                        850,
                    );
                }
                let _ = raf_cb_clone.borrow_mut().take();
            }
        }) as Box<dyn FnMut(f64)>));

        if let Some(cb) = raf_cb.borrow().as_ref() {
            let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
        };
    });

    let remaining = move || store.remaining_real_count();

    view! {
        <div class="matrix-stage">
            <div
                class="matrix-cabinet"
                class:is-spinning=move || store.is_spinning.get()
                class:is-jackpot=move || payline_lit.get()
            >
                // Illuminated marquee bulbs across top bezel
                <div class="matrix-bulb-strip" aria-hidden="true">
                    {(0..18).map(|i| {
                        let delay = format!("{}ms", (i % 6) * 90);
                        view! {
                            <span class="matrix-bulb" style:animation-delay=delay></span>
                        }
                    }).collect_view()}
                </div>

                <div class="matrix-marquee">
                    <span class="matrix-title-glow">"★ SLOT MATRIX ★"</span>
                    <span
                        class="matrix-payline-pill"
                        class:is-lit=move || payline_lit.get()
                    >
                        {move || {
                            if payline_lit.get() {
                                active_payline.get().map(|p| p.label()).unwrap_or("JACKPOT LINE!")
                            } else if store.is_spinning.get() && col_locked.get()[3] && !col_locked.get()[4] {
                                "FINAL REEL ANTICIPATION..."
                            } else {
                                "5 ROWS + 2 DIAGONALS"
                            }
                        }}
                    </span>
                </div>

                // Reel column headers aligned with the 5 vertical drums
                <div class="matrix-frame-layout">
                    <div class="matrix-rail-spacer" aria-hidden="true"></div>
                    <div class="matrix-col-headers">
                        {(0..5).map(|c| {
                            let is_final_tease = move || {
                                c == 4 && store.is_spinning.get() && col_locked.get()[3] && !col_locked.get()[4]
                            };
                            view! {
                                <div
                                    class="matrix-col-badge"
                                    class:locked=move || col_locked.get()[c]
                                    class:final-tease=is_final_tease
                                >
                                    {move || if col_locked.get()[c] {
                                        format!("REEL {} ✓", c + 1)
                                    } else {
                                        format!("REEL {}", c + 1)
                                    }}
                                </div>
                            }
                        }).collect_view()}
                    </div>
                    <div class="matrix-rail-spacer" aria-hidden="true"></div>
                </div>

                // Main Reel Window flanked by Left/Right Payline Rails
                <div class="matrix-frame-layout">
                    // Left Payline Rail (↘, R1..R5, ↗)
                    <div class="matrix-payline-rail" aria-hidden="true">
                        <span
                            class="payline-node diag"
                            class:active=move || payline_lit.get() && active_payline.get() == Some(Payline::MainDiag)
                            title="Main Diagonal"
                        >"↘"</span>
                        {(0..5).map(|r| {
                            view! {
                                <span
                                    class="payline-node"
                                    class:active=move || payline_lit.get() && active_payline.get() == Some(Payline::Row(r))
                                >{format!("R{}", r + 1)}</span>
                            }
                        }).collect_view()}
                        <span
                            class="payline-node diag"
                            class:active=move || payline_lit.get() && active_payline.get() == Some(Payline::AntiDiag)
                            title="Anti-Diagonal"
                        >"↗"</span>
                    </div>

                    // 5 Vertical Recessed Reel Drums + Winning Gold Laser Beam SVG Overlay
                    <div class="matrix-reels-viewport">
                        <div class="matrix-reels-5col">
                            {(0..5).map(|c| {
                                let is_col_spinning = move || store.is_spinning.get() && !col_locked.get()[c];
                                let is_col_locked = move || col_locked.get()[c];
                                let is_final_tease = move || {
                                    c == 4 && store.is_spinning.get() && col_locked.get()[3] && !col_locked.get()[4]
                                };

                                view! {
                                    <div
                                        class="matrix-reel-drum"
                                        class:spinning=is_col_spinning
                                        class:locked=is_col_locked
                                        class:final-tease=is_final_tease
                                    >
                                        {(0..5).map(move |r| {
                                            let is_winning_cell = move || {
                                                payline_lit.get()
                                                    && active_payline.get().map(|p| p.contains(r, c)).unwrap_or(false)
                                            };
                                            let is_dimmed_cell = move || {
                                                payline_lit.get()
                                                    && !active_payline.get().map(|p| p.contains(r, c)).unwrap_or(false)
                                            };
                                            let accent_color = move || {
                                                let vis = store.visible_stage_entries();
                                                if vis.is_empty() {
                                                    return CONTENDER_ACCENTS[0];
                                                }
                                                let idx = grid_sig.get()[r][c] % vis.len();
                                                CONTENDER_ACCENTS[idx % CONTENDER_ACCENTS.len()]
                                            };

                                            view! {
                                                <div
                                                    class="matrix-cell"
                                                    class:spinning=is_col_spinning
                                                    class:col-locked=is_col_locked
                                                    class:payline-win=is_winning_cell
                                                    class:payline-dim=is_dimmed_cell
                                                    style:--cell-accent=accent_color
                                                >
                                                    <span class="matrix-cell-pip" aria-hidden="true"></span>
                                                    <span class="matrix-cell-name">
                                                        {move || {
                                                            let vis = store.visible_stage_entries();
                                                            if vis.is_empty() {
                                                                return "—".to_string();
                                                            }
                                                            let idx = grid_sig.get()[r][c] % vis.len();
                                                            vis[idx].name.clone()
                                                        }}
                                                    </span>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }
                            }).collect_view()}
                        </div>

                        // Glowing Gold Payline Laser Overlay when 5-in-a-row locks
                        {move || {
                            if payline_lit.get() {
                                if let Some(pl) = active_payline.get() {
                                    let (x1, y1, x2, y2) = payline_beam_coords(pl);
                                    return view! {
                                        <svg
                                            class="matrix-payline-beam"
                                            viewBox="0 0 100 100"
                                            preserveAspectRatio="none"
                                            aria-hidden="true"
                                        >
                                            <line
                                                x1=x1 y1=y1 x2=x2 y2=y2
                                                class="beam-glow"
                                            />
                                            <line
                                                x1=x1 y1=y1 x2=x2 y2=y2
                                                class="beam-core"
                                            />
                                        </svg>
                                    }.into_any();
                                }
                            }
                            ().into_any()
                        }}
                    </div>

                    // Right Payline Rail (mirror)
                    <div class="matrix-payline-rail" aria-hidden="true">
                        <span
                            class="payline-node diag"
                            class:active=move || payline_lit.get() && active_payline.get() == Some(Payline::AntiDiag)
                        >"↗"</span>
                        {(0..5).map(|r| {
                            view! {
                                <span
                                    class="payline-node"
                                    class:active=move || payline_lit.get() && active_payline.get() == Some(Payline::Row(r))
                                >{format!("R{}", r + 1)}</span>
                            }
                        }).collect_view()}
                        <span
                            class="payline-node diag"
                            class:active=move || payline_lit.get() && active_payline.get() == Some(Payline::MainDiag)
                        >"↘"</span>
                    </div>
                </div>
            </div>

            <div class="stage-action-bar">
                <button
                    type="button"
                    class="btn-spin-primary"
                    prop:disabled=move || store.is_spinning.get() || remaining() == 0
                    on:click=move |_| store.trigger_spin()
                >
                    {move || {
                        if store.is_spinning.get() {
                            "Spinning..."
                        } else if remaining() == 0 {
                            "All Awardees Revealed"
                        } else {
                            "Start"
                        }
                    }}
                </button>

                {move || {
                    if remaining() == 0 {
                        view! {
                            <button
                                type="button"
                                class="btn-secondary-stage"
                                on:click=move |_| store.reset_active_category_revealed()
                            >
                                "Reset Category"
                            </button>
                        }.into_any()
                    } else {
                        ().into_any()
                    }
                }}
            </div>
        </div>
    }
}
