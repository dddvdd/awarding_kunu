use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use rand::seq::SliceRandom;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::engine::audio;
use crate::engine::selector::build_draw_plan;
use crate::state::AppStore;

#[component]
pub fn EliminationGrid() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");

    let eliminated_sig = RwSignal::new(Vec::<bool>::new());
    let spotlight_idx_sig = RwSignal::new(Option::<usize>::None);
    let final_two_sig = RwSignal::new(false);
    let locked_winner_sig = RwSignal::new(Option::<usize>::None);
    let last_nonce = RwSignal::new(store.spin_nonce.get_untracked());

    // Reset tile states whenever category/visible entries change
    Effect::new(move |_| {
        let len = store.visible_stage_entries().len();
        eliminated_sig.set(vec![false; len]);
        spotlight_idx_sig.set(None);
        final_two_sig.set(false);
        locked_winner_sig.set(None);
    });

    // Trigger spotlight hop & elimination sequence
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
            build_draw_plan(&cat.entries, &visible, state.auto_eliminate, hotkey, 6500)
        else {
            return;
        };

        store.stealth_hotkey.set(None);
        store.is_spinning.set(true);
        let len = visible.len();
        eliminated_sig.set(vec![false; len]);
        final_two_sig.set(false);
        locked_winner_sig.set(None);

        let winner_idx = plan.winner_index;
        let sound_enabled = state.sound_enabled;
        let winner_entry = plan.entry;

        // Build elimination order: all non-winners except the final near-miss runner-up
        let mut non_winners: Vec<usize> = (0..len).filter(|&i| i != winner_idx).collect();
        let mut rng = rand::thread_rng();
        non_winners.shuffle(&mut rng);

        let runner_up = plan
            .near_miss_indices
            .first()
            .copied()
            .filter(|&i| i != winner_idx)
            .or_else(|| non_winners.last().copied());

        let elim_order: Vec<usize> = non_winners
            .into_iter()
            .filter(|&i| Some(i) != runner_up)
            .collect();

        let window = web_sys::window().expect("window");
        let start_ts = window.performance().map(|p| p.now()).unwrap_or(0.0);

        let elim_step_ms = 500.0_f64;
        let elim_phase_ms = ((elim_order.len() + 1) as f64 * elim_step_ms).max(1100.0);
        let ping_pong_ms = if runner_up.is_some() { 3000.0 } else { 900.0 };
        let total_ms = elim_phase_ms + ping_pong_ms;

        let last_hop_ms = Rc::new(RefCell::new(0.0_f64));
        let elim_cursor = Rc::new(RefCell::new(0_usize));
        let hop_cursor = Rc::new(RefCell::new(0_usize));
        let ping_toggle = Rc::new(RefCell::new(false));

        let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let raf_cb_clone = raf_cb.clone();

        *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |now_ms: f64| {
            let elapsed = (now_ms - start_ts).max(0.0);
            let mut elims = eliminated_sig.get_untracked();

            if elapsed < elim_phase_ms {
                // Phase 1: Spotlight hops rapidly across remaining tiles, shattering one every 500ms
                let mut cur_elim = elim_cursor.borrow_mut();
                let target_elim_count =
                    ((elapsed / elim_step_ms).floor() as usize).min(elim_order.len());
                while *cur_elim < target_elim_count {
                    let idx_to_drop = elim_order[*cur_elim];
                    if idx_to_drop < elims.len() {
                        elims[idx_to_drop] = true;
                    }
                    spotlight_idx_sig.set(Some(idx_to_drop));
                    audio::play_thud(sound_enabled);
                    *cur_elim += 1;
                }
                eliminated_sig.set(elims.clone());

                let mut prev_hop = last_hop_ms.borrow_mut();
                if elapsed - *prev_hop >= 95.0 {
                    *prev_hop = elapsed;
                    let active_indices: Vec<usize> =
                        (0..len).filter(|&i| !elims.get(i).copied().unwrap_or(false)).collect();
                    if !active_indices.is_empty() {
                        let mut hc = hop_cursor.borrow_mut();
                        let picked = active_indices[*hc % active_indices.len()];
                        *hc += 1;
                        spotlight_idx_sig.set(Some(picked));
                        audio::play_tick(sound_enabled, 0.7);
                    }
                }
            } else if elapsed < total_ms {
                // Guarantee EVERY tile in elim_order is eliminated so strictly 2 tiles remain lit
                let mut cur_elim = elim_cursor.borrow_mut();
                if *cur_elim < elim_order.len() {
                    while *cur_elim < elim_order.len() {
                        let idx_to_drop = elim_order[*cur_elim];
                        if idx_to_drop < elims.len() {
                            elims[idx_to_drop] = true;
                        }
                        *cur_elim += 1;
                    }
                    eliminated_sig.set(elims.clone());
                    audio::play_thud(sound_enabled);
                }

                // Phase 2: Final 2 ping-pong tension for 3 seconds!
                final_two_sig.set(true);
                let mut prev_hop = last_hop_ms.borrow_mut();
                let ping_progress = ((elapsed - elim_phase_ms) / ping_pong_ms).clamp(0.0, 1.0);
                let ping_interval = 110.0 + ping_progress * 170.0;
                if elapsed - *prev_hop >= ping_interval {
                    *prev_hop = elapsed;
                    let mut pt = ping_toggle.borrow_mut();
                    *pt = !*pt;
                    let spot = if *pt {
                        winner_idx
                    } else {
                        runner_up.unwrap_or(winner_idx)
                    };
                    spotlight_idx_sig.set(Some(spot));
                    audio::play_tick(sound_enabled, 0.95);
                }
            } else {
                // Lock onto the winner!
                if let Some(ru) = runner_up {
                    if ru < elims.len() {
                        elims[ru] = true;
                        eliminated_sig.set(elims);
                    }
                }
                spotlight_idx_sig.set(Some(winner_idx));
                locked_winner_sig.set(Some(winner_idx));
                audio::play_slot_lock(sound_enabled, 4);

                let winner_for_modal = winner_entry.clone();
                let timeout_cb = Closure::once_into_js(move || {
                    store.announce_winner(winner_for_modal);
                });
                if let Some(win) = web_sys::window() {
                    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                        timeout_cb.unchecked_ref(),
                        550,
                    );
                }
                let _ = raf_cb_clone.borrow_mut().take();
                return;
            }

            if let Some(win) = web_sys::window() {
                if let Some(cb) = raf_cb_clone.borrow().as_ref() {
                    let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                }
            }
        }) as Box<dyn FnMut(f64)>));

        if let Some(cb) = raf_cb.borrow().as_ref() {
            let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
        };
    });

    let remaining = move || store.remaining_real_count();

    view! {
        <div class="elim-stage">
            <div class="elim-banner">
                {move || {
                    if locked_winner_sig.get().is_some() {
                        "SPOTLIGHT LOCKED — WINNER SELECTED!"
                    } else if final_two_sig.get() {
                        "FINAL TWO — SPOTLIGHT SHOWDOWN!"
                    } else if store.is_spinning.get() {
                        "ELIMINATION IN PROGRESS..."
                    } else {
                        "ELIMINATION SPOTLIGHT GRID — PRESS SPACE TO BEGIN"
                    }
                }}
            </div>

            <div class="elim-tiles-grid">
                {move || {
                    let vis = store.visible_stage_entries();
                    vis.into_iter().enumerate().map(|(idx, entry)| {
                        let is_eliminated = move || {
                            eliminated_sig.get().get(idx).copied().unwrap_or(false)
                        };
                        let is_spotlight = move || spotlight_idx_sig.get() == Some(idx);
                        let is_winner_lock = move || locked_winner_sig.get() == Some(idx);

                        view! {
                            <div
                                class="elim-tile"
                                class:is-eliminated=is_eliminated
                                class:is-spotlight=is_spotlight
                                class:is-winner-lock=is_winner_lock
                            >
                                <div class="elim-tile-name">{entry.name}</div>
                                {if !entry.subtitle.is_empty() {
                                    view! { <div class="elim-tile-sub">{entry.subtitle}</div> }.into_any()
                                } else {
                                    ().into_any()
                                }}
                            </div>
                        }
                    }).collect_view()
                }}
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
                            "Eliminating..."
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

