use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AwardeeEntry {
    pub id: usize,
    pub name: String,
    pub subtitle: String,
    pub notes: String,
    pub revealed: bool,
    pub is_decoy: bool,
    pub queue_order: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AwardCategory {
    pub id: String,
    pub certificate_label: String,
    pub title: String,
    pub is_custom: bool,
    pub single_winner_decoy: bool,
    pub entries: Vec<AwardeeEntry>,
}

fn entry(id: usize, name: &str, subtitle: &str, notes: &str) -> AwardeeEntry {
    AwardeeEntry {
        id,
        name: name.to_string(),
        subtitle: subtitle.to_string(),
        notes: notes.to_string(),
        revealed: false,
        is_decoy: false,
        queue_order: None,
    }
}

fn decoy(id: usize, name: &str, subtitle: &str) -> AwardeeEntry {
    AwardeeEntry {
        id,
        name: name.to_string(),
        subtitle: subtitle.to_string(),
        notes: "Visual decoy for single-winner suspense".to_string(),
        revealed: false,
        is_decoy: true,
        queue_order: None,
    }
}

fn lgu_decoys(start_id: usize, exclude_name: &str) -> Vec<AwardeeEntry> {
    let pool = [
        ("Rochelyn C. Bautista", "PESO Manager, LGU Abulug"),
        ("Encarnacion C. Abana", "PESO Manager, LGU Iguig"),
        ("Jocelyn D. Baldiviso", "PESO Manager, LGU Sta. Teresita"),
        ("Ricky C. Burac", "PESO Manager, LGU Amulung"),
        ("Glennah Marie F. Fuertes", "PESO Manager, LGU Sanchez Mira"),
        ("Leilanie R. Dela Cruz", "PESO Manager, LGU Sta. Ana"),
        ("Jeffrey L. Salmon", "PESO Manager, LGU Claveria"),
        ("Carlina Joy N. Viernes", "PESO Manager, LGU Tuguegarao City"),
    ];
    pool.iter()
        .filter(|(n, _)| *n != exclude_name)
        .take(6)
        .enumerate()
        .map(|(i, (n, s))| decoy(start_id + i, n, s))
        .collect()
}

fn institutional_decoys(start_id: usize, exclude_name: &str) -> Vec<AwardeeEntry> {
    let pool = [
        ("Department of Migrant Workers (DMW)", "Institutional Partner"),
        (
            "Department of Information and Communications Technology (DICT)",
            "Institutional Partner",
        ),
        ("Cagayan Economic Zone Authority (CEZA)", "Regional Partner"),
        ("Philippine Statistics Authority (PSA)", "National Agency Partner"),
        ("Social Security System (SSS)", "National Agency Partner"),
        ("National Bureau of Investigation (NBI)", "National Agency Partner"),
        ("Provincial Health Office (PGC)", "Provincial Partner"),
    ];
    pool.iter()
        .filter(|(n, _)| *n != exclude_name)
        .take(6)
        .enumerate()
        .map(|(i, (n, s))| decoy(start_id + i, n, s))
        .collect()
}

fn education_decoys(start_id: usize, exclude_name: &str) -> Vec<AwardeeEntry> {
    let pool = [
        ("Jeffrey L. Salmon", "LGU Claveria — Career Guidance Partner"),
        ("Mildred A. Aguinaldo", "LGU Sta. Praxedes — Career Guidance Partner"),
        ("Emirose P. Madriaga", "LGU Enrile — Career Guidance Partner"),
        ("Carlina Joy N. Viernes", "LGU Tuguegarao City — Career Guidance Partner"),
        ("Julius S. Addatu", "LGU Calayan — Career Guidance Partner"),
        ("Angelyn B. Cusipag", "LGU Peñablanca — Career Guidance Partner"),
    ];
    pool.iter()
        .filter(|(n, _)| *n != exclude_name)
        .take(6)
        .enumerate()
        .map(|(i, (n, s))| decoy(start_id + i, n, s))
        .collect()
}

/// Pre-loaded dataset: 14 Award Categories (13 official + 1 Custom/Ad-Hoc)
/// from the Cagayan Employment Partners Summit Awarding Ceremony.
pub fn default_categories() -> Vec<AwardCategory> {
    let mut top_jobseeker = vec![entry(
        1,
        "Joena C. Alariao",
        "PESO Manager, LGU Camalaniugan",
        "Single-winner awardee — Top Jobseeker Award",
    )];
    top_jobseeker.extend(lgu_decoys(100, "Joena C. Alariao"));

    let mut pioneering = vec![entry(
        1,
        "Joena C. Alariao",
        "PESO Manager, LGU Camalaniugan",
        "Single-winner awardee — Pioneering Partnership Award",
    )];
    pioneering.extend(lgu_decoys(100, "Joena C. Alariao"));

    let mut cg_bridge = vec![entry(
        1,
        "Ma. Aleli M. Mabborang",
        "Guidance Counselor, Department of Education",
        "Single-winner awardee — Career Guidance Bridge Award",
    )];
    cg_bridge.extend(education_decoys(100, "Ma. Aleli M. Mabborang"));

    let mut national_partner = vec![entry(
        1,
        "Department of Labor and Employment (DOLE)",
        "National Partner",
        "Single-winner awardee — Certificate of Recognition (National Partner)",
    )];
    national_partner.extend(institutional_decoys(
        100,
        "Department of Labor and Employment (DOLE)",
    ));

    let mut tipid = vec![entry(
        1,
        "Michelle A. Dela Cruz",
        "PESO Manager, LGU Gattaran",
        "Single-winner awardee — Tipid Attendance Award",
    )];
    tipid.extend(lgu_decoys(100, "Michelle A. Dela Cruz"));

    vec![
        AwardCategory {
            id: "consistent-partner".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Consistent Partner Award".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Cagayan Economic Zone Authority (CEZA)", "Institutional Partner", "Consistent Partner Awardee #1"),
                entry(2, "National Bureau of Investigation (NBI)", "National Agency Partner", "Consistent Partner Awardee #2"),
                entry(3, "Social Security System (SSS)", "National Agency Partner", "Consistent Partner Awardee #3"),
                entry(4, "Fil-Gulf Manpower & General Services, Inc.", "Private Sector Partner", "Consistent Partner Awardee #4"),
            ],
        },
        AwardCategory {
            id: "on-the-spot-hiring-champion".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "On-the-Spot Hiring Champion Award".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Staff Search Asia Service Cooperative", "Employer Partner", "On-the-Spot Hiring Champion #1"),
                entry(2, "Baker’s Percent Bakery Corporation", "Employer Partner", "On-the-Spot Hiring Champion #2"),
            ],
        },
        AwardCategory {
            id: "early-bird-partner".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Early Bird Partner Award".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Cougar Integrated Security Training Center Inc.", "Training & Employer Partner", "Early Bird Partner #1"),
                entry(2, "1st Northern International Placement, Inc.", "Placement Partner", "Early Bird Partner #2"),
                entry(3, "Philippine Statistics Authority (PSA)", "National Agency Partner", "Early Bird Partner #3"),
            ],
        },
        AwardCategory {
            id: "top-jobseeker".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Top Jobseeker Award".into(),
            is_custom: false,
            single_winner_decoy: true,
            entries: top_jobseeker,
        },
        AwardCategory {
            id: "pioneering-partnership".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Pioneering Partnership Award".into(),
            is_custom: false,
            single_winner_decoy: true,
            entries: pioneering,
        },
        AwardCategory {
            id: "partnership-and-support".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Partnership and Support Award".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Rochelyn C. Bautista", "PESO Manager, LGU Abulug", "LGU Partner — Abulug"),
                entry(2, "Encarnacion C. Abana", "PESO Manager, LGU Iguig", "LGU Partner — Iguig"),
                entry(3, "Joena C. Alariao", "PESO Manager, LGU Camalaniugan", "LGU Partner — Camalaniugan"),
                entry(4, "Jocelyn D. Baldiviso", "PESO Manager, LGU Sta. Teresita", "LGU Partner — Sta. Teresita"),
                entry(5, "Ricky C. Burac", "PESO Manager, LGU Amulung", "LGU Partner — Amulung"),
                entry(6, "Glennah Marie F. Fuertes", "PESO Manager, LGU Sanchez Mira", "LGU Partner — Sanchez Mira"),
                entry(7, "Michelle A. Dela Cruz", "PESO Manager, LGU Gattaran", "LGU Partner — Gattaran"),
                entry(8, "Leilanie R. Dela Cruz", "PESO Manager, LGU Sta. Ana", "LGU Partner — Sta. Ana"),
            ],
        },
        AwardCategory {
            id: "career-guidance-partnership".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Career Guidance Partnership Award".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Jeffrey L. Salmon", "LGU Claveria", "Career Guidance Partner — Claveria"),
                entry(2, "Mildred A. Aguinaldo", "LGU Sta. Praxedes", "Career Guidance Partner — Sta. Praxedes"),
                entry(3, "Nelia B. Dannug", "LGU Sto. Niño", "Career Guidance Partner — Sto. Niño"),
                entry(4, "Ricky C. Burac", "LGU Amulung", "Career Guidance Partner — Amulung"),
                entry(5, "Emirose P. Madriaga", "LGU Enrile", "Career Guidance Partner — Enrile"),
                entry(6, "Carlina Joy N. Viernes", "LGU Tuguegarao City", "Career Guidance Partner — Tuguegarao City"),
                entry(7, "Julius S. Addatu", "LGU Calayan", "Career Guidance Partner — Calayan"),
                entry(8, "Joena C. Alariao", "LGU Camalaniugan", "Career Guidance Partner — Camalaniugan"),
                entry(9, "Angelyn B. Cusipag", "LGU Peñablanca", "Career Guidance Partner — Peñablanca"),
            ],
        },
        AwardCategory {
            id: "career-guidance-bridge".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Career Guidance Bridge Award".into(),
            is_custom: false,
            single_winner_decoy: true,
            entries: cg_bridge,
        },
        AwardCategory {
            id: "consistent-on-the-spot-hiring".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Consistent On-the-Spot Hiring Award".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Staff Search Asia Service Cooperative", "Employer Partner", "Consistent HOTS #1"),
                entry(2, "Baker’s Percent Bakery Corporation", "Employer Partner", "Consistent HOTS #2"),
                entry(3, "Sanford Marketing Corporation (Savemore)", "Employer Partner", "Consistent HOTS #3"),
                entry(4, "Supervalue, Inc. (SM Supermarket)", "Employer Partner", "Consistent HOTS #4"),
                entry(5, "Center for Agriculture and Rural Development, Inc.", "Employer Partner", "Consistent HOTS #5"),
                entry(6, "Negros Women for Tomorrow Foundation", "Employer Partner", "Consistent HOTS #6"),
                entry(7, "Cougar Integrated Security Training Center Inc.", "Employer Partner", "Consistent HOTS #7"),
                entry(8, "BDO Unibank", "Employer Partner", "Consistent HOTS #8"),
                entry(9, "Northern Glory Marketing – Unilab Distributor", "Employer Partner", "Consistent HOTS #9"),
            ],
        },
        AwardCategory {
            id: "institutional-partners".into(),
            certificate_label: "Certificate of Appreciation".into(),
            title: "Certificate of Appreciation — Institutional Partners".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Department of Migrant Workers (DMW)", "Institutional Partner", "Institutional Partner #1"),
                entry(2, "Department of Information and Communications Technology (DICT)", "Institutional Partner", "Institutional Partner #2"),
                entry(3, "Provincial Health Office (PGC)", "Provincial Government of Cagayan", "Institutional Partner #3"),
                entry(4, "Robinsons Place Tuguegarao", "Venue & Commercial Partner", "Institutional Partner #4"),
                entry(5, "Office of the Provincial Agriculture (PGC)", "Provincial Government of Cagayan", "Institutional Partner #5"),
            ],
        },
        AwardCategory {
            id: "national-partner".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Certificate of Recognition — National Partner".into(),
            is_custom: false,
            single_winner_decoy: true,
            entries: national_partner,
        },
        AwardCategory {
            id: "compliance-award".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Compliance Award".into(),
            is_custom: false,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "Alorica Teleservices, Inc.", "Compliant Employer Partner", "Compliance Awardee #1"),
                entry(2, "Everise Philippines", "Compliant Employer Partner", "Compliance Awardee #2"),
                entry(3, "Staff Search Asia Service Cooperative", "Compliant Employer Partner", "Compliance Awardee #3"),
                entry(4, "Baker’s Percent Bakery Corporation", "Compliant Employer Partner", "Compliance Awardee #4"),
                entry(5, "HC Consumer Finance Philippines, Inc. (Home Credit)", "Compliant Employer Partner", "Compliance Awardee #5"),
                entry(6, "Center for Agriculture and Rural Development, Inc.", "Compliant Employer Partner", "Compliance Awardee #6"),
                entry(7, "Cougar Integrated Security Training Center Inc.", "Compliant Employer Partner", "Compliance Awardee #7"),
            ],
        },
        AwardCategory {
            id: "tipid-attendance".into(),
            certificate_label: "Certificate of Recognition".into(),
            title: "Tipid Attendance Award".into(),
            is_custom: false,
            single_winner_decoy: true,
            entries: tipid,
        },
        AwardCategory {
            id: "custom-adhoc".into(),
            certificate_label: "Special Award".into(),
            title: "Custom / Ad-Hoc List".into(),
            is_custom: true,
            single_winner_decoy: false,
            entries: vec![
                entry(1, "LGU Tuguegarao City", "PESO Partner", "Sample custom entry"),
                entry(2, "LGU Aparri", "PESO Partner", "Sample custom entry"),
                entry(3, "LGU Lal-lo", "PESO Partner", "Sample custom entry"),
                entry(4, "LGU Gonzaga", "PESO Partner", "Sample custom entry"),
            ],
        },
    ]
}

/// Parse bulk lines ("Name | Subtitle | Optional Note" or plain "Name") into entries.
pub fn parse_bulk_lines(raw: &str) -> Vec<AwardeeEntry> {
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .enumerate()
        .map(|(idx, line)| {
            let mut parts = line.split('|').map(str::trim);
            let name = parts.next().unwrap_or("").to_string();
            let subtitle = parts.next().unwrap_or("").to_string();
            let notes = parts.next().unwrap_or("").to_string();
            AwardeeEntry {
                id: idx + 1,
                name,
                subtitle,
                notes,
                revealed: false,
                is_decoy: false,
                queue_order: None,
            }
        })
        .collect()
}

/// Serialize non-decoy entries back to editable bulk text.
pub fn format_entries_as_bulk(entries: &[AwardeeEntry]) -> String {
    entries
        .iter()
        .filter(|e| !e.is_decoy)
        .map(|e| {
            if !e.notes.is_empty() && !e.subtitle.is_empty() {
                format!("{} | {} | {}", e.name, e.subtitle, e.notes)
            } else if !e.subtitle.is_empty() {
                format!("{} | {}", e.name, e.subtitle)
            } else {
                e.name.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Sample downloadable CSV template for bulk participant + winner/filler import.
pub const CSV_TEMPLATE: &str = "\
name,subtitle,notes,role,winner_order
Joena C. Alariao,\"PESO Manager, LGU Camalaniugan\",Top Jobseeker Awardee,winner,1
Michelle A. Dela Cruz,\"PESO Manager, LGU Gattaran\",Second Preset Winner,winner,2
Rochelyn C. Bautista,\"PESO Manager, LGU Abulug\",Eligible winner (not pre-queued),winner,
Encarnacion C. Abana,\"PESO Manager, LGU Iguig\",Visual filler on wheel/cards,filler,
Jocelyn D. Baldiviso,\"PESO Manager, LGU Sta. Teresita\",Visual filler on wheel/cards,filler,
Ricky C. Burac,\"PESO Manager, LGU Amulung\",Visual filler on wheel/cards,filler,
";

/// Parse a CSV string (`name,subtitle,notes,role,winner_order`) into `AwardeeEntry` items.
/// - `role` accepts `winner` (default) or `filler` / `decoy` (visual filler, never wins).
/// - `winner_order` (optional positive integer) automatically pre-sets `queue_order` (`Q1`, `Q2`, ...)
///   for non-filler entries.
pub fn parse_csv_roster(raw: &str) -> Vec<AwardeeEntry> {
    let cleaned = raw.trim_start_matches('\u{FEFF}');
    let mut entries = Vec::new();
    let mut next_id = 1_usize;

    for (row_idx, line) in cleaned.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols = parse_csv_row(trimmed);
        let name = cols.first().map(|s| s.trim()).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        // Skip header row if present
        if row_idx == 0 && name.eq_ignore_ascii_case("name") {
            continue;
        }

        let subtitle = cols.get(1).map(|s| s.trim()).unwrap_or("").to_string();
        let notes = cols.get(2).map(|s| s.trim()).unwrap_or("").to_string();
        let role_raw = cols.get(3).map(|s| s.trim()).unwrap_or("winner");
        let is_decoy = role_raw.eq_ignore_ascii_case("filler")
            || role_raw.eq_ignore_ascii_case("decoy");

        let queue_order = if is_decoy {
            None
        } else {
            cols.get(4)
                .and_then(|s| s.trim().parse::<usize>().ok())
                .filter(|&n| n > 0)
        };

        entries.push(AwardeeEntry {
            id: next_id,
            name: name.to_string(),
            subtitle,
            notes,
            revealed: false,
            is_decoy,
            queue_order,
        });
        next_id += 1;
    }

    entries
}

fn parse_csv_row(line: &str) -> Vec<String> {
    let mut cols = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == ',' {
            cols.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    cols.push(cur);
    cols
}

/// Stable-sort entries by pre-set queue priority on demand:
/// 1. Queued winners (`Q1`, `Q2`, ... ascending; ties keep original relative order)
/// 2. Unqueued eligible winners
/// 3. Visual fillers / decoys
pub fn sort_entries_by_queue(entries: &mut [AwardeeEntry]) {
    entries.sort_by_key(|e| {
        if e.is_decoy {
            (2_u8, usize::MAX)
        } else if let Some(q) = e.queue_order {
            (0_u8, q)
        } else {
            (1_u8, usize::MAX)
        }
    });
}

/// Official-inspired inline SVG seal for Province of Cagayan (can be swapped via Operator Drawer).
pub const CAGAYAN_SEAL_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120" role="img" aria-label="Province of Cagayan Seal">
  <defs>
    <linearGradient id="cgGold" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#FFE07A"/>
      <stop offset="50%" stop-color="#F4C430"/>
      <stop offset="100%" stop-color="#B8860B"/>
    </linearGradient>
    <radialGradient id="cgBlue" cx="50%" cy="40%" r="60%">
      <stop offset="0%" stop-color="#1B56B8"/>
      <stop offset="100%" stop-color="#06255C"/>
    </radialGradient>
  </defs>
  <circle cx="60" cy="60" r="57" fill="url(#cgGold)" stroke="#06255C" stroke-width="3"/>
  <circle cx="60" cy="60" r="48" fill="url(#cgBlue)" stroke="#FFE07A" stroke-width="2"/>
  <circle cx="60" cy="60" r="34" fill="#FFFFFF" stroke="#F4C430" stroke-width="2"/>
  <path d="M36 66 Q48 54 60 64 T84 62 L84 78 Q60 90 36 78 Z" fill="#0B3D91"/>
  <circle cx="60" cy="48" r="10" fill="#F4C430"/>
  <path d="M60 32 L63 40 L60 38 L57 40 Z M76 48 L68 51 L70 48 L68 45 Z M44 48 L52 45 L50 48 L52 51 Z" fill="#CE1126"/>
  <text x="60" y="21" text-anchor="middle" font-size="8.2" font-weight="800" fill="#FFE07A" font-family="Segoe UI, sans-serif">PROVINCE OF</text>
  <text x="60" y="105" text-anchor="middle" font-size="9.5" font-weight="900" fill="#FFE07A" font-family="Segoe UI, sans-serif">CAGAYAN</text>
</svg>"##;

/// Official-inspired inline SVG seal for PESO PG Cagayan (can be swapped via Operator Drawer).
pub const PESO_SEAL_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120" role="img" aria-label="PESO Province of Cagayan Seal">
  <defs>
    <linearGradient id="pesoGold" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#FFE07A"/>
      <stop offset="50%" stop-color="#F4C430"/>
      <stop offset="100%" stop-color="#B8860B"/>
    </linearGradient>
  </defs>
  <circle cx="60" cy="60" r="57" fill="url(#pesoGold)" stroke="#0B3D91" stroke-width="3"/>
  <circle cx="60" cy="60" r="48" fill="#CE1126" stroke="#FFE07A" stroke-width="2"/>
  <circle cx="60" cy="60" r="35" fill="#0B3D91" stroke="#FFFFFF" stroke-width="2"/>
  <polygon points="60,30 66,46 83,46 69,56 75,72 60,62 45,72 51,56 37,46 54,46" fill="#F4C430"/>
  <text x="60" y="21" text-anchor="middle" font-size="8.2" font-weight="900" fill="#FFFFFF" font-family="Segoe UI, sans-serif">PESO CAGAYAN</text>
  <text x="60" y="105" text-anchor="middle" font-size="7.2" font-weight="800" fill="#FFE07A" font-family="Segoe UI, sans-serif">EMPLOYMENT SERVICE</text>
</svg>"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dataset_has_14_categories_and_expected_counts() {
        let cats = default_categories();
        assert_eq!(cats.len(), 14);
        assert_eq!(cats[0].title, "Consistent Partner Award");
        assert_eq!(cats[0].entries.len(), 4);
        assert_eq!(cats[3].title, "Top Jobseeker Award");
        assert!(cats[3].single_winner_decoy);
        assert_eq!(cats[3].entries.iter().filter(|e| !e.is_decoy).count(), 1);
        assert!(cats[3].entries.iter().filter(|e| e.is_decoy).count() >= 5);
        assert_eq!(cats[13].title, "Custom / Ad-Hoc List");
        assert!(cats[13].is_custom);
    }

    #[test]
    fn bulk_parser_handles_plain_and_piped_lines() {
        let parsed = parse_bulk_lines("Alpha Corp\nBeta Inc | Employer Partner | VIP Note\n\n");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "Alpha Corp");
        assert_eq!(parsed[0].subtitle, "");
        assert_eq!(parsed[1].name, "Beta Inc");
        assert_eq!(parsed[1].subtitle, "Employer Partner");
        assert_eq!(parsed[1].notes, "VIP Note");
    }

    #[test]
    fn csv_parser_imports_winners_presets_and_fillers() {
        let csv = "\u{FEFF}name,subtitle,notes,role,winner_order\n\
                   \"Alariao, Joena C.\",\"PESO Manager, LGU Camalaniugan\",Top Award,winner,1\n\
                   \"Dela Cruz, Michelle\",LGU Gattaran,,winner,\n\
                   Filler One,LGU Abulug,Visual only,filler,3\n\
                   Filler Two,LGU Iguig,,decoy,\n";
        let parsed = parse_csv_roster(csv);
        assert_eq!(parsed.len(), 4);

        assert_eq!(parsed[0].name, "Alariao, Joena C.");
        assert_eq!(parsed[0].subtitle, "PESO Manager, LGU Camalaniugan");
        assert!(!parsed[0].is_decoy);
        assert_eq!(parsed[0].queue_order, Some(1));

        assert!(!parsed[1].is_decoy);
        assert_eq!(parsed[1].queue_order, None);

        assert!(parsed[2].is_decoy);
        assert_eq!(parsed[2].queue_order, None);

        assert!(parsed[3].is_decoy);
        assert_eq!(parsed[3].queue_order, None);
    }

    #[test]
    fn csv_retains_uploaded_order_and_sort_by_queue_orders_stably() {
        let csv = "name,subtitle,notes,role,winner_order\n\
                   Filler First,,,filler,\n\
                   Winner Two,,,winner,2\n\
                   Unqueued Winner,,,winner,\n\
                   Winner One A,,,winner,1\n\
                   Winner One B,,,winner,1\n";
        let mut parsed = parse_csv_roster(csv);
        // Upload retains exact CSV order
        let names_raw: Vec<&str> = parsed.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names_raw,
            vec![
                "Filler First",
                "Winner Two",
                "Unqueued Winner",
                "Winner One A",
                "Winner One B"
            ]
        );

        // Explicit Sort by Queue # orders Q1 (stable), Q2, unqueued winners, fillers
        sort_entries_by_queue(&mut parsed);
        let names_sorted: Vec<&str> = parsed.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names_sorted,
            vec![
                "Winner One A",
                "Winner One B",
                "Winner Two",
                "Unqueued Winner",
                "Filler First"
            ]
        );
    }

    #[test]
    fn csv_template_parses_cleanly() {
        let parsed = parse_csv_roster(CSV_TEMPLATE);
        assert_eq!(parsed.len(), 6);
        assert_eq!(parsed.iter().filter(|e| !e.is_decoy).count(), 3);
        assert_eq!(parsed.iter().filter(|e| e.is_decoy).count(), 3);
        assert_eq!(parsed.iter().filter(|e| e.queue_order.is_some()).count(), 2);
    }
}

