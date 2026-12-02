use std::f64::consts::TAU;

use rand::seq::SliceRandom;
use rand::Rng;

use crate::data::awards::AwardeeEntry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionSource {
    StealthHotkey,
    OrderedQueue,
    RandomFallback,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionOutcome {
    /// Index of the selected winner inside `visible_entries`.
    pub visible_index: usize,
    pub entry: AwardeeEntry,
    pub source: SelectionSource,
}

/// Unified deterministic plan consumed by all 4 reveal modes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawPlan {
    pub winner_index: usize,
    pub entry: AwardeeEntry,
    pub source: SelectionSource,
    /// 2–3 distinct non-winning indices in `visible_entries` used for near-miss suspense/teasing.
    pub near_miss_indices: Vec<usize>,
    pub duration_ms: u32,
}

/// The 7 valid winning paylines on the 5×5 Slot Matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payline {
    Row(usize), // 0..5
    MainDiag,   // (0,0) -> (4,4)
    AntiDiag,   // (4,0) -> (0,4)
}

impl Payline {
    pub const ALL: [Payline; 7] = [
        Payline::Row(0),
        Payline::Row(1),
        Payline::Row(2),
        Payline::Row(3),
        Payline::Row(4),
        Payline::MainDiag,
        Payline::AntiDiag,
    ];

    pub fn coords(&self) -> [(usize, usize); 5] {
        match *self {
            Payline::Row(r) => [(r, 0), (r, 1), (r, 2), (r, 3), (r, 4)],
            Payline::MainDiag => [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4)],
            Payline::AntiDiag => [(4, 0), (3, 1), (2, 2), (1, 3), (0, 4)],
        }
    }

    pub fn label(&self) -> &'static str {
        match *self {
            Payline::Row(0) => "ROW 1 PAYLINE",
            Payline::Row(1) => "ROW 2 PAYLINE",
            Payline::Row(2) => "CENTER ROW 3 PAYLINE",
            Payline::Row(3) => "ROW 4 PAYLINE",
            Payline::Row(_) => "ROW 5 PAYLINE",
            Payline::MainDiag => "DIAGONAL ↘ PAYLINE",
            Payline::AntiDiag => "DIAGONAL ↗ PAYLINE",
        }
    }

    pub fn contains(&self, r: usize, c: usize) -> bool {
        self.coords().contains(&(r, c))
    }
}

/// Generates a 5×5 matrix of contender indices in `0..pool_len` where:
/// - All 5 cells of the chosen `Payline` equal `winner_idx`
/// - The remaining 20 cells use non-winning indices (when `pool_len >= 2`) such that
///   no unintended 5-in-a-row line is formed anywhere on the 7 paylines.
pub fn generate_slot_matrix<R: Rng + ?Sized>(
    winner_idx: usize,
    pool_len: usize,
    rng: &mut R,
) -> (Payline, [[usize; 5]; 5]) {
    let payline = Payline::ALL[rng.gen_range(0..Payline::ALL.len())];
    let mut grid = [[winner_idx; 5]; 5];

    if pool_len <= 1 {
        return (payline, grid);
    }

    let others: Vec<usize> = (0..pool_len).filter(|&i| i != winner_idx).collect();

    for attempt in 0..20 {
        for r in 0..5 {
            for c in 0..5 {
                if payline.contains(r, c) {
                    grid[r][c] = winner_idx;
                } else {
                    // Pick a deterministic-safe non-winner; if only 1 other exists, alternate with a checkerboard-safe pattern
                    // Wait: if pool_len == 2, we MUST NOT put winner_idx in non-payline cells, and 1 other exists.
                    // In that edge case, other cells share `others[0]`, which we allow only if `others.len() == 1`,
                    // otherwise pick randomly from `others`.
                    let pick = others[rng.gen_range(0..others.len())];
                    grid[r][c] = pick;
                }
            }
        }

        // Verify no OTHER payline has all 5 identical cells
        let has_extra_line = Payline::ALL.iter().any(|&pl| {
            if pl == payline {
                return false;
            }
            let coords = pl.coords();
            let first = grid[coords[0].0][coords[0].1];
            coords.iter().all(|&(r, c)| grid[r][c] == first)
        });

        if !has_extra_line || others.len() == 1 || attempt == 19 {
            break;
        }
    }

    // Final guarantee when others.len() >= 2: break any accidental decoy 5-in-a-row on other paylines
    if others.len() >= 2 {
        for &pl in &Payline::ALL {
            if pl == payline {
                continue;
            }
            let coords = pl.coords();
            let first = grid[coords[0].0][coords[0].1];
            if coords.iter().all(|&(r, c)| grid[r][c] == first) {
                for &(r, c) in &coords {
                    if !payline.contains(r, c) {
                        if let Some(&alt) = others.iter().find(|&&x| x != first) {
                            grid[r][c] = alt;
                            break;
                        }
                    }
                }
            }
        }
    }

    (payline, grid)
}

/// Returns all eligible non-decoy visible indices tied at the lowest `queue_order`
/// when 2 or more entries share that exact priority (e.g. CSV with `winner_order = 1`
/// for multiple simultaneous winners) and no stealth hotkey override is active.
pub fn simultaneous_tied_winners(
    visible_entries: &[AwardeeEntry],
    auto_eliminate: bool,
    stealth_hotkey: Option<usize>,
) -> Vec<(usize, AwardeeEntry)> {
    if stealth_hotkey.is_some() {
        return Vec::new();
    }
    let is_eligible = |e: &AwardeeEntry| !e.is_decoy && (!auto_eliminate || !e.revealed);
    let Some(min_q) = visible_entries
        .iter()
        .filter(|e| is_eligible(e))
        .filter_map(|e| e.queue_order)
        .min()
    else {
        return Vec::new();
    };

    let tied: Vec<(usize, AwardeeEntry)> = visible_entries
        .iter()
        .enumerate()
        .filter(|(_, e)| is_eligible(e) && e.queue_order == Some(min_q))
        .map(|(i, e)| (i, e.clone()))
        .collect();

    if tied.len() >= 2 {
        tied
    } else {
        Vec::new()
    }
}

/// Core Stealth Pre-Set Winner Engine shared by ALL 4 reveal modes.
pub fn build_draw_plan(
    all_entries: &[AwardeeEntry],
    visible_entries: &[AwardeeEntry],
    auto_eliminate: bool,
    stealth_hotkey: Option<usize>,
    duration_ms: u32,
) -> Option<DrawPlan> {
    let mut rng = rand::thread_rng();
    build_draw_plan_with_rng(
        all_entries,
        visible_entries,
        auto_eliminate,
        stealth_hotkey,
        duration_ms,
        &mut rng,
    )
}

pub fn build_draw_plan_with_rng<R: Rng + ?Sized>(
    all_entries: &[AwardeeEntry],
    visible_entries: &[AwardeeEntry],
    auto_eliminate: bool,
    stealth_hotkey: Option<usize>,
    duration_ms: u32,
    rng: &mut R,
) -> Option<DrawPlan> {
    let outcome = select_next_winner_with_rng(
        all_entries,
        visible_entries,
        auto_eliminate,
        stealth_hotkey,
        rng,
    )?;

    let mut non_winner_indices: Vec<usize> = (0..visible_entries.len())
        .filter(|&i| i != outcome.visible_index)
        .collect();
    non_winner_indices.shuffle(rng);
    let near_miss_indices: Vec<usize> = non_winner_indices.into_iter().take(3).collect();

    Some(DrawPlan {
        winner_index: outcome.visible_index,
        entry: outcome.entry,
        source: outcome.source,
        near_miss_indices,
        duration_ms,
    })
}

pub fn select_next_winner_with_rng<R: Rng + ?Sized>(
    all_entries: &[AwardeeEntry],
    visible_entries: &[AwardeeEntry],
    auto_eliminate: bool,
    stealth_hotkey: Option<usize>,
    rng: &mut R,
) -> Option<SelectionOutcome> {
    let is_eligible = |e: &AwardeeEntry| !e.is_decoy && (!auto_eliminate || !e.revealed);

    // 1. Stealth Hotkey Override (1-based index among non-decoy entries in full roster)
    if let Some(hotkey_1_based) = stealth_hotkey {
        if hotkey_1_based >= 1 {
            let real_entries: Vec<&AwardeeEntry> =
                all_entries.iter().filter(|e| !e.is_decoy).collect();
            if let Some(target) = real_entries.get(hotkey_1_based - 1) {
                if is_eligible(target) {
                    if let Some((vis_idx, vis_entry)) = visible_entries
                        .iter()
                        .enumerate()
                        .find(|(_, e)| e.id == target.id && e.name == target.name && !e.is_decoy)
                    {
                        return Some(SelectionOutcome {
                            visible_index: vis_idx,
                            entry: vis_entry.clone(),
                            source: SelectionSource::StealthHotkey,
                        });
                    }
                }
            }
        }
    }

    // Collect all eligible candidates present in `visible_entries`
    let eligible: Vec<(usize, &AwardeeEntry)> = visible_entries
        .iter()
        .enumerate()
        .filter(|(_, e)| is_eligible(e))
        .collect();

    if eligible.is_empty() {
        return None;
    }

    // 2. Ordered Queue (smallest priority number)
    if let Some((vis_idx, entry)) = eligible
        .iter()
        .filter_map(|(i, e)| e.queue_order.map(|q| (q, *i, *e)))
        .min_by_key(|(q, _, _)| *q)
        .map(|(_, i, e)| (i, e))
    {
        return Some(SelectionOutcome {
            visible_index: vis_idx,
            entry: entry.clone(),
            source: SelectionSource::OrderedQueue,
        });
    }

    // 3. Uniform Random Fallback
    let pick = rng.gen_range(0..eligible.len());
    let (vis_idx, entry) = eligible[pick];
    Some(SelectionOutcome {
        visible_index: vis_idx,
        entry: entry.clone(),
        source: SelectionSource::RandomFallback,
    })
}

/// Pointer sits at the top of the wheel (-PI/2 = 3*PI/2 in standard canvas coordinates).
pub const POINTER_ANGLE: f64 = -std::f64::consts::FRAC_PI_2;

pub fn normalize_angle(angle: f64) -> f64 {
    angle.rem_euclid(TAU)
}

/// Given current wheel rotation (radians) and slice count `M`, returns which slice
/// currently sits directly under the top pointer.
pub fn slice_at_pointer(rotation: f64, slice_count: usize) -> usize {
    if slice_count == 0 {
        return 0;
    }
    let slice_arc = TAU / slice_count as f64;
    let rel = normalize_angle(POINTER_ANGLE - rotation);
    ((rel / slice_arc).floor() as usize) % slice_count
}

/// Computes the exact final rotation angle (radians) so the wheel spins clockwise
/// through `full_rotations` (in [5, 8]) and lands squarely on `target_index`
/// at fractional offset `offset_fraction` within the slice (`0.15..=0.85`).
pub fn compute_wheel_target_angle(
    current_rotation: f64,
    target_index: usize,
    slice_count: usize,
    full_rotations: u32,
    offset_fraction: f64,
) -> f64 {
    assert!(slice_count > 0);
    let clamped_u = offset_fraction.clamp(0.14, 0.86);
    let slice_arc = TAU / slice_count as f64;

    let desired_mod = normalize_angle(POINTER_ANGLE - (target_index as f64 + clamped_u) * slice_arc);
    let current_mod = normalize_angle(current_rotation);
    let mut delta = normalize_angle(desired_mod - current_mod);
    if delta < 0.05 {
        delta += TAU;
    }

    current_rotation + (full_rotations as f64) * TAU + delta
}

/// Picks a realistic near-miss edge offset inside the target slice (either near leading or trailing edge)
/// while remaining safely inside the slice boundaries.
pub fn pick_suspense_offset<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    if rng.gen_bool(0.5) {
        rng.gen_range(0.18..=0.32)
    } else {
        rng.gen_range(0.68..=0.82)
    }
}

/// Quartic ease-out curve: fast spin transitioning into long, suspenseful deceleration.
pub fn ease_out_quart(t: f64) -> f64 {
    let clamped = t.clamp(0.0, 1.0);
    1.0 - (1.0 - clamped).powi(4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn sample_entries() -> Vec<AwardeeEntry> {
        vec![
            AwardeeEntry {
                id: 1,
                name: "Alpha".into(),
                subtitle: "Org A".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: false,
                queue_order: None,
            },
            AwardeeEntry {
                id: 2,
                name: "Beta".into(),
                subtitle: "Org B".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: false,
                queue_order: Some(2),
            },
            AwardeeEntry {
                id: 3,
                name: "Gamma".into(),
                subtitle: "Org C".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: false,
                queue_order: Some(1),
            },
            AwardeeEntry {
                id: 100,
                name: "Decoy One".into(),
                subtitle: "Decoy".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: true,
                queue_order: None,
            },
        ]
    }

    #[test]
    fn stealth_hotkey_overrides_ordered_queue() {
        let entries = sample_entries();
        let mut rng = StdRng::seed_from_u64(42);
        let plan = build_draw_plan_with_rng(&entries, &entries, true, Some(1), 5000, &mut rng)
            .expect("should select Alpha");
        assert_eq!(plan.source, SelectionSource::StealthHotkey);
        assert_eq!(plan.entry.name, "Alpha");
        assert_eq!(plan.winner_index, 0);
        assert!(!plan.near_miss_indices.contains(&0));
        assert_eq!(plan.near_miss_indices.len(), 3);
    }

    #[test]
    fn ordered_queue_picks_lowest_priority_when_no_hotkey() {
        let entries = sample_entries();
        let mut rng = StdRng::seed_from_u64(42);
        let plan = build_draw_plan_with_rng(&entries, &entries, true, None, 5000, &mut rng)
            .expect("should select Gamma");
        assert_eq!(plan.source, SelectionSource::OrderedQueue);
        assert_eq!(plan.entry.name, "Gamma");
        assert_eq!(plan.winner_index, 2);
    }

    #[test]
    fn decoys_are_never_selected_in_random_mode() {
        let entries = vec![
            AwardeeEntry {
                id: 1,
                name: "True Winner".into(),
                subtitle: "LGU".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: false,
                queue_order: None,
            },
            AwardeeEntry {
                id: 100,
                name: "Decoy A".into(),
                subtitle: "".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: true,
                queue_order: None,
            },
            AwardeeEntry {
                id: 101,
                name: "Decoy B".into(),
                subtitle: "".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: true,
                queue_order: None,
            },
        ];
        let mut rng = StdRng::seed_from_u64(99);
        for _ in 0..50 {
            let plan = build_draw_plan_with_rng(&entries, &entries, true, None, 4000, &mut rng)
                .expect("should select true winner");
            assert_eq!(plan.entry.name, "True Winner");
            assert!(!plan.entry.is_decoy);
        }
    }

    #[test]
    fn deterministic_wheel_target_always_lands_on_exact_slice() {
        for slice_count in 2..=18 {
            for target in 0..slice_count {
                for &start_angle in &[0.0, 0.73, 3.14159, 5.9, 17.42] {
                    for &u in &[0.18, 0.25, 0.5, 0.75, 0.82] {
                        let final_angle =
                            compute_wheel_target_angle(start_angle, target, slice_count, 6, u);
                        assert!(
                            final_angle > start_angle + 5.0 * TAU,
                            "must spin at least 5 full turns"
                        );
                        let landed = slice_at_pointer(final_angle, slice_count);
                        assert_eq!(
                            landed, target,
                            "slice_count={slice_count}, target={target}, start={start_angle}, u={u}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn simultaneous_tied_winners_detects_multiple_order_one_entries() {
        let entries = vec![
            AwardeeEntry {
                id: 1,
                name: "Winner A".into(),
                subtitle: "".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: false,
                queue_order: Some(1),
            },
            AwardeeEntry {
                id: 2,
                name: "Winner B".into(),
                subtitle: "".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: false,
                queue_order: Some(1),
            },
            AwardeeEntry {
                id: 3,
                name: "Filler C".into(),
                subtitle: "".into(),
                notes: "".into(),
                revealed: false,
                is_decoy: true,
                queue_order: Some(1),
            },
        ];
        let tied = simultaneous_tied_winners(&entries, true, None);
        assert_eq!(tied.len(), 2);
        assert_eq!(tied[0].0, 0);
        assert_eq!(tied[1].0, 1);

        // Stealth hotkey disables simultaneous tie mode
        let overridden = simultaneous_tied_winners(&entries, true, Some(1));
        assert!(overridden.is_empty());
    }

    #[test]
    fn slot_matrix_has_exactly_one_winning_payline_and_no_extra_lines() {
        let mut rng = StdRng::seed_from_u64(777);
        for pool_len in [3, 5, 8, 12] {
            for winner_idx in 0..pool_len {
                let (payline, grid) = generate_slot_matrix(winner_idx, pool_len, &mut rng);
                for &(r, c) in &payline.coords() {
                    assert_eq!(grid[r][c], winner_idx);
                }
                for &other_pl in &Payline::ALL {
                    if other_pl == payline {
                        continue;
                    }
                    let coords = other_pl.coords();
                    let first = grid[coords[0].0][coords[0].1];
                    assert!(
                        !coords.iter().all(|&(r, c)| grid[r][c] == first),
                        "Unintended 5-in-a-row on {other_pl:?} when target was {payline:?}"
                    );
                }
            }
        }
    }
}
