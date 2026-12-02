use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{
    Blob, BlobPropertyBag, FileReader, HtmlAnchorElement, HtmlDialogElement, HtmlInputElement,
    HtmlTextAreaElement, PointerEvent, Url,
};

use crate::data::awards::{
    format_entries_as_bulk, parse_csv_roster, CSV_TEMPLATE,
};
use crate::state::{AppStore, RevealMode};

#[component]
pub fn OperatorDrawer() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore context missing");
    let dialog_ref = NodeRef::<leptos::html::Dialog>::new();
    let bulk_text = RwSignal::new(String::new());
    let custom_title = RwSignal::new(String::new());
    let csv_status = RwSignal::new(Option::<String>::None);
    let pressed_outside = RwSignal::new(false);
    let dragging_id = RwSignal::new(Option::<usize>::None);
    let drag_over_id = RwSignal::new(Option::<usize>::None);

    // Add / Edit Awards & Recognitions local state
    let new_award_cert = RwSignal::new("Certificate of Recognition".to_string());
    let new_award_title = RwSignal::new(String::new());
    let editing_cat_idx = RwSignal::new(Option::<usize>::None);
    let edit_cat_cert = RwSignal::new(String::new());
    let edit_cat_title = RwSignal::new(String::new());

    // Sync native <dialog> open/close + populate bulk editor when drawer opens or category switches
    Effect::new(move |_| {
        let is_open = store.drawer_open.get();
        let cat = store.active_category();
        if is_open {
            bulk_text.set(format_entries_as_bulk(&cat.entries));
            custom_title.set(cat.title.clone());
        }
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        let dialog_el: &HtmlDialogElement = &dialog;
        let _ = dialog_el.set_attribute("closedby", "any");
        if is_open {
            if !dialog_el.open() {
                let _ = dialog_el.show_modal();
            }
        } else if dialog_el.open() {
            dialog_el.close();
        }
    });

    let on_native_close = move |_| {
        if let Some(dialog) = dialog_ref.get() {
            dialog.set_return_value("");
        }
        store.drawer_open.set(false);
    };

    // Light-dismiss fallback checking pointer bounding rect (modern-web-guidance `dialog` fallback)
    let is_outside_dialog = move |ev: &PointerEvent| -> bool {
        let Some(dialog) = dialog_ref.get() else {
            return false;
        };
        let rect = dialog.get_bounding_client_rect();
        let x = ev.client_x() as f64;
        let y = ev.client_y() as f64;
        x < rect.left() || x > rect.right() || y < rect.top() || y > rect.bottom()
    };

    let on_pointerdown = move |ev: PointerEvent| {
        pressed_outside.set(is_outside_dialog(&ev));
    };

    let on_pointerup = move |ev: PointerEvent| {
        if pressed_outside.get_untracked() && is_outside_dialog(&ev) {
            store.drawer_open.set(false);
        }
        pressed_outside.set(false);
    };

    let on_apply_bulk = move |_| {
        let title_opt = Some(custom_title.get_untracked());
        store.replace_active_entries_from_bulk(&bulk_text.get_untracked(), title_opt);
        csv_status.set(None);
    };

    let on_download_csv_template = move |_| {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(CSV_TEMPLATE));
        let bag = BlobPropertyBag::new();
        bag.set_type("text/csv;charset=utf-8;");
        let Ok(blob) = Blob::new_with_str_sequence_and_options(&parts, &bag) else {
            return;
        };
        let Ok(url) = Url::create_object_url_with_blob(&blob) else {
            return;
        };
        if let Ok(el) = doc.create_element("a") {
            if let Ok(anchor) = el.dyn_into::<HtmlAnchorElement>() {
                anchor.set_href(&url);
                anchor.set_download("peso-cagayan-roster-template.csv");
                anchor.click();
            }
        }
        let _ = Url::revoke_object_url(&url);
    };

    let on_upload_csv = move |ev: leptos::ev::Event| {
        let Some(target) = ev.target() else {
            return;
        };
        let Ok(input) = target.dyn_into::<HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else {
            return;
        };
        let Some(file) = files.get(0) else {
            return;
        };
        let Ok(reader) = FileReader::new() else {
            return;
        };
        let reader_clone = reader.clone();
        let onload = Closure::once_into_js(move || {
            if let Ok(result) = reader_clone.result() {
                if let Some(text) = result.as_string() {
                    let parsed = parse_csv_roster(&text);
                    if parsed.is_empty() {
                        csv_status.set(Some(
                            "No valid rows found. Ensure column 1 is 'name'.".to_string(),
                        ));
                    } else {
                        let winners = parsed.iter().filter(|e| !e.is_decoy).count();
                        let order_one_winners = parsed
                            .iter()
                            .filter(|e| !e.is_decoy && e.queue_order == Some(1))
                            .count();
                        let preset = parsed
                            .iter()
                            .filter(|e| !e.is_decoy && e.queue_order.is_some())
                            .count();
                        let fillers = parsed.iter().filter(|e| e.is_decoy).count();
                        let title_opt = Some(custom_title.get_untracked());
                        store.replace_active_entries(parsed.clone(), title_opt);
                        bulk_text.set(format_entries_as_bulk(&parsed));

                        if order_one_winners >= 2 {
                            store.set_mode(RevealMode::Derby);
                            csv_status.set(Some(format!(
                                "Imported {winners} winner(s) ({order_one_winners} tied at order 1) and {fillers} filler(s) — switched to River Derby for simultaneous finish!"
                            )));
                        } else {
                            csv_status.set(Some(format!(
                                "Imported {winners} winner(s) ({preset} pre-queued) and {fillers} filler(s) into Active Roster."
                            )));
                        }
                    }
                }
            }
        });
        reader.set_onload(Some(onload.unchecked_ref()));
        let _ = reader.read_as_text(&file);
        input.set_value("");
    };

    let on_upload_seal = move |is_cagayan: bool| {
        move |ev: leptos::ev::Event| {
            let Some(target) = ev.target() else {
                return;
            };
            let Ok(input) = target.dyn_into::<HtmlInputElement>() else {
                return;
            };
            let Some(files) = input.files() else {
                return;
            };
            let Some(file) = files.get(0) else {
                return;
            };
            let Ok(reader) = FileReader::new() else {
                return;
            };
            let reader_clone = reader.clone();
            let onload = Closure::once_into_js(move || {
                if let Ok(result) = reader_clone.result() {
                    if let Some(data_url) = result.as_string() {
                        store.persisted.update(|st| {
                            if is_cagayan {
                                st.custom_cagayan_seal = Some(data_url);
                            } else {
                                st.custom_peso_seal = Some(data_url);
                            }
                        });
                    }
                }
            });
            reader.set_onload(Some(onload.unchecked_ref()));
            let _ = reader.read_as_data_url(&file);
        }
    };

    view! {
        <dialog
            node_ref=dialog_ref
            class="operator-drawer-dialog"
            aria-labelledby="operator-drawer-title"
            on:close=on_native_close
            on:pointerdown=on_pointerdown
            on:pointerup=on_pointerup
        >
            <div class="drawer-header">
                <h2 id="operator-drawer-title" class="drawer-title">"Operator Control Drawer"</h2>
                <button
                    type="button"
                    class="drawer-close-btn"
                    autofocus=true
                    on:click=move |_| store.drawer_open.set(false)
                >
                    "Close (Esc)"
                </button>
            </div>

            <div class="drawer-body">
                // Stealth Hotkey Private Status (never rendered on public stage)
                <section class="drawer-section">
                    <h3 class="drawer-section-title">"Stealth Engine & Stage Settings"</h3>

                    {move || {
                        match store.stealth_hotkey.get() {
                            Some(hk) => view! {
                                <div class="stealth-status-box">
                                    {format!("Stealth Hotkey Armed: #{} will win the very next spin/draw.", hk)}
                                </div>
                            }.into_any(),
                            None => view! {
                                <p class="helper-note">
                                    "Press keys 1–9 (or 0 for #10) while on stage to silently lock the next winner. No indicator appears on stage."
                                </p>
                            }.into_any(),
                        }
                    }}

                    <label class="toggle-row">
                        <span>"Auto-Eliminate Winners After Reveal"</span>
                        <input
                            type="checkbox"
                            prop:checked=move || store.persisted.get().auto_eliminate
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                store.persisted.update(|st| st.auto_eliminate = checked);
                            }
                        />
                    </label>

                    <label class="toggle-row">
                        <span>"Web Audio Sound Effects (Ticks & Fanfare)"</span>
                        <input
                            type="checkbox"
                            prop:checked=move || store.persisted.get().sound_enabled
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                store.persisted.update(|st| st.sound_enabled = checked);
                            }
                        />
                    </label>

                    <label class="toggle-row">
                        <span>"Show Internal Reference Notes on Winner Modal"</span>
                        <input
                            type="checkbox"
                            prop:checked=move || store.persisted.get().show_internal_notes
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                store.persisted.update(|st| st.show_internal_notes = checked);
                            }
                        />
                    </label>
                </section>

                // Active Roster & Pre-Set Winner Queue (Mode 1)
                <section class="drawer-section">
                    <h3 class="drawer-section-title">
                        <span>"Active Roster & Pre-Set Winner Queue"</span>
                        <span class="tag-badge tag-queue">
                            {move || {
                                let q = store.active_category().entries.iter().filter(|e| e.queue_order.is_some()).count();
                                format!("{q} queued")
                            }}
                        </span>
                    </h3>
                    <p class="helper-note">
                        "Drag and drop rows to reorder. Click 'Q' to assign exact win sequence (Q1, Q2, Q3...). Numbers #1–#10 match live stealth hotkeys."
                    </p>

                    <ul class="roster-list">
                        {move || {
                            let cat = store.active_category();
                            let mut real_counter = 0_usize;
                            cat.entries.into_iter().map(|entry| {
                                let eid = entry.id;
                                let is_decoy = entry.is_decoy;
                                let is_rev = entry.revealed;
                                let q_order = entry.queue_order;
                                let hk_label = if is_decoy {
                                    "D".to_string()
                                } else {
                                    real_counter += 1;
                                    format!("#{real_counter}")
                                };

                                view! {
                                    <li
                                        class="roster-item"
                                        class:is-revealed=is_rev
                                        class:is-decoy=is_decoy
                                        class:is-queued=q_order.is_some()
                                        class:is-dragging=move || dragging_id.get() == Some(eid)
                                        class:is-drag-over=move || drag_over_id.get() == Some(eid) && dragging_id.get() != Some(eid)
                                        draggable="true"
                                        on:dragstart=move |ev: web_sys::DragEvent| {
                                            dragging_id.set(Some(eid));
                                            if let Some(dt) = ev.data_transfer() {
                                                let _ = dt.set_data("text/plain", &eid.to_string());
                                                dt.set_effect_allowed("move");
                                            }
                                        }
                                        on:dragover=move |ev: web_sys::DragEvent| {
                                            ev.prevent_default();
                                            if let Some(dt) = ev.data_transfer() {
                                                dt.set_drop_effect("move");
                                            }
                                            if drag_over_id.get_untracked() != Some(eid) {
                                                drag_over_id.set(Some(eid));
                                            }
                                        }
                                        on:dragleave=move |_| {
                                            if drag_over_id.get_untracked() == Some(eid) {
                                                drag_over_id.set(None);
                                            }
                                        }
                                        on:drop=move |ev: web_sys::DragEvent| {
                                            ev.prevent_default();
                                            if let Some(from_id) = dragging_id.get_untracked() {
                                                store.reorder_entry(from_id, eid);
                                            }
                                            dragging_id.set(None);
                                            drag_over_id.set(None);
                                        }
                                        on:dragend=move |_| {
                                            dragging_id.set(None);
                                            drag_over_id.set(None);
                                        }
                                    >
                                        <div class="roster-left-cluster">
                                            <span class="drag-handle" title="Drag to reorder" aria-hidden="true">"⋮⋮"</span>
                                            <span class="hotkey-num">{hk_label}</span>
                                        </div>
                                        <div class="roster-item-info">
                                            <div class="roster-item-name">{entry.name}</div>
                                            <div class="roster-item-sub">
                                                {if is_decoy {
                                                    "Visual decoy (never wins)".to_string()
                                                } else if entry.subtitle.is_empty() {
                                                    "Awardee".to_string()
                                                } else {
                                                    entry.subtitle
                                                }}
                                            </div>
                                        </div>
                                        <div class="roster-item-actions">
                                            {if is_decoy {
                                                view! { <span class="tag-badge tag-decoy">"Decoy"</span> }.into_any()
                                            } else {
                                                view! {
                                                    <>
                                                        <button
                                                            type="button"
                                                            class="mini-btn"
                                                            class:active=q_order.is_some()
                                                            title="Toggle Pre-Set Winner Queue priority"
                                                            on:click=move |_| store.toggle_entry_queue(eid)
                                                        >
                                                            {match q_order {
                                                                Some(n) => format!("Q{n}"),
                                                                None => "Q".to_string(),
                                                            }}
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="mini-btn"
                                                            title="Toggle revealed state"
                                                            on:click=move |_| store.toggle_entry_revealed(eid)
                                                        >
                                                            {if is_rev { "Undo" } else { "Done" }}
                                                        </button>
                                                    </>
                                                }.into_any()
                                            }}
                                        </div>
                                    </li>
                                }
                            }).collect_view()
                        }}
                    </ul>

                    <div class="drawer-btn-row">
                        <button
                            type="button"
                            class="btn-drawer-outline"
                            title="Sort queued winners (Q1, Q2...) to the top"
                            on:click=move |_| store.sort_active_by_queue()
                        >
                            "Sort by Queue #"
                        </button>
                        <button
                            type="button"
                            class="btn-drawer-outline"
                            title="Randomize the order of the active roster list"
                            on:click=move |_| store.shuffle_active_entries()
                        >
                            "Randomize Order"
                        </button>
                        <button
                            type="button"
                            class="btn-drawer-outline"
                            on:click=move |_| store.reset_active_category_revealed()
                        >
                            "Reset Revealed (Category)"
                        </button>
                        <button
                            type="button"
                            class="btn-drawer-outline"
                            on:click=move |_| store.clear_active_queue()
                        >
                            "Clear Queue"
                        </button>
                    </div>
                </section>

                // Live Paste / Bulk Edit Roster + CSV Import
                <section class="drawer-section">
                    <h3 class="drawer-section-title">"Live Paste / CSV Roster Import"</h3>

                    <div class="csv-import-box">
                        <div class="drawer-btn-row">
                            <button
                                type="button"
                                class="btn-drawer-outline"
                                on:click=on_download_csv_template
                            >
                                "Download CSV Template"
                            </button>
                            <label class="btn-drawer-primary csv-upload-btn">
                                <span>"Upload .CSV Roster"</span>
                                <input
                                    type="file"
                                    accept=".csv,text/csv"
                                    style="display:none;"
                                    on:change=on_upload_csv
                                />
                            </label>
                        </div>
                        <p class="helper-note">
                            "CSV columns: name, subtitle, notes, role (winner or filler), winner_order (1, 2, 3... to auto-preset Q1, Q2). Winners are added straight to the Active Roster above."
                        </p>
                        {move || {
                            csv_status.get().map(|msg| view! {
                                <div class="csv-status-banner">{msg}</div>
                            })
                        }}
                    </div>

                    <p class="helper-note">
                        "Or paste lines directly: Name | Organization/LGU | Internal Note"
                    </p>
                    <input
                        type="text"
                        aria-label="Category Title"
                        style="padding:8px 10px;border:1px solid #CBD5E1;border-radius:8px;font-weight:700;"
                        prop:value=move || custom_title.get()
                        on:input=move |ev| {
                            if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                custom_title.set(t.value());
                            }
                        }
                    />
                    <textarea
                        class="bulk-textarea"
                        aria-label="Bulk Awardee Roster Lines"
                        prop:value=move || bulk_text.get()
                        on:input=move |ev| {
                            if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlTextAreaElement>().ok()) {
                                bulk_text.set(t.value());
                            }
                        }
                    />
                    <div class="drawer-btn-row">
                        <button type="button" class="btn-drawer-primary" on:click=on_apply_bulk>
                            "Apply List to Active Category"
                        </button>
                    </div>
                </section>

                // Event & Organization Branding
                <section class="drawer-section">
                    <h3 class="drawer-section-title">"Event & Organization Branding"</h3>
                    <div class="drawer-field">
                        <label class="drawer-field-label" for="org-name-input">"Organization Name"</label>
                        <input
                            id="org-name-input"
                            type="text"
                            class="drawer-text-input"
                            prop:value=move || store.persisted.get().organization_name
                            on:input=move |ev| {
                                if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                    let val = t.value();
                                    store.persisted.update(|st| st.organization_name = val);
                                }
                            }
                        />
                    </div>
                    <div class="drawer-field">
                        <label class="drawer-field-label" for="office-name-input">"Office Name"</label>
                        <input
                            id="office-name-input"
                            type="text"
                            class="drawer-text-input"
                            prop:value=move || store.persisted.get().office_name
                            on:input=move |ev| {
                                if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                    let val = t.value();
                                    store.persisted.update(|st| st.office_name = val);
                                }
                            }
                        />
                    </div>
                    <div class="drawer-field">
                        <label class="drawer-field-label" for="event-title-input">"Event Name / Title"</label>
                        <input
                            id="event-title-input"
                            type="text"
                            class="drawer-text-input"
                            prop:value=move || store.persisted.get().event_title
                            on:input=move |ev| {
                                if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                    let val = t.value();
                                    store.persisted.update(|st| st.event_title = val);
                                }
                            }
                        />
                    </div>
                </section>

                // Add / Edit / Delete Awards & Recognitions
                <section class="drawer-section">
                    <h3 class="drawer-section-title">
                        <span>"Add Awards / Recognitions"</span>
                        <span class="tag-badge tag-done">
                            {move || format!("{} awards", store.persisted.get().categories.len())}
                        </span>
                    </h3>
                    <p class="helper-note">
                        "Add new awards or edit/delete any award (including defaults). Use Factory Reset below anytime to restore all 14 defaults."
                    </p>

                    <div class="award-add-form">
                        <input
                            type="text"
                            class="drawer-text-input"
                            placeholder="Recognition label (e.g. Certificate of Recognition)"
                            aria-label="New Award Recognition Label"
                            prop:value=move || new_award_cert.get()
                            on:input=move |ev| {
                                if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                    new_award_cert.set(t.value());
                                }
                            }
                        />
                        <div class="award-add-row">
                            <input
                                type="text"
                                class="drawer-text-input"
                                placeholder="New Award Title (e.g. Best Partner Award)"
                                aria-label="New Award Title"
                                prop:value=move || new_award_title.get()
                                on:input=move |ev| {
                                    if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                        new_award_title.set(t.value());
                                    }
                                }
                            />
                            <button
                                type="button"
                                class="btn-drawer-primary"
                                on:click=move |_| {
                                    let title = new_award_title.get_untracked();
                                    if !title.trim().is_empty() {
                                        store.add_category(new_award_cert.get_untracked(), title);
                                        new_award_title.set(String::new());
                                    }
                                }
                            >
                                "+ Add"
                            </button>
                        </div>
                    </div>

                    <ul class="awards-manage-list">
                        {move || {
                            let st = store.persisted.get();
                            let total_cats = st.categories.len();
                            let active_idx = st.active_category_idx;
                            st.categories.into_iter().enumerate().map(|(idx, cat)| {
                                let is_active = idx == active_idx;
                                let is_editing = move || editing_cat_idx.get() == Some(idx);
                                let cat_cert_for_edit = cat.certificate_label.clone();
                                let cat_title_for_edit = cat.title.clone();

                                view! {
                                    <li class="award-manage-item" class:is-active=is_active>
                                        {move || {
                                            if is_editing() {
                                                view! {
                                                    <div class="award-edit-inline">
                                                        <input
                                                            type="text"
                                                            class="drawer-text-input"
                                                            aria-label="Edit Recognition Label"
                                                            prop:value=move || edit_cat_cert.get()
                                                            on:input=move |ev| {
                                                                if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                                                    edit_cat_cert.set(t.value());
                                                                }
                                                            }
                                                        />
                                                        <input
                                                            type="text"
                                                            class="drawer-text-input"
                                                            aria-label="Edit Award Title"
                                                            prop:value=move || edit_cat_title.get()
                                                            on:input=move |ev| {
                                                                if let Some(t) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                                                    edit_cat_title.set(t.value());
                                                                }
                                                            }
                                                        />
                                                        <div class="drawer-btn-row">
                                                            <button
                                                                type="button"
                                                                class="mini-btn active"
                                                                on:click=move |_| {
                                                                    store.update_category_meta(
                                                                        idx,
                                                                        edit_cat_cert.get_untracked(),
                                                                        edit_cat_title.get_untracked(),
                                                                    );
                                                                    editing_cat_idx.set(None);
                                                                }
                                                            >
                                                                "Save"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="mini-btn"
                                                                on:click=move |_| editing_cat_idx.set(None)
                                                            >
                                                                "Cancel"
                                                            </button>
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            } else {
                                                let cert_clone = cat_cert_for_edit.clone();
                                                let title_clone = cat_title_for_edit.clone();
                                                view! {
                                                    <div class="award-manage-row">
                                                        <button
                                                            type="button"
                                                            class="award-select-btn"
                                                            on:click=move |_| store.select_category(idx)
                                                        >
                                                            <span class="award-manage-title">
                                                                {format!("{}. {}", idx + 1, cat.title)}
                                                            </span>
                                                            <span class="award-manage-sub">{cat.certificate_label.clone()}</span>
                                                        </button>
                                                        <div class="roster-item-actions">
                                                            <button
                                                                type="button"
                                                                class="mini-btn"
                                                                on:click=move |_| {
                                                                    edit_cat_cert.set(cert_clone.clone());
                                                                    edit_cat_title.set(title_clone.clone());
                                                                    editing_cat_idx.set(Some(idx));
                                                                }
                                                            >
                                                                "Edit"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="mini-btn danger"
                                                                prop:disabled=total_cats <= 1
                                                                title="Delete Award"
                                                                on:click=move |_| {
                                                                    if editing_cat_idx.get_untracked() == Some(idx) {
                                                                        editing_cat_idx.set(None);
                                                                    }
                                                                    store.delete_category(idx);
                                                                }
                                                            >
                                                                "Del"
                                                            </button>
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            }
                                        }}
                                    </li>
                                }
                            }).collect_view()
                        }}
                    </ul>
                </section>

                // Official Seal Override Upload (for extracted PPTX PNGs/SVGs)
                <section class="drawer-section">
                    <h3 class="drawer-section-title">"Official Seals (Optional Image Upload)"</h3>
                    <p class="helper-note">
                        "Upload extracted PNG/SVG seals from Presentation1 roulette.pptx to embed them offline in localStorage."
                    </p>
                    <div class="seal-upload-grid">
                        <label class="seal-upload-label">
                            <span>"Province of Cagayan Seal"</span>
                            <input type="file" accept="image/*" on:change=on_upload_seal(true) />
                        </label>
                        <label class="seal-upload-label">
                            <span>"PESO PG Cagayan Seal"</span>
                            <input type="file" accept="image/*" on:change=on_upload_seal(false) />
                        </label>
                    </div>
                    <div class="drawer-btn-row">
                        <button
                            type="button"
                            class="btn-drawer-outline"
                            on:click=move |_| {
                                store.persisted.update(|st| {
                                    st.custom_cagayan_seal = None;
                                    st.custom_peso_seal = None;
                                });
                            }
                        >
                            "Restore Built-in SVG Seals"
                        </button>
                    </div>
                </section>

                // Emergency Reset
                <section class="drawer-section">
                    <h3 class="drawer-section-title">"Session Maintenance"</h3>
                    <div class="drawer-btn-row">
                        <button
                            type="button"
                            class="btn-drawer-danger"
                            on:click=move |_| store.factory_reset_all()
                        >
                            "Factory Reset All 14 Categories"
                        </button>
                    </div>
                </section>
            </div>
        </dialog>
    }
}

