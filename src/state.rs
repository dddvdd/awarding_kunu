use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::data::awards::{
    default_categories, parse_bulk_lines, sort_entries_by_queue, AwardCategory, AwardeeEntry,
};

const STORAGE_KEY: &str = "peso_cagayan_awarding_reveal_v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealMode {
    Roulette,
    #[serde(alias = "SlotMachine")]
    SlotMatrix,
    #[serde(alias = "FlipCards")]
    Derby,
    #[serde(alias = "Gashapon")]
    EliminationGrid,
}

impl RevealMode {
    pub fn label(&self) -> &'static str {
        match self {
            RevealMode::Roulette => "Roulette Wheel",
            RevealMode::SlotMatrix => "Slot Matrix",
            RevealMode::Derby => "River Derby",
            RevealMode::EliminationGrid => "Spotlight Grid",
        }
    }
}

fn default_organization_name() -> String {
    "Province of Cagayan".to_string()
}

fn default_office_name() -> String {
    "Public Employment Service Office".to_string()
}

fn default_event_title() -> String {
    "Cagayan Employment Partners Summit — Awarding Ceremony".to_string()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedState {
    pub categories: Vec<AwardCategory>,
    pub active_category_idx: usize,
    pub reveal_mode: RevealMode,
    pub auto_eliminate: bool,
    pub sound_enabled: bool,
    pub show_internal_notes: bool,
    pub custom_cagayan_seal: Option<String>,
    pub custom_peso_seal: Option<String>,
    #[serde(default = "default_organization_name")]
    pub organization_name: String,
    #[serde(default = "default_office_name")]
    pub office_name: String,
    #[serde(default = "default_event_title")]
    pub event_title: String,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            categories: default_categories(),
            active_category_idx: 0,
            reveal_mode: RevealMode::Roulette,
            auto_eliminate: true,
            sound_enabled: true,
            show_internal_notes: false,
            custom_cagayan_seal: None,
            custom_peso_seal: None,
            organization_name: default_organization_name(),
            office_name: default_office_name(),
            event_title: default_event_title(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveWinner {
    pub certificate_label: String,
    pub category_title: String,
    pub entries: Vec<AwardeeEntry>,
}

#[derive(Clone, Copy)]
pub struct AppStore {
    pub persisted: RwSignal<PersistedState>,
    /// Transient stealth hotkey override (1-based index 1..=10). Never shown on public stage.
    pub stealth_hotkey: RwSignal<Option<usize>>,
    /// Incremented whenever the user triggers a spin/draw via Spacebar or primary CTA.
    pub spin_nonce: RwSignal<u64>,
    /// True while any reveal animation is currently running.
    pub is_spinning: RwSignal<bool>,
    /// Active celebratory winner modal payload (Some -> modal open).
    pub active_winner: RwSignal<Option<ActiveWinner>>,
    /// Operator drawer visibility.
    pub drawer_open: RwSignal<bool>,
}

impl AppStore {
    pub fn new() -> Self {
        let initial = load_persisted();
        let persisted = RwSignal::new(initial);

        Effect::new(move |_| {
            let snapshot = persisted.get();
            save_persisted(&snapshot);
        });

        Self {
            persisted,
            stealth_hotkey: RwSignal::new(None),
            spin_nonce: RwSignal::new(0),
            is_spinning: RwSignal::new(false),
            active_winner: RwSignal::new(None),
            drawer_open: RwSignal::new(false),
        }
    }

    pub fn active_category(&self) -> AwardCategory {
        let state = self.persisted.get();
        state
            .categories
            .get(state.active_category_idx)
            .cloned()
            .unwrap_or_else(|| default_categories().remove(0))
    }

    pub fn active_category_untracked(&self) -> AwardCategory {
        let state = self.persisted.get_untracked();
        state
            .categories
            .get(state.active_category_idx)
            .cloned()
            .unwrap_or_else(|| default_categories().remove(0))
    }

    /// Entries visibly rendered on the wheel/slot/drum for the active category.
    /// When auto-eliminate is ON, revealed entries are removed unless none remain.
    pub fn visible_stage_entries(&self) -> Vec<AwardeeEntry> {
        let state = self.persisted.get();
        let Some(cat) = state.categories.get(state.active_category_idx) else {
            return vec![];
        };
        visible_entries_for_category(cat, state.auto_eliminate)
    }

    pub fn visible_stage_entries_untracked(&self) -> Vec<AwardeeEntry> {
        let state = self.persisted.get_untracked();
        let Some(cat) = state.categories.get(state.active_category_idx) else {
            return vec![];
        };
        visible_entries_for_category(cat, state.auto_eliminate)
    }

    pub fn remaining_real_count(&self) -> usize {
        let state = self.persisted.get();
        let Some(cat) = state.categories.get(state.active_category_idx) else {
            return 0;
        };
        if state.auto_eliminate {
            cat.entries
                .iter()
                .filter(|e| !e.is_decoy && !e.revealed)
                .count()
        } else {
            cat.entries.iter().filter(|e| !e.is_decoy).count()
        }
    }

    pub fn total_real_count(&self) -> usize {
        let state = self.persisted.get();
        let Some(cat) = state.categories.get(state.active_category_idx) else {
            return 0;
        };
        cat.entries.iter().filter(|e| !e.is_decoy).count()
    }

    pub fn trigger_spin(&self) {
        if self.is_spinning.get_untracked() || self.active_winner.get_untracked().is_some() {
            return;
        }
        if self.remaining_real_count_untracked() == 0 {
            return;
        }
        self.spin_nonce.update(|n| *n += 1);
    }

    pub fn remaining_real_count_untracked(&self) -> usize {
        let state = self.persisted.get_untracked();
        let Some(cat) = state.categories.get(state.active_category_idx) else {
            return 0;
        };
        if state.auto_eliminate {
            cat.entries
                .iter()
                .filter(|e| !e.is_decoy && !e.revealed)
                .count()
        } else {
            cat.entries.iter().filter(|e| !e.is_decoy).count()
        }
    }

    /// Marks a single winner as revealed and opens the celebratory modal.
    pub fn announce_winner(&self, entry: AwardeeEntry) {
        self.announce_winners(vec![entry]);
    }

    /// Marks one or more simultaneous winners as revealed, clears their queue slots,
    /// and opens the celebratory modal.
    pub fn announce_winners(&self, entries: Vec<AwardeeEntry>) {
        if entries.is_empty() {
            self.is_spinning.set(false);
            return;
        }
        let cat = self.active_category_untracked();

        self.persisted.update(|st| {
            if let Some(c) = st.categories.get_mut(st.active_category_idx) {
                for win in &entries {
                    if let Some(item) = c
                        .entries
                        .iter_mut()
                        .find(|e| e.id == win.id && e.name == win.name)
                    {
                        item.revealed = true;
                        item.queue_order = None;
                    }
                }
            }
        });

        self.is_spinning.set(false);
        self.active_winner.set(Some(ActiveWinner {
            certificate_label: cat.certificate_label,
            category_title: cat.title,
            entries,
        }));
    }

    pub fn dismiss_winner(&self) {
        self.active_winner.set(None);
    }

    pub fn select_category(&self, idx: usize) {
        if self.is_spinning.get_untracked() {
            return;
        }
        self.stealth_hotkey.set(None);
        self.active_winner.set(None);
        self.persisted.update(|st| {
            if idx < st.categories.len() {
                st.active_category_idx = idx;
            }
        });
    }

    pub fn set_mode(&self, mode: RevealMode) {
        if self.is_spinning.get_untracked() {
            return;
        }
        self.persisted.update(|st| st.reveal_mode = mode);
    }

    pub fn replace_active_entries_from_bulk(&self, raw: &str, custom_title: Option<String>) {
        let parsed = parse_bulk_lines(raw);
        self.replace_active_entries(parsed, custom_title);
    }

    pub fn replace_active_entries(
        &self,
        entries: Vec<AwardeeEntry>,
        custom_title: Option<String>,
    ) {
        if entries.is_empty() {
            return;
        }
        self.stealth_hotkey.set(None);
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                if let Some(t) = custom_title {
                    let trimmed = t.trim();
                    if !trimmed.is_empty() {
                        cat.title = trimmed.to_string();
                    }
                }
                cat.entries = entries;
            }
        });
    }

    pub fn reset_active_category_revealed(&self) {
        self.stealth_hotkey.set(None);
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                for e in &mut cat.entries {
                    e.revealed = false;
                }
            }
        });
    }

    pub fn clear_active_queue(&self) {
        self.stealth_hotkey.set(None);
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                for e in &mut cat.entries {
                    e.queue_order = None;
                }
            }
        });
    }

    pub fn toggle_entry_queue(&self, entry_id: usize) {
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                let next_order = cat
                    .entries
                    .iter()
                    .filter_map(|e| e.queue_order)
                    .max()
                    .unwrap_or(0)
                    + 1;
                if let Some(item) = cat.entries.iter_mut().find(|e| e.id == entry_id && !e.is_decoy)
                {
                    if item.queue_order.is_some() {
                        item.queue_order = None;
                    } else {
                        item.queue_order = Some(next_order);
                    }
                }
                // Re-compact queue orders 1..=N
                let mut queued_ids: Vec<(usize, usize)> = cat
                    .entries
                    .iter()
                    .filter_map(|e| e.queue_order.map(|q| (q, e.id)))
                    .collect();
                queued_ids.sort_by_key(|(q, _)| *q);
                for (new_idx, (_, id)) in queued_ids.into_iter().enumerate() {
                    if let Some(item) = cat.entries.iter_mut().find(|e| e.id == id) {
                        item.queue_order = Some(new_idx + 1);
                    }
                }
            }
        });
    }

    pub fn reorder_entry(&self, from_id: usize, to_id: usize) {
        if from_id == to_id {
            return;
        }
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                let from_pos = cat.entries.iter().position(|e| e.id == from_id);
                let to_pos = cat.entries.iter().position(|e| e.id == to_id);
                if let (Some(from_i), Some(to_i)) = (from_pos, to_pos) {
                    let item = cat.entries.remove(from_i);
                    cat.entries.insert(to_i, item);
                }
            }
        });
    }

    pub fn sort_active_by_queue(&self) {
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                sort_entries_by_queue(&mut cat.entries);
            }
        });
    }

    pub fn shuffle_active_entries(&self) {
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                let mut rng = rand::thread_rng();
                cat.entries.shuffle(&mut rng);
            }
        });
    }

    pub fn toggle_entry_revealed(&self, entry_id: usize) {
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(st.active_category_idx) {
                if let Some(item) = cat.entries.iter_mut().find(|e| e.id == entry_id) {
                    item.revealed = !item.revealed;
                }
            }
        });
    }

    pub fn add_category(&self, certificate_label: String, title: String) {
        let title_trimmed = title.trim().to_string();
        if title_trimmed.is_empty() {
            return;
        }
        let cert_trimmed = certificate_label.trim().to_string();
        let cert = if cert_trimmed.is_empty() {
            "Certificate of Recognition".to_string()
        } else {
            cert_trimmed
        };

        self.stealth_hotkey.set(None);
        self.persisted.update(|st| {
            let next_num = st.categories.len() + 1;
            let new_cat = AwardCategory {
                id: format!("custom-award-{next_num}-{}", js_sys::Date::now() as u64),
                certificate_label: cert,
                title: title_trimmed,
                is_custom: true,
                single_winner_decoy: false,
                entries: vec![
                    AwardeeEntry {
                        id: 1,
                        name: "Contender 1".into(),
                        subtitle: "".into(),
                        notes: "".into(),
                        revealed: false,
                        is_decoy: false,
                        queue_order: None,
                    },
                    AwardeeEntry {
                        id: 2,
                        name: "Contender 2".into(),
                        subtitle: "".into(),
                        notes: "".into(),
                        revealed: false,
                        is_decoy: false,
                        queue_order: None,
                    },
                    AwardeeEntry {
                        id: 3,
                        name: "Contender 3".into(),
                        subtitle: "".into(),
                        notes: "".into(),
                        revealed: false,
                        is_decoy: false,
                        queue_order: None,
                    },
                ],
            };
            st.categories.push(new_cat);
            st.active_category_idx = st.categories.len() - 1;
        });
    }

    pub fn update_category_meta(&self, idx: usize, certificate_label: String, title: String) {
        let title_trimmed = title.trim().to_string();
        if title_trimmed.is_empty() {
            return;
        }
        let cert_trimmed = certificate_label.trim().to_string();
        self.persisted.update(|st| {
            if let Some(cat) = st.categories.get_mut(idx) {
                cat.title = title_trimmed;
                if !cert_trimmed.is_empty() {
                    cat.certificate_label = cert_trimmed;
                }
            }
        });
    }

    pub fn delete_category(&self, idx: usize) {
        self.stealth_hotkey.set(None);
        self.persisted.update(|st| {
            if st.categories.len() <= 1 || idx >= st.categories.len() {
                return;
            }
            st.categories.remove(idx);
            if st.active_category_idx >= st.categories.len() {
                st.active_category_idx = st.categories.len() - 1;
            } else if st.active_category_idx > idx {
                st.active_category_idx -= 1;
            }
        });
    }

    pub fn factory_reset_all(&self) {
        self.stealth_hotkey.set(None);
        self.active_winner.set(None);
        self.is_spinning.set(false);
        self.persisted.set(PersistedState::default());
    }
}

pub fn visible_entries_for_category(cat: &AwardCategory, auto_eliminate: bool) -> Vec<AwardeeEntry> {
    if !auto_eliminate {
        return cat.entries.clone();
    }
    let has_remaining_real = cat.entries.iter().any(|e| !e.is_decoy && !e.revealed);
    if !has_remaining_real {
        // Keep full set visually rendered when all real winners have been revealed
        return cat.entries.clone();
    }
    cat.entries
        .iter()
        .filter(|e| e.is_decoy || !e.revealed)
        .cloned()
        .collect()
}

fn load_persisted() -> PersistedState {
    LocalStorage::get::<PersistedState>(STORAGE_KEY).unwrap_or_default()
}

fn save_persisted(state: &PersistedState) {
    let _ = LocalStorage::set(STORAGE_KEY, state);
}

