use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;

use leptos::prelude::*;
use rand::Rng;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::data::awards::AwardeeEntry;
use crate::engine::audio;
use crate::engine::selector::{
    build_draw_plan, compute_wheel_target_angle, ease_out_quart, pick_suspense_offset,
    slice_at_pointer,
};
use crate::state::AppStore;

const SLICE_PALETTE: &[(&str, &str)] = &[
    ("#0B3D91", "#FFFFFF"), // Royal Blue
    ("#F4C430", "#06255C"), // Cagayan Gold
    ("#CE1126", "#FFFFFF"), // PESO Crimson
    ("#FFFFFF", "#0B3D91"), // Clean White
    ("#1B56B8", "#FFE07A"), // Bright Royal Blue
    ("#EAB308", "#04173A"), // Deep Gold
];

#[component]
pub fn RouletteWheel() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let rotation_sig = RwSignal::new(0.0_f64);
    let pointer_kick_sig = RwSignal::new(0.0_f64);
    let last_nonce = RwSignal::new(store.spin_nonce.get_untracked());

    // Redraw whenever visible entries, rotation, or pointer kick change
    Effect::new(move |_| {
        let entries = store.visible_stage_entries();
        let rot = rotation_sig.get();
        let kick = pointer_kick_sig.get();
        if let Some(canvas) = canvas_ref.get() {
            draw_wheel(&canvas, &entries, rot, kick);
        }
    });

    // React to spin_nonce increments (Spacebar or primary CTA or canvas click)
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
            build_draw_plan(&cat.entries, &visible, state.auto_eliminate, hotkey, 5600)
        else {
            return;
        };
        store.stealth_hotkey.set(None);
        store.is_spinning.set(true);

        let start_rot = rotation_sig.get_untracked();
        let mut rng = rand::thread_rng();
        let full_turns: u32 = rng.gen_range(5..=8);
        let suspense_u = pick_suspense_offset(&mut rng);
        let target_rot = compute_wheel_target_angle(
            start_rot,
            plan.winner_index,
            visible.len(),
            full_turns,
            suspense_u,
        );

        let duration_ms = plan.duration_ms as f64;
        let sound_enabled = state.sound_enabled;
        let winner_entry = plan.entry;
        let slice_count = visible.len();

        let window = web_sys::window().expect("window");
        let start_ts = window
            .performance()
            .map(|p| p.now())
            .unwrap_or(0.0);

        let last_slice = Rc::new(RefCell::new(slice_at_pointer(start_rot, slice_count)));
        let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let raf_cb_clone = raf_cb.clone();

        *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |now_ms: f64| {
            let elapsed = (now_ms - start_ts).max(0.0);
            let progress = (elapsed / duration_ms).min(1.0);
            let eased = ease_out_quart(progress);
            let cur_rot = start_rot + (target_rot - start_rot) * eased;

            let cur_slice = slice_at_pointer(cur_rot, slice_count);
            let mut prev_s = last_slice.borrow_mut();
            let speed_norm = (1.0 - progress).powi(3) as f32;
            if cur_slice != *prev_s {
                *prev_s = cur_slice;
                audio::play_tick(sound_enabled, speed_norm);
                pointer_kick_sig.set(0.42_f64.min(0.16 + speed_norm as f64 * 0.35));
            } else {
                let decayed = pointer_kick_sig.get_untracked() * 0.82;
                pointer_kick_sig.set(if decayed < 0.01 { 0.0 } else { decayed });
            }
            rotation_sig.set(cur_rot);

            if progress < 1.0 {
                if let Some(win) = web_sys::window() {
                    if let Some(cb) = raf_cb_clone.borrow().as_ref() {
                        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                    }
                }
            } else {
                pointer_kick_sig.set(0.0);
                rotation_sig.set(target_rot);
                // 400ms suspense pause before celebratory winner modal
                let winner_for_modal = winner_entry.clone();
                let timeout_cb = Closure::once_into_js(move || {
                    store.announce_winner(winner_for_modal);
                });
                if let Some(win) = web_sys::window() {
                    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                        timeout_cb.unchecked_ref(),
                        400,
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
        <div class="roulette-stage">
            <div class="roulette-canvas-wrap">
                <canvas
                    node_ref=canvas_ref
                    class="roulette-canvas"
                    width="640"
                    height="640"
                    aria-label="PESO Cagayan Awarding Roulette Wheel"
                    on:click=move |_| store.trigger_spin()
                />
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

fn draw_wheel(
    canvas: &HtmlCanvasElement,
    entries: &[AwardeeEntry],
    rotation: f64,
    pointer_kick: f64,
) {
    let dpr = web_sys::window()
        .map(|w| w.device_pixel_ratio().clamp(1.0, 2.5))
        .unwrap_or(1.0);
    let logical_size = 540.0_f64;
    let pixel_size = (logical_size * dpr) as u32;
    if canvas.width() != pixel_size || canvas.height() != pixel_size {
        canvas.set_width(pixel_size);
        canvas.set_height(pixel_size);
    }

    let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };

    ctx.save();
    let _ = ctx.scale(dpr, dpr);
    ctx.clear_rect(0.0, 0.0, logical_size, logical_size);

    let cx = logical_size / 2.0;
    let cy = logical_size / 2.0 + 10.0;
    let outer_r = 240.0;
    let wheel_r = 224.0;

    // Outer royal navy + gold bevel ring
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, outer_r + 6.0, 0.0, TAU);
    ctx.set_fill_style_str("#06255C");
    ctx.fill();

    ctx.begin_path();
    let _ = ctx.arc(cx, cy, outer_r, 0.0, TAU);
    ctx.set_fill_style_str("#F4C430");
    ctx.fill();

    let count = entries.len().max(1);
    let slice_arc = TAU / count as f64;

    for (i, entry) in entries.iter().enumerate() {
        let start_a = rotation + (i as f64) * slice_arc;
        let end_a = start_a + slice_arc;
        let (bg, fg) = SLICE_PALETTE[i % SLICE_PALETTE.len()];

        ctx.begin_path();
        ctx.move_to(cx, cy);
        let _ = ctx.arc(cx, cy, wheel_r, start_a, end_a);
        ctx.close_path();
        ctx.set_fill_style_str(bg);
        ctx.fill();

        ctx.set_stroke_style_str("#F4C430");
        ctx.set_line_width(2.0);
        ctx.stroke();

        // Draw readable label along the radial center of each slice
        ctx.save();
        ctx.translate(cx, cy).ok();
        ctx.rotate(start_a + slice_arc / 2.0).ok();
        ctx.set_text_align("right");
        ctx.set_text_baseline("middle");
        ctx.set_fill_style_str(fg);

        let font_px = if count <= 4 {
            16
        } else if count <= 7 {
            14
        } else if count <= 10 {
            12
        } else {
            11
        };
        ctx.set_font(&format!("800 {font_px}px 'Segoe UI', system-ui, sans-serif"));

        let label = truncate_label(&entry.name, if count <= 5 { 24 } else { 20 });
        let _ = ctx.fill_text(&label, wheel_r - 18.0, 0.0);
        ctx.restore();
    }

    // Metallic gold pins along every slice boundary
    for i in 0..count {
        let angle = rotation + (i as f64) * slice_arc;
        let px = cx + (wheel_r + 7.5) * angle.cos();
        let py = cy + (wheel_r + 7.5) * angle.sin();
        ctx.begin_path();
        let _ = ctx.arc(px, py, 4.5, 0.0, TAU);
        ctx.set_fill_style_str("#FFFBEB");
        ctx.fill();
        ctx.set_stroke_style_str("#92400E");
        ctx.set_line_width(1.5);
        ctx.stroke();
    }

    // Center royal hub
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 42.0, 0.0, TAU);
    ctx.set_fill_style_str("#06255C");
    ctx.fill();
    ctx.set_stroke_style_str("#F4C430");
    ctx.set_line_width(5.0);
    ctx.stroke();

    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 31.0, 0.0, TAU);
    ctx.set_fill_style_str("#CE1126");
    ctx.fill();

    ctx.set_fill_style_str("#FFE07A");
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    ctx.set_font("900 14px 'Segoe UI', system-ui, sans-serif");
    let _ = ctx.fill_text("PESO", cx, cy - 5.0);
    ctx.set_font("800 8.5px 'Segoe UI', system-ui, sans-serif");
    let _ = ctx.fill_text("CAGAYAN", cx, cy + 9.0);

    // Top flapping pointer
    ctx.save();
    let ptr_pivot_x = cx;
    let ptr_pivot_y = cy - outer_r - 8.0;
    ctx.translate(ptr_pivot_x, ptr_pivot_y).ok();
    ctx.rotate(-pointer_kick).ok();

    ctx.begin_path();
    ctx.move_to(0.0, 42.0);
    ctx.line_to(-18.0, -4.0);
    ctx.arc(0.0, -4.0, 18.0, PI, 0.0).ok();
    ctx.close_path();
    ctx.set_fill_style_str("#CE1126");
    ctx.fill();
    ctx.set_stroke_style_str("#F4C430");
    ctx.set_line_width(3.5);
    ctx.stroke();

    // Pointer gold rivet
    ctx.begin_path();
    let _ = ctx.arc(0.0, -2.0, 6.0, 0.0, TAU);
    ctx.set_fill_style_str("#FFE07A");
    ctx.fill();
    ctx.restore();

    let _ = FRAC_PI_2;
    ctx.restore();
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = chars.into_iter().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

