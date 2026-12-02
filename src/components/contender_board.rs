use leptos::prelude::*;

use crate::state::AppStore;

/// Persistent Live Contender Board shown across all 4 reveal modes.
/// Displays every contender in the active category; previously revealed winners
/// stay dimmed with a gold "Awarded" badge (never exposing stealth queue/hotkeys).
#[component]
pub fn LiveContenderBoard() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");

    view! {
        <aside class="contender-board" aria-label="Live Contender Board">
            <div class="contender-board-header">
                <span class="contender-board-title">"Live Contender Board"</span>
                <span class="contender-board-count">
                    {move || {
                        let cat = store.active_category();
                        format!("{} Contenders", cat.entries.len())
                    }}
                </span>
            </div>

            <ul class="contender-chips">
                {move || {
                    let cat = store.active_category();
                    cat.entries.into_iter().map(|entry| {
                        let is_awarded = entry.revealed && !entry.is_decoy;
                        view! {
                            <li
                                class="contender-chip"
                                class:is-awarded=is_awarded
                            >
                                <span class="contender-chip-name">{entry.name}</span>
                                {if is_awarded {
                                    view! { <span class="contender-awarded-badge">"Awarded"</span> }.into_any()
                                } else {
                                    ().into_any()
                                }}
                            </li>
                        }
                    }).collect_view()
                }}
            </ul>
        </aside>
    }
}

