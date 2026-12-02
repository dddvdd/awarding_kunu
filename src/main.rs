mod components;
mod data;
mod engine;
mod state;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

use crate::components::contender_board::LiveContenderBoard;
use crate::components::derby::RiverDerby;
use crate::components::elimination_grid::EliminationGrid;
use crate::components::header::StageHeader;
use crate::components::operator_drawer::OperatorDrawer;
use crate::components::roulette::RouletteWheel;
use crate::components::slot_matrix::SlotMatrix;
use crate::components::winner_modal::WinnerModal;
use crate::state::{AppStore, RevealMode};

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let store = AppStore::new();
    provide_context(store);

    // Global keyboard controls:
    // - Ctrl + Shift + O: Toggle hidden Operator Control Drawer
    // - Space: Trigger spin / reveal on active stage
    // - Enter: Dismiss Celebratory Winner Modal when open
    // - 1..9, 0 (#10): Silent stealth hotkey override (no public visual cue)
    Effect::new(move |_| {
        let Some(win) = web_sys::window() else {
            return;
        };

        let keydown_cb = Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let key = ev.key();

            // Ctrl + Shift + O toggles Operator Control Drawer anywhere
            if ev.ctrl_key() && ev.shift_key() && key.eq_ignore_ascii_case("o") {
                ev.prevent_default();
                store.drawer_open.update(|open| *open = !*open);
                return;
            }

            // Ignore stage shortcuts while Operator Drawer is open
            if store.drawer_open.get_untracked() {
                return;
            }

            // Enter dismisses celebratory Winner Modal
            if store.active_winner.get_untracked().is_some() {
                if key == "Enter" {
                    ev.prevent_default();
                    store.dismiss_winner();
                }
                return;
            }

            // Ignore when focus is inside an editable field or select dropdown
            if is_editable_target(&ev) {
                return;
            }

            // Spacebar triggers active reveal mode
            if key == " " || ev.code() == "Space" {
                ev.prevent_default();
                store.trigger_spin();
                return;
            }

            // 'R' resets the active award category (all awarded back to 0)
            if !ev.ctrl_key() && !ev.alt_key() && !ev.meta_key() && key.eq_ignore_ascii_case("r") {
                if !store.is_spinning.get_untracked() {
                    ev.prevent_default();
                    store.reset_active_category_revealed();
                }
                return;
            }

            // Live Stealth Hotkeys: 1..9 and 0 (for #10)
            if !ev.ctrl_key() && !ev.alt_key() && !ev.meta_key() {
                let digit_idx = match key.as_str() {
                    "1" => Some(1),
                    "2" => Some(2),
                    "3" => Some(3),
                    "4" => Some(4),
                    "5" => Some(5),
                    "6" => Some(6),
                    "7" => Some(7),
                    "8" => Some(8),
                    "9" => Some(9),
                    "0" => Some(10),
                    _ => None,
                };
                if let Some(idx) = digit_idx {
                    // Silently arm next winner without any stage feedback
                    store.stealth_hotkey.set(Some(idx));
                }
            }
        }) as Box<dyn FnMut(KeyboardEvent)>);

        let _ = win.add_event_listener_with_callback("keydown", keydown_cb.as_ref().unchecked_ref());
        keydown_cb.forget();
    });

    view! {
        <div class="app-shell">
            <StageHeader />

            <main class="stage-arena">
                <div class="award-banner">
                    <div class="award-certificate-label">
                        {move || store.active_category().certificate_label}
                    </div>
                    <h2 class="award-category-title">
                        {move || store.active_category().title}
                    </h2>
                    <div class="stage-meta-row">
                        {move || {
                            let rem = store.remaining_real_count();
                            let total = store.total_real_count();
                            let done_all = rem == 0;
                            view! {
                                <span class="meta-pill" class:all-revealed=done_all>
                                    {if total == 1 {
                                        if rem == 1 {
                                            "1 Official Awardee Ready".to_string()
                                        } else {
                                            "Awardee Revealed".to_string()
                                        }
                                    } else {
                                        format!("{rem} of {total} Awardees Remaining")
                                    }}
                                </span>
                            }
                        }}
                    </div>
                </div>

                {move || {
                    match store.persisted.get().reveal_mode {
                        RevealMode::Roulette => view! { <RouletteWheel /> }.into_any(),
                        RevealMode::SlotMatrix => view! { <SlotMatrix /> }.into_any(),
                        RevealMode::Derby => view! { <RiverDerby /> }.into_any(),
                        RevealMode::EliminationGrid => view! { <EliminationGrid /> }.into_any(),
                    }
                }}

                <LiveContenderBoard />
            </main>

            <footer class="stage-footer">
                <div class="footer-hints">
                    <span class="kbd-hint">
                        <span class="kbd-badge">"Space"</span>
                        <span>"Spin / Reveal"</span>
                    </span>
                    <span class="kbd-hint">
                        <span class="kbd-badge">"Enter"</span>
                        <span>"/"</span>
                        <span class="kbd-badge">"Esc"</span>
                        <span>"Dismiss Modal"</span>
                    </span>
                    <span class="kbd-hint">
                        <span class="kbd-badge">"R"</span>
                        <span>"Reset Award"</span>
                    </span>
                    <span class="kbd-hint">
                        <span class="kbd-badge">"F11"</span>
                        <span>"Stage Fullscreen"</span>
                    </span>
                </div>

                <div class="footer-right-controls">
                    <button
                        type="button"
                        class="icon-pill-btn"
                        aria-label="Toggle Sound"
                        on:click=move |_| {
                            store.persisted.update(|st| st.sound_enabled = !st.sound_enabled);
                        }
                    >
                        {move || if store.persisted.get().sound_enabled { "Audio: ON" } else { "Audio: OFF" }}
                    </button>

                    <button
                        type="button"
                        class="icon-pill-btn operator-corner-btn"
                        aria-label="Open Operator Control Drawer"
                        title="Operator Controls (Ctrl + Shift + O)"
                        on:click=move |_| store.drawer_open.set(true)
                    >
                        "Operator"
                    </button>
                </div>
            </footer>

            <WinnerModal />
            <OperatorDrawer />
        </div>
    }
}

fn is_editable_target(ev: &KeyboardEvent) -> bool {
    let Some(target) = ev.target() else {
        return false;
    };
    let Ok(el) = target.dyn_into::<web_sys::Element>() else {
        return false;
    };
    let tag = el.tag_name().to_ascii_uppercase();
    matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT")
}

