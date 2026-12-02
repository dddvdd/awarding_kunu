use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::engine::audio;
use crate::engine::selector::{build_draw_plan, simultaneous_tied_winners};
use crate::state::AppStore;

/// Pre-integrated smooth, strictly forward-moving progress profile sampled at `STEPS + 1` points.
/// Guarantees pos(0) == 0.0, pos(1) == target_finish, and continuous positive velocity (zero jumps).
const PROFILE_STEPS: usize = 240;

#[derive(Clone, Debug)]
struct SmoothTrackProfile {
    samples: Vec<f64>,
}

impl SmoothTrackProfile {
    fn build<R: Rng + ?Sized>(
        is_winner: bool,
        is_near_miss: bool,
        target_finish: f64,
        rng: &mut R,
    ) -> Self {
        let phase1 = rng.gen_range(0.0..std::f64::consts::TAU);
        let phase2 = rng.gen_range(0.0..std::f64::consts::TAU);
        let burst_center_a = rng.gen_range(0.18..0.38);
        let burst_center_b = rng.gen_range(0.48..0.72);
        let burst_amp_a = if is_winner {
            rng.gen_range(0.10..0.28)
        } else if is_near_miss {
            rng.gen_range(0.42..0.68)
        } else {
            rng.gen_range(0.20..0.55)
        };
        let burst_amp_b = if is_winner {
            rng.gen_range(0.25..0.45)
        } else if is_near_miss {
            rng.gen_range(0.35..0.55)
        } else {
            rng.gen_range(0.15..0.42)
        };

        let mut cumulative = Vec::with_capacity(PROFILE_STEPS + 1);
        cumulative.push(0.0_f64);
        let mut acc = 0.0_f64;

        for step in 1..=PROFILE_STEPS {
            let u = (step as f64 - 0.5) / PROFILE_STEPS as f64;

            // Smooth start ramp from 0.25 -> 1.0 over first 8% so boats launch naturally
            let launch = 0.25 + 0.75 * (u / 0.08).min(1.0);

            // Smooth Gaussian bursts for organic lead swaps
            let g_a = (-(u - burst_center_a).powi(2) / 0.018).exp() * burst_amp_a;
            let g_b = (-(u - burst_center_b).powi(2) / 0.022).exp() * burst_amp_b;
            let ripple = 0.10 * (u * std::f64::consts::TAU * 2.0 + phase1).sin()
                + 0.06 * (u * std::f64::consts::TAU * 3.5 + phase2).cos();

            // Final stretch: winner gets a smooth late turbo surge; decoys gently tire
            let finish_factor = if is_winner {
                let late_surge = (-(u - 0.92).powi(2) / 0.016).exp() * 0.95;
                1.0 + late_surge
            } else {
                let fade = if u > 0.76 {
                    1.0 - 0.34 * ((u - 0.76) / 0.24)
                } else {
                    1.0
                };
                fade
            };

            let speed = (launch * (0.85 + g_a + g_b + ripple) * finish_factor).max(0.18);
            acc += speed;
            cumulative.push(acc);
        }

        let total = acc.max(1e-6);
        let samples = cumulative
            .into_iter()
            .map(|v| (v / total) * target_finish)
            .collect();

        Self { samples }
    }

    fn eval(&self, t: f64) -> f64 {
        let clamped = t.clamp(0.0, 1.0);
        let scaled = clamped * PROFILE_STEPS as f64;
        let idx = (scaled.floor() as usize).min(PROFILE_STEPS - 1);
        let frac = scaled - idx as f64;
        let a = self.samples[idx];
        let b = self.samples[idx + 1];
        a + (b - a) * frac
    }
}

const BOAT_PALETTE: &[(&str, &str)] = &[
    ("#F4C430", "#0B3D91"), // Cagayan Gold + Royal Blue
    ("#CE1126", "#FFE07A"), // PESO Crimson + Gold
    ("#22C55E", "#064E3B"), // Emerald
    ("#38BDF8", "#0C4A6E"), // River Sky
    ("#FB923C", "#7C2D12"), // Sunset Orange
    ("#A855F7", "#3B0764"), // Royal Violet
    ("#EC4899", "#831843"), // Coral Pink
    ("#14B8A6", "#134E4A"), // Teal
];

fn boat_sprite_svg(hull: &str, sail: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 28" class="derby-boat-svg" aria-hidden="true">
  <path d="M4 17 Q14 25 44 24 L59 16 L48 14 L8 14 Z" fill="{hull}" stroke="#FFFFFF" stroke-width="1.6" stroke-linejoin="round"/>
  <path d="M26 14 L26 3 L44 12 Z" fill="{sail}" stroke="#FFFFFF" stroke-width="1.2" stroke-linejoin="round"/>
  <path d="M24 14 L24 5 L13 13 Z" fill="#FFFFFF" opacity="0.92"/>
  <circle cx="48" cy="17.5" r="2" fill="#FFFFFF"/>
  <path d="M1 22 Q6 19 11 22 T21 22" fill="none" stroke="rgba(255,255,255,0.75)" stroke-width="1.6" stroke-linecap="round"/>
</svg>"##
    )
}

#[component]
pub fn RiverDerby() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");

    // Shuffled permutation of `0..visible.len()` so the winner is NEVER always stuck in the top lane
    let lane_order_sig = RwSignal::new(Vec::<usize>::new());
    let positions_sig = RwSignal::new(Vec::<f64>::new());
    let photo_finish_sig = RwSignal::new(false);
    let awaiting_reveal_sig = RwSignal::new(false);
    let leaders_sig = RwSignal::new(Vec::<usize>::new());
    let last_nonce = RwSignal::new(store.spin_nonce.get_untracked());

    // Shuffle lane order and reset racers to starting gate whenever category/visible entries change
    Effect::new(move |_| {
        let len = store.visible_stage_entries().len();
        let mut order: Vec<usize> = (0..len).collect();
        let mut rng = rand::thread_rng();
        order.shuffle(&mut rng);
        lane_order_sig.set(order);
        positions_sig.set(vec![0.0_f64; len]);
        photo_finish_sig.set(false);
        awaiting_reveal_sig.set(false);
        leaders_sig.set(Vec::new());
    });

    // Trigger race on spin_nonce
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
            build_draw_plan(&cat.entries, &visible, state.auto_eliminate, hotkey, 6200)
        else {
            return;
        };

        // Check for simultaneous multi-winner scenario (2+ winners tied at lowest queue_order, e.g. 1)
        let tied = simultaneous_tied_winners(&visible, state.auto_eliminate, hotkey);
        let is_multi_finish = tied.len() >= 2;
        let winner_indices: Vec<usize> = if is_multi_finish {
            tied.iter().map(|(i, _)| *i).collect()
        } else {
            vec![plan.winner_index]
        };
        let winner_entries = if is_multi_finish {
            tied.into_iter().map(|(_, e)| e).collect()
        } else {
            vec![plan.entry]
        };

        store.stealth_hotkey.set(None);
        store.is_spinning.set(true);
        photo_finish_sig.set(false);
        awaiting_reveal_sig.set(false);
        audio::play_horn(state.sound_enabled);

        let len = visible.len();
        let mut rng = rand::thread_rng();

        // Fresh randomized lane positions for every race so any lane can win
        let mut order: Vec<usize> = (0..len).collect();
        order.shuffle(&mut rng);
        lane_order_sig.set(order);
        positions_sig.set(vec![0.0_f64; len]);

        let near_misses = plan.near_miss_indices;
        let duration_ms = plan.duration_ms as f64;
        let sound_enabled = state.sound_enabled;

        let profiles: Vec<SmoothTrackProfile> = (0..len)
            .map(|i| {
                let is_winner = winner_indices.contains(&i);
                let is_near = !is_winner && near_misses.contains(&i);
                let target_finish = if is_winner {
                    1.0
                } else if is_near {
                    rng.gen_range(0.945..0.975)
                } else {
                    rng.gen_range(0.84..0.935)
                };
                SmoothTrackProfile::build(is_winner, is_near, target_finish, &mut rng)
            })
            .collect();

        let window = web_sys::window().expect("window");
        let start_ts = window.performance().map(|p| p.now()).unwrap_or(0.0);
        let last_tick_ms = Rc::new(RefCell::new(0.0_f64));

        let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let raf_cb_clone = raf_cb.clone();

        *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |now_ms: f64| {
            let elapsed = (now_ms - start_ts).max(0.0);
            let raw_t = (elapsed / duration_ms).clamp(0.0, 1.0);

            let is_photo = raw_t >= 0.80;
            photo_finish_sig.set(is_photo);

            let mut cur_pos = Vec::with_capacity(len);
            let mut best_val = -1.0_f64;

            for prof in &profiles {
                let p = prof.eval(raw_t);
                if p > best_val {
                    best_val = p;
                }
                cur_pos.push(p);
            }

            let cur_leaders: Vec<usize> = cur_pos
                .iter()
                .enumerate()
                .filter(|(_, &p)| (best_val - p).abs() < 0.006)
                .map(|(i, _)| i)
                .collect();

            positions_sig.set(cur_pos);
            leaders_sig.set(cur_leaders);

            let mut prev_t = last_tick_ms.borrow_mut();
            let tick_gap = if is_photo { 210.0 } else { 150.0 };
            if elapsed - *prev_t >= tick_gap && raw_t < 0.98 {
                *prev_t = elapsed;
                audio::play_tick(sound_enabled, if is_photo { 0.9 } else { 0.45 });
            }

            if raw_t < 1.0 {
                if let Some(win) = web_sys::window() {
                    if let Some(cb) = raf_cb_clone.borrow().as_ref() {
                        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                    }
                }
            } else {
                leaders_sig.set(winner_indices.clone());
                let reveal_delay_ms = if is_multi_finish {
                    awaiting_reveal_sig.set(true);
                    audio::play_slot_lock(sound_enabled, 4);
                    3000
                } else {
                    450
                };
                let winners_for_modal = winner_entries.clone();
                let timeout_cb = Closure::once_into_js(move || {
                    awaiting_reveal_sig.set(false);
                    store.announce_winners(winners_for_modal);
                });
                if let Some(win) = web_sys::window() {
                    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                        timeout_cb.unchecked_ref(),
                        reveal_delay_ms,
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
        <div class="derby-stage">
            <div class="derby-track" class:photo-finish=move || photo_finish_sig.get()>
                <div class="derby-header-bar">
                    <span>"CAGAYAN RIVER DERBY — REGATTA SPRINT"</span>
                    <span class="derby-status-pill">
                        {move || {
                            if awaiting_reveal_sig.get() {
                                "WINNERS CROSSED! ANNOUNCING IN 3s..."
                            } else if photo_finish_sig.get() {
                                "PHOTO FINISH SURGE!"
                            } else if store.is_spinning.get() {
                                "RACING..."
                            } else {
                                "FINISH LINE →"
                            }
                        }}
                    </span>
                </div>

                <div class="derby-lanes">
                    <div class="derby-finish-line" aria-hidden="true"></div>
                    {move || {
                        let vis = store.visible_stage_entries();
                        let order = lane_order_sig.get();
                        let ordered_indices: Vec<usize> = if order.len() == vis.len() {
                            order
                        } else {
                            (0..vis.len()).collect()
                        };

                        ordered_indices.into_iter().enumerate().map(|(lane_pos, entry_idx)| {
                            let entry = vis[entry_idx].clone();
                            let (hull, sail) = BOAT_PALETTE[lane_pos % BOAT_PALETTE.len()];
                            let sprite_html = boat_sprite_svg(hull, sail);
                            let is_leader = move || leaders_sig.get().contains(&entry_idx);
                            let left_pct = move || {
                                let p = positions_sig.get().get(entry_idx).copied().unwrap_or(0.0);
                                format!("{:.3}%", p * 84.0)
                            };
                            view! {
                                <div class="derby-lane" class:is-leading=is_leader>
                                    <div class="derby-lane-label">{entry.name}</div>
                                    <div class="derby-racer-track">
                                        <div
                                            class="derby-racer-token"
                                            class:is-racing=move || store.is_spinning.get() && !awaiting_reveal_sig.get()
                                            style:left=left_pct
                                        >
                                            <span class="derby-wake" aria-hidden="true"></span>
                                            <span class="derby-boat-sprite" inner_html=sprite_html></span>
                                        </div>
                                    </div>
                                </div>
                            }
                        }).collect_view()
                    }}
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
                            "Derby in Progress..."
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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn derby_profile_is_continuous_and_strictly_forward() {
        let mut rng = StdRng::seed_from_u64(123);
        let winner = SmoothTrackProfile::build(true, false, 1.0, &mut rng);
        let near = SmoothTrackProfile::build(false, true, 0.96, &mut rng);

        assert!((winner.eval(0.0) - 0.0).abs() < 1e-9);
        assert!((winner.eval(1.0) - 1.0).abs() < 1e-6);
        assert!((near.eval(0.0) - 0.0).abs() < 1e-9);
        assert!((near.eval(1.0) - 0.96).abs() < 1e-6);

        let mut prev_w = -1.0;
        let mut prev_n = -1.0;
        for i in 0..=100 {
            let t = i as f64 / 100.0;
            let w = winner.eval(t);
            let n = near.eval(t);
            assert!(w > prev_w, "winner moved backwards at t={t}");
            assert!(n > prev_n, "near-miss moved backwards at t={t}");
            prev_w = w;
            prev_n = n;
        }
    }
}
