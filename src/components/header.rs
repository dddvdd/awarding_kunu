use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlSelectElement;

use crate::data::awards::{CAGAYAN_SEAL_SVG, PESO_SEAL_SVG};
use crate::state::{AppStore, RevealMode};

#[component]
pub fn StageHeader() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");

    let on_category_change = move |ev: leptos::ev::Event| {
        if let Some(target) = ev.target() {
            if let Ok(sel) = target.dyn_into::<HtmlSelectElement>() {
                if let Ok(idx) = sel.value().parse::<usize>() {
                    store.select_category(idx);
                }
            }
        }
    };

    let modes = [
        RevealMode::Roulette,
        RevealMode::SlotMatrix,
        RevealMode::Derby,
        RevealMode::EliminationGrid,
    ];

    view! {
        <header class="stage-header">
            <div class="seal-wrap" aria-label="Province of Cagayan Seal">
                {move || {
                    match store.persisted.get().custom_cagayan_seal {
                        Some(data_url) => view! {
                            <img src=data_url alt="Province of Cagayan Seal" />
                        }.into_any(),
                        None => view! {
                            <div inner_html=CAGAYAN_SEAL_SVG style="width:100%;height:100%;"></div>
                        }.into_any(),
                    }
                }}
            </div>

            <div class="header-center">
                <div class="event-kicker">
                    {move || {
                        let st = store.persisted.get();
                        let org = st.organization_name.trim().to_string();
                        let off = st.office_name.trim().to_string();
                        match (org.is_empty(), off.is_empty()) {
                            (false, false) => format!("{org} · {off}"),
                            (false, true) => org,
                            (true, false) => off,
                            (true, true) => String::new(),
                        }
                    }}
                </div>
                <h1 class="event-title">
                    {move || store.persisted.get().event_title}
                </h1>

                <div class="header-controls-row">
                    <select
                        class="category-select"
                        aria-label="Select Award Category"
                        prop:value=move || store.persisted.get().active_category_idx.to_string()
                        prop:disabled=move || store.is_spinning.get()
                        on:change=on_category_change
                    >
                        {move || {
                            store.persisted.get().categories.into_iter().enumerate().map(|(idx, cat)| {
                                let label = format!("{}. {}", idx + 1, cat.title);
                                view! {
                                    <option value=idx.to_string()>{label}</option>
                                }
                            }).collect_view()
                        }}
                    </select>

                    <div class="mode-pills" role="tablist" aria-label="Reveal Mode">
                        {modes.into_iter().map(|mode| {
                            let is_active = move || store.persisted.get().reveal_mode == mode;
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    class="mode-pill"
                                    class:active=is_active
                                    aria-selected=move || is_active().to_string()
                                    prop:disabled=move || store.is_spinning.get()
                                    on:click=move |_| store.set_mode(mode)
                                >
                                    {mode.label()}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>

            <div class="seal-wrap" aria-label="PESO Province of Cagayan Seal">
                {move || {
                    match store.persisted.get().custom_peso_seal {
                        Some(data_url) => view! {
                            <img src=data_url alt="PESO Province of Cagayan Seal" />
                        }.into_any(),
                        None => view! {
                            <div inner_html=PESO_SEAL_SVG style="width:100%;height:100%;"></div>
                        }.into_any(),
                    }
                }}
            </div>
        </header>
    }
}

