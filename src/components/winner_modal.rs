use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use rand::Rng;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlDialogElement};

use crate::data::awards::{CAGAYAN_SEAL_SVG, PESO_SEAL_SVG};
use crate::engine::audio;
use crate::state::AppStore;

struct ConfettiPiece {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    w: f64,
    h: f64,
    rot: f64,
    vrot: f64,
    color: &'static str,
}

const CONFETTI_COLORS: &[&str] = &["#0B3D91", "#F4C430", "#CE1126", "#FFFFFF", "#FFE07A"];

#[component]
pub fn WinnerModal() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");
    let dialog_ref = NodeRef::<leptos::html::Dialog>::new();
    let confetti_ref = NodeRef::<leptos::html::Canvas>::new();
    let confetti_running = Rc::new(RefCell::new(false));

    // Sync native <dialog> top-layer modal open/close state + confetti + fanfare
    {
        let confetti_running = confetti_running.clone();
        Effect::new(move |_| {
            let winner_opt = store.active_winner.get();
            let Some(dialog) = dialog_ref.get() else {
                return;
            };
            let dialog_el: &HtmlDialogElement = &dialog;

            if winner_opt.is_some() {
                if !dialog_el.open() {
                    let _ = dialog_el.show_modal();
                }
                let sound_enabled = store.persisted.get_untracked().sound_enabled;
                audio::play_fanfare(sound_enabled);

                if let Some(canvas) = confetti_ref.get() {
                    *confetti_running.borrow_mut() = true;
                    start_confetti_burst(canvas, confetti_running.clone());
                }
            } else {
                *confetti_running.borrow_mut() = false;
                if dialog_el.open() {
                    dialog_el.close();
                }
            }
        });
    }

    let on_native_close = move |_| {
        if let Some(dialog) = dialog_ref.get() {
            dialog.set_return_value("");
        }
        store.dismiss_winner();
    };

    view! {
        <dialog
            node_ref=dialog_ref
            class="winner-dialog"
            aria-labelledby="winner-modal-heading"
            on:close=on_native_close
        >
            <canvas
                node_ref=confetti_ref
                class="confetti-canvas"
                aria-hidden="true"
            />

            <div class="winner-card">
                <div class="winner-spotlight" aria-hidden="true"></div>
                <div class="winner-card-content">
                    <div class="winner-seals-row">
                        <div class="winner-seal">
                            {move || {
                                match store.persisted.get().custom_cagayan_seal {
                                    Some(url) => view! { <img src=url alt="Province of Cagayan Seal" /> }.into_any(),
                                    None => view! { <div inner_html=CAGAYAN_SEAL_SVG style="width:100%;height:100%;"></div> }.into_any(),
                                }
                            }}
                        </div>
                        <div class="winner-seal">
                            {move || {
                                match store.persisted.get().custom_peso_seal {
                                    Some(url) => view! { <img src=url alt="PESO Cagayan Seal" /> }.into_any(),
                                    None => view! { <div inner_html=PESO_SEAL_SVG style="width:100%;height:100%;"></div> }.into_any(),
                                }
                            }}
                        </div>
                    </div>

                    <div class="winner-congrats-ribbon">"Congratulations!"</div>

                    <h1 id="winner-modal-heading" class="winner-award-heading">
                        {move || {
                            store.active_winner.get().map(|w| {
                                format!("{} — {}", w.certificate_label, w.category_title)
                            }).unwrap_or_default()
                        }}
                    </h1>

                    {move || {
                        let show_notes = store.persisted.get().show_internal_notes;
                        let entries = store
                            .active_winner
                            .get()
                            .map(|w| w.entries)
                            .unwrap_or_default();

                        if entries.len() <= 1 {
                            let first = entries.into_iter().next();
                            let name = first.as_ref().map(|e| e.name.clone()).unwrap_or_default();
                            let sub = first.as_ref().map(|e| e.subtitle.clone()).unwrap_or_default();
                            let notes = first.as_ref().map(|e| e.notes.clone()).unwrap_or_default();
                            view! {
                                <>
                                    <div class="winner-name-display">{name}</div>
                                    {if !sub.is_empty() {
                                        view! { <p class="winner-subtitle-display">{sub}</p> }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                    {if show_notes && !notes.is_empty() {
                                        view! { <div class="winner-notes-badge">{notes}</div> }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </>
                            }.into_any()
                        } else {
                            view! {
                                <div class="winner-multi-grid">
                                    {entries.into_iter().map(|entry| {
                                        view! {
                                            <div class="winner-mini-card">
                                                <div class="winner-mini-name">{entry.name}</div>
                                                {if !entry.subtitle.is_empty() {
                                                    view! { <div class="winner-mini-sub">{entry.subtitle}</div> }.into_any()
                                                } else {
                                                    ().into_any()
                                                }}
                                                {if show_notes && !entry.notes.is_empty() {
                                                    view! { <div class="winner-mini-note">{entry.notes}</div> }.into_any()
                                                } else {
                                                    ().into_any()
                                                }}
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }}

                    <div class="winner-actions">
                        <button
                            type="button"
                            class="btn-dismiss-winner"
                            autofocus=true
                            on:click=move |_| store.dismiss_winner()
                        >
                            "Continue Ceremony (Enter / Esc)"
                        </button>
                    </div>
                </div>
            </div>
        </dialog>
    }
}

fn start_confetti_burst(canvas: HtmlCanvasElement, running: Rc<RefCell<bool>>) {
    let Some(win) = web_sys::window() else {
        return;
    };

    // Respect prefers-reduced-motion: draw a single tasteful static frame instead of rapid animation
    let reduced = win
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|mq| mq.matches())
        .unwrap_or(false);

    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let vh = win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(720.0);

    canvas.set_width(vw as u32);
    canvas.set_height(vh as u32);

    let mut rng = rand::thread_rng();
    let mut pieces: Vec<ConfettiPiece> = (0..135)
        .map(|i| {
            let from_left = i % 2 == 0;
            ConfettiPiece {
                x: if from_left {
                    rng.gen_range(0.0..vw * 0.35)
                } else {
                    rng.gen_range(vw * 0.65..vw)
                },
                y: rng.gen_range(-vh * 0.35..vh * 0.2),
                vx: rng.gen_range(-3.2..3.2),
                vy: rng.gen_range(2.2..6.8),
                w: rng.gen_range(7.0..14.0),
                h: rng.gen_range(10.0..20.0),
                rot: rng.gen_range(0.0..std::f64::consts::TAU),
                vrot: rng.gen_range(-0.14..0.14),
                color: CONFETTI_COLORS[i % CONFETTI_COLORS.len()],
            }
        })
        .collect();

    if reduced {
        draw_confetti_frame(&canvas, &pieces);
        return;
    }

    let raf_cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let raf_cb_clone = raf_cb.clone();

    *raf_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |_ts: f64| {
        if !*running.borrow() {
            let _ = raf_cb_clone.borrow_mut().take();
            return;
        }
        for p in &mut pieces {
            p.x += p.vx;
            p.y += p.vy;
            p.vy = (p.vy + 0.045).min(8.5);
            p.rot += p.vrot;
            if p.y > vh + 30.0 {
                p.y = -20.0;
                p.x = (p.x + vw * 0.37) % vw;
                p.vy = 2.4;
            }
        }
        draw_confetti_frame(&canvas, &pieces);

        if let Some(w) = web_sys::window() {
            if let Some(cb) = raf_cb_clone.borrow().as_ref() {
                let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }
    }) as Box<dyn FnMut(f64)>));

    if let Some(cb) = raf_cb.borrow().as_ref() {
        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
    };
}

fn draw_confetti_frame(canvas: &HtmlCanvasElement, pieces: &[ConfettiPiece]) {
    let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };

    ctx.clear_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
    for p in pieces {
        ctx.save();
        let _ = ctx.translate(p.x, p.y);
        let _ = ctx.rotate(p.rot);
        ctx.set_fill_style_str(p.color);
        ctx.fill_rect(-p.w / 2.0, -p.h / 2.0, p.w, p.h);
        ctx.restore();
    }
}

