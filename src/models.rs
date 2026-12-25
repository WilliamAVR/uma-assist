use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const TOTAL_TURNS: usize = 78;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatKey {
    Spd,
    Sta,
    Pwr,
    Gut,
    Wit,
    Sp,
}

impl StatKey {
    pub const ALL: [StatKey; 6] = [
        StatKey::Spd,
        StatKey::Sta,
        StatKey::Pwr,
        StatKey::Gut,
        StatKey::Wit,
        StatKey::Sp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StatKey::Spd => "Speed",
            StatKey::Sta => "Stamina",
            StatKey::Pwr => "Power",
            StatKey::Gut => "Guts",
            StatKey::Wit => "Wit",
            StatKey::Sp => "Skill Pts",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            StatKey::Spd => "SPD",
            StatKey::Sta => "STA",
            StatKey::Pwr => "PWR",
            StatKey::Gut => "GUT",
            StatKey::Wit => "WIT",
            StatKey::Sp => "SP",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            StatKey::Spd => "#38bdf8",
            StatKey::Sta => "#fb7185",
            StatKey::Pwr => "#fbbf24",
            StatKey::Gut => "#f97316",
            StatKey::Wit => "#34d399",
            StatKey::Sp => "#c084fc",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatBlock {
    pub spd: i32,
    pub sta: i32,
    pub pwr: i32,
    pub gut: i32,
    pub wit: i32,
    pub sp: i32,
}

impl StatBlock {
    pub fn get(self, key: StatKey) -> i32 {
        match key {
            StatKey::Spd => self.spd,
            StatKey::Sta => self.sta,
            StatKey::Pwr => self.pwr,
            StatKey::Gut => self.gut,
            StatKey::Wit => self.wit,
            StatKey::Sp => self.sp,
        }
    }

    pub fn set(&mut self, key: StatKey, val: i32) {
        match key {
            StatKey::Spd => self.spd = val,
            StatKey::Sta => self.sta = val,
            StatKey::Pwr => self.pwr = val,
            StatKey::Gut => self.gut = val,
            StatKey::Wit => self.wit = val,
            StatKey::Sp => self.sp = val,
        }
    }

    pub fn add_clamped(self, delta: StatBlock, caps: StatBlock) -> StatBlock {
        StatBlock {
            spd: (self.spd + delta.spd).clamp(0, caps.spd),
            sta: (self.sta + delta.sta).clamp(0, caps.sta),
            pwr: (self.pwr + delta.pwr).clamp(0, caps.pwr),
            gut: (self.gut + delta.gut).clamp(0, caps.gut),
            wit: (self.wit + delta.wit).clamp(0, caps.wit),
            sp: (self.sp + delta.sp).clamp(0, caps.sp),
        }
    }

    pub fn is_zero(self) -> bool {
        self.spd == 0
            && self.sta == 0
            && self.pwr == 0
            && self.gut == 0
            && self.wit == 0
            && self.sp == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GoddessId {
    Darley,
    Byerley,
    Godolphin,
}

impl GoddessId {
    pub const ALL: [GoddessId; 3] = [
        GoddessId::Darley,
        GoddessId::Byerley,
        GoddessId::Godolphin,
    ];

    pub fn name(self) -> &'static str {
        match self {
            GoddessId::Darley => "Darley Arabian",
            GoddessId::Byerley => "Byerley Turk",
            GoddessId::Godolphin => "Godolphin Barb",
        }
    }

    pub fn short_color_name(self) -> &'static str {
        match self {
            GoddessId::Darley => "Red",
            GoddessId::Byerley => "Blue",
            GoddessId::Godolphin => "Yellow",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            GoddessId::Darley => "Red Wisdom · Bravery",
            GoddessId::Byerley => "Blue Wisdom · Discipline",
            GoddessId::Godolphin => "Yellow Wisdom · Affection",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            GoddessId::Darley => "#ef4444",
            GoddessId::Byerley => "#3b82f6",
            GoddessId::Godolphin => "#eab308",
        }
    }

    pub fn soft_bg(self) -> &'static str {
        match self {
            GoddessId::Darley => "rgba(239, 68, 68, 0.14)",
            GoddessId::Byerley => "rgba(59, 130, 246, 0.14)",
            GoddessId::Godolphin => "rgba(234, 179, 8, 0.14)",
        }
    }

    pub fn border(self) -> &'static str {
        match self {
            GoddessId::Darley => "rgba(239, 68, 68, 0.45)",
            GoddessId::Byerley => "rgba(59, 130, 246, 0.45)",
            GoddessId::Godolphin => "rgba(234, 179, 8, 0.45)",
        }
    }

    pub fn bonus(self) -> &'static str {
        match self {
            GoddessId::Darley => "Training & Race Bonus (+35% on WBC/SWBC turn)",
            GoddessId::Byerley => "Structured Stat Growth & Efficiency",
            GoddessId::Godolphin => "Skill Hints, Skill Pts & Smooth Recovery",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsightFragment {
    pub id: String,
    pub goddess: GoddessId,
    pub stat: StatKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TurnActionType {
    Unplanned,
    Spd,
    Sta,
    Pwr,
    Gut,
    Wit,
    Rest,
    Recreation,
    Infirmary,
    Race,
    Event,
}

impl TurnActionType {
    pub const ALL: [TurnActionType; 10] = [
        TurnActionType::Spd,
        TurnActionType::Sta,
        TurnActionType::Pwr,
        TurnActionType::Gut,
        TurnActionType::Wit,
        TurnActionType::Rest,
        TurnActionType::Recreation,
        TurnActionType::Infirmary,
        TurnActionType::Race,
        TurnActionType::Event,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TurnActionType::Unplanned => "Unplanned",
            TurnActionType::Spd => "Speed",
            TurnActionType::Sta => "Stamina",
            TurnActionType::Pwr => "Power",
            TurnActionType::Gut => "Guts",
            TurnActionType::Wit => "Wit",
            TurnActionType::Rest => "Rest",
            TurnActionType::Recreation => "Recreation",
            TurnActionType::Infirmary => "Infirmary",
            TurnActionType::Race => "Race",
            TurnActionType::Event => "Event",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            TurnActionType::Unplanned => "○",
            TurnActionType::Spd => "⚡",
            TurnActionType::Sta => "♥",
            TurnActionType::Pwr => "◆",
            TurnActionType::Gut => "★",
            TurnActionType::Wit => "◈",
            TurnActionType::Rest => "☾",
            TurnActionType::Recreation => "♪",
            TurnActionType::Infirmary => "+",
            TurnActionType::Race => "♛",
            TurnActionType::Event => "✦",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            TurnActionType::Unplanned => "#64748b",
            TurnActionType::Spd => "#38bdf8",
            TurnActionType::Sta => "#fb7185",
            TurnActionType::Pwr => "#fbbf24",
            TurnActionType::Gut => "#f97316",
            TurnActionType::Wit => "#34d399",
            TurnActionType::Rest => "#94a3b8",
            TurnActionType::Recreation => "#f472b6",
            TurnActionType::Infirmary => "#22d3ee",
            TurnActionType::Race => "#facc15",
            TurnActionType::Event => "#c084fc",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RaceCategory {
    Short,
    Mile,
    Medium,
    Long,
    Dirt,
}

impl RaceCategory {
    pub const ALL: [RaceCategory; 5] = [
        RaceCategory::Short,
        RaceCategory::Mile,
        RaceCategory::Medium,
        RaceCategory::Long,
        RaceCategory::Dirt,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            RaceCategory::Short => "Sprint",
            RaceCategory::Mile => "Mile",
            RaceCategory::Medium => "Medium",
            RaceCategory::Long => "Long",
            RaceCategory::Dirt => "Dirt",
        }
    }

    pub fn from_str(s: &str) -> RaceCategory {
        match s {
            "Short" | "Sprint" => RaceCategory::Short,
            "Mile" => RaceCategory::Mile,
            "Long" => RaceCategory::Long,
            "Dirt" => RaceCategory::Dirt,
            _ => RaceCategory::Medium,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RaceEntry {
    pub id: String,
    pub instance_id: i64,
    pub race_id: i64,
    pub name: String,
    pub url_name: String,
    pub gametora_url: String,
    pub grade: String,
    pub grade_code: i64,
    pub year: i32,
    pub year_label: String,
    pub month: i32,
    pub month_label: String,
    pub half: i32,
    pub half_label: String,
    pub turn: usize,
    pub distance: i32,
    pub distance_bucket: String,
    pub category: String,
    pub terrain: String,
    pub track: String,
    pub track_id: i64,
    pub direction: String,
    pub course: String,
    pub season: String,
    pub entries: i32,
    pub fans_needed: i32,
    pub fans_1st: i32,
    pub fan_rewards: Vec<i32>,
    pub factor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioRaceMeta {
    pub turn: usize,
    pub key: String,
    pub name: String,
    pub year_label: String,
    pub date_label: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrandmastersMeta {
    pub id: i64,
    pub name: String,
    pub short_name: String,
    pub source: String,
    pub hard_caps: StatBlock,
    pub total_regular_turns: usize,
    pub extended_turns: usize,
    pub finale_turn: usize,
    pub scenario_races: Vec<ScenarioRaceMeta>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnPlan {
    pub turn: usize,
    pub action: TurnActionType,
    pub label: String,
    pub stat_delta: StatBlock,
    pub energy_delta: i32,
    pub mood_delta: i32,
    pub fans_delta: i32,
    pub is_friendship: bool,
    pub is_objective_race: bool,
    pub race_id: Option<String>,
    pub race_name: Option<String>,
    pub race_grade: Option<String>,
    pub race_category: Option<String>,
    pub race_placement: Option<usize>,
    pub fragments_gained: Vec<InsightFragment>,
    #[serde(default)]
    pub extra_fragment: Option<InsightFragment>,
    pub activated_wisdom: Option<GoddessId>,
    pub notes: String,
}

impl TurnPlan {
    pub fn empty(turn: usize) -> Self {
        Self {
            turn,
            action: TurnActionType::Unplanned,
            label: String::new(),
            stat_delta: StatBlock::default(),
            energy_delta: 0,
            mood_delta: 0,
            fans_delta: 0,
            is_friendship: false,
            is_objective_race: false,
            race_id: None,
            race_name: None,
            race_grade: None,
            race_category: None,
            race_placement: None,
            fragments_gained: Vec::new(),
            extra_fragment: None,
            activated_wisdom: None,
            notes: String::new(),
        }
    }

    pub fn all_fragments(&self) -> Vec<InsightFragment> {
        let mut all = self.fragments_gained.clone();
        if let Some(ref extra) = self.extra_fragment {
            all.push(extra.clone());
        }
        all
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CareerPlan {
    pub id: String,
    pub name: String,
    pub character: String,
    pub target_distance: String,
    pub base_stats: StatBlock,
    pub base_energy: i32,
    pub base_mood: i32, // 1..=5
    pub turns: BTreeMap<usize, TurnPlan>,
}

impl CareerPlan {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            character: "Custom Trainee".to_string(),
            target_distance: "Medium".to_string(),
            base_stats: StatBlock {
                spd: 100,
                sta: 100,
                pwr: 100,
                gut: 100,
                wit: 100,
                sp: 120,
            },
            base_energy: 100,
            base_mood: 3,
            turns: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnCalendarInfo {
    pub turn: usize,
    pub phase: &'static str,
    pub date_label: String,
    pub short_label: String,
    pub compact_label: String,
    pub full_date_label: String,
    pub is_summer_camp: bool,
    pub scenario_race: Option<ScenarioRaceMeta>,
}

pub fn get_turn_info(turn: usize, gm: &GrandmastersMeta) -> TurnCalendarInfo {
    let months = [
        "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let months_full = [
        "", "January", "February", "March", "April", "May", "June", "July", "August", "September",
        "October", "November", "December",
    ];
    let years = ["", "Junior", "Classic", "Senior"];
    let scenario_race = gm.scenario_races.iter().find(|r| r.turn == turn).cloned();

    if turn <= 72 {
        let z = turn - 1;
        let year = (z / 24) + 1;
        let in_year = z % 24;
        let month = (in_year / 2) + 1;
        let half = (in_year % 2) + 1;
        let half_text = if half == 1 { "Early" } else { "Late" };
        let short_half = if half == 1 { "E" } else { "L" };
        let is_summer_camp = (year == 2 || year == 3) && (month == 7 || month == 8);
        TurnCalendarInfo {
            turn,
            phase: years[year],
            date_label: format!("{} · {} {}", years[year], half_text, months[month]),
            short_label: format!("{} {}", short_half, months[month]),
            compact_label: format!("Y{year}{short_half}{}", months[month]),
            full_date_label: format!("Year {year} {half_text} {}", months_full[month]),
            is_summer_camp,
            scenario_race,
        }
    } else if turn <= 77 {
        let ext = turn - 72;
        TurnCalendarInfo {
            turn,
            phase: "Extended",
            date_label: format!("Extended · Turn {ext}/5"),
            short_label: format!("Ext {ext}"),
            compact_label: format!("Ext{ext}"),
            full_date_label: format!("Extended Turn {ext}/5"),
            is_summer_camp: false,
            scenario_race,
        }
    } else {
        TurnCalendarInfo {
            turn: 78,
            phase: "Finale",
            date_label: "Grandmasters Finale".to_string(),
            short_label: "GM Race".to_string(),
            compact_label: "GMRace".to_string(),
            full_date_label: "Grandmasters Finale".to_string(),
            is_summer_camp: false,
            scenario_race,
        }
    }
}

pub fn mood_info(mood: i32) -> (&'static str, &'static str, &'static str) {
    match mood {
        1 => ("Awful", "#ef4444", "↓↓"),
        2 => ("Bad", "#f97316", "↓"),
        3 => ("Normal", "#eab308", "→"),
        4 => ("Good", "#84cc16", "↗"),
        _ => ("Great", "#22c55e", "↑↑"),
    }
}

pub fn stat_rank(val: i32) -> (&'static str, &'static str) {
    if val >= 1900 {
        ("US", "#f472b6")
    } else if val >= 1700 {
        ("UG", "#e879f9")
    } else if val >= 1500 {
        ("UF", "#c084fc")
    } else if val >= 1300 {
        ("UE", "#818cf8")
    } else if val >= 1200 {
        ("SS+", "#fbbf24")
    } else if val >= 1100 {
        ("SS", "#f59e0b")
    } else if val >= 1000 {
        ("S+", "#facc15")
    } else if val >= 900 {
        ("S", "#eab308")
    } else if val >= 800 {
        ("A+", "#fb7185")
    } else if val >= 700 {
        ("A", "#f43f5e")
    } else if val >= 600 {
        ("B+", "#38bdf8")
    } else if val >= 500 {
        ("B", "#0ea5e9")
    } else if val >= 400 {
        ("C+", "#34d399")
    } else if val >= 300 {
        ("C", "#10b981")
    } else if val >= 200 {
        ("D", "#60a5fa")
    } else if val >= 100 {
        ("E", "#a78bfa")
    } else {
        ("F", "#94a3b8")
    }
}

/// Grandmasters 8-fragment crystal rule:
/// - Slot 1 sets the Left branch color; Slot 5 sets the Right branch color.
/// - If Slot 1 and Slot 5 match, that color is 100% guaranteed.
/// - If they differ, whichever of those two colors has the majority across all 8 slots wins
///   (if tied, it's a 50/50 coin flip — we return `slot_1` as primary fallback here).
pub fn resolve_tree_wisdom(fragments: &[InsightFragment]) -> Option<GoddessId> {
    let first = fragments.first()?.goddess;
    let Some(fifth) = fragments.get(4).map(|f| f.goddess) else {
        return Some(first);
    };
    if first == fifth {
        return Some(first);
    }
    let c1 = fragments.iter().take(8).filter(|f| f.goddess == first).count();
    let c5 = fragments.iter().take(8).filter(|f| f.goddess == fifth).count();
    if c5 > c1 {
        Some(fifth)
    } else {
        Some(first)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputedSnapshot {
    pub turn: usize,
    pub stats: StatBlock,
    pub energy: i32,
    pub mood: i32,
    pub fans: i32,
    pub fragments: Vec<InsightFragment>,
    pub darley_lv: usize,
    pub byerley_lv: usize,
    pub godolphin_lv: usize,
    pub preview_wisdom: Option<GoddessId>,
    pub race_counts: [usize; 5], // Short, Mile, Medium, Long, Dirt
    pub dominant_category: RaceCategory,
}

impl ComputedSnapshot {
    pub fn goddess_level(&self, g: GoddessId) -> usize {
        match g {
            GoddessId::Darley => self.darley_lv,
            GoddessId::Byerley => self.byerley_lv,
            GoddessId::Godolphin => self.godolphin_lv,
        }
    }
}

pub fn compute_timeline(career: &CareerPlan, caps: StatBlock) -> Vec<ComputedSnapshot> {
    let mut out = Vec::with_capacity(TOTAL_TURNS);
    let mut stats = career.base_stats;
    let mut energy = career.base_energy;
    let mut mood = career.base_mood;
    let mut fans = 0;
    let mut fragments: Vec<InsightFragment> = Vec::new();
    let mut darley_lv = 0;
    let mut byerley_lv = 0;
    let mut godolphin_lv = 0;
    let mut race_counts = [0usize; 5];

    for t in 1..=TOTAL_TURNS {
        if let Some(plan) = career.turns.get(&t) {
            stats = stats.add_clamped(plan.stat_delta, caps);
            energy = (energy + plan.energy_delta).clamp(0, 100);
            mood = (mood + plan.mood_delta).clamp(1, 5);
            fans = (fans + plan.fans_delta).max(0);

            if plan.action == TurnActionType::Race {
                if let Some(ref cat) = plan.race_category {
                    match RaceCategory::from_str(cat) {
                        RaceCategory::Short => race_counts[0] += 1,
                        RaceCategory::Mile => race_counts[1] += 1,
                        RaceCategory::Medium => race_counts[2] += 1,
                        RaceCategory::Long => race_counts[3] += 1,
                        RaceCategory::Dirt => race_counts[4] += 1,
                    }
                }
            }

            if let Some(w) = plan.activated_wisdom {
                match w {
                    GoddessId::Darley => darley_lv += 1,
                    GoddessId::Byerley => byerley_lv += 1,
                    GoddessId::Godolphin => godolphin_lv += 1,
                }
                fragments.clear();
            }

            let turn_all = plan.all_fragments();
            if !turn_all.is_empty() {
                fragments.extend(turn_all);
                fragments.truncate(8);
            }
        }

        let mut best_idx = None;
        let mut best_count = 0;
        for (idx, &c) in race_counts.iter().enumerate() {
            if c > best_count {
                best_count = c;
                best_idx = Some(idx);
            }
        }
        let dominant_category = match best_idx {
            Some(i) => RaceCategory::ALL[i],
            None => RaceCategory::from_str(&career.target_distance),
        };

        let preview_wisdom = resolve_tree_wisdom(&fragments);

        out.push(ComputedSnapshot {
            turn: t,
            stats,
            energy,
            mood,
            fans,
            fragments: fragments.clone(),
            darley_lv,
            byerley_lv,
            godolphin_lv,
            preview_wisdom,
            race_counts,
            dominant_category,
        });
    }

    out
}

pub fn format_num(n: i32) -> String {
    let s = n.abs().to_string();
    let bytes = s.as_bytes();
    let mut out = String::new();
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

pub fn load_races() -> Vec<RaceEntry> {
    let raw = include_str!("data/races.json");
    serde_json::from_str(raw).unwrap_or_default()
}

pub fn load_grandmasters() -> GrandmastersMeta {
    let raw = include_str!("data/grandmasters.json");
    serde_json::from_str(raw).expect("valid grandmasters.json")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BurstCheck {
    pub allowed: bool,
    pub reason: Option<String>,
    pub prev_burst: Option<usize>,
    pub next_burst: Option<usize>,
    pub frags_ready_before: usize,
    pub max_possible_by_turn: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FragmentRecommendation {
    pub target_turn: usize,
    pub target_goddess: GoddessId,
    pub already_have: usize,
    pub needed: usize,
    pub turns_left: usize,
    pub recommended_goddess: GoddessId,
    pub needs_double: bool,
    pub is_left_color_lock: bool,
    pub message: String,
}

/// Validates whether a Goddess Burst (Divine Wisdom) can be scheduled on `target_turn`.
/// Blocks bursts that cannot mathematically accumulate 8 fragments (at max 2 fragments/turn)
/// relative to the previous burst, next burst, or start of the career.
pub fn check_burst_feasibility(career: &CareerPlan, target_turn: usize) -> BurstCheck {
    let prev_burst = career
        .turns
        .iter()
        .filter(|(&t, p)| t < target_turn && p.activated_wisdom.is_some())
        .map(|(&t, _)| t)
        .max();

    let next_burst = career
        .turns
        .iter()
        .filter(|(&t, p)| t > target_turn && p.activated_wisdom.is_some())
        .map(|(&t, _)| t)
        .min();

    let start = prev_burst.map(|t| t + 1).unwrap_or(3);

    // Count fragments already logged in [start, target_turn - 1]
    let mut frags_ready_before = 0usize;
    for t in start..target_turn {
        if let Some(p) = career.turns.get(&t) {
            frags_ready_before += p.all_fragments().len();
        }
    }
    frags_ready_before = frags_ready_before.min(8);

    // Calculate max achievable fragments from [start, target_turn]
    let mut max_possible = 0usize;
    for t in start..=target_turn {
        if let Some(p) = career.turns.get(&t) {
            let cnt = p.all_fragments().len();
            if cnt > 0 {
                max_possible += cnt;
            } else {
                // Unassigned turn can grant up to 2 fragments (Friendship / Objective)
                max_possible += 2;
            }
        } else {
            max_possible += 2;
        }
    }

    // Also check gap BEFORE the previous burst (must be at least 4 turns since prev_burst)
    if let Some(pb) = prev_burst {
        let gap = target_turn - pb;
        if gap < 4 {
            return BurstCheck {
                allowed: false,
                reason: Some(format!(
                    "Blocked: only {gap} turn(s) after T{pb:02} burst (need at least 4 turns to rebuild 8 fragments at max 2/turn)."
                )),
                prev_burst,
                next_burst,
                frags_ready_before,
                max_possible_by_turn: max_possible.min(8),
            };
        }
    } else if target_turn < 6 {
        let earnable = target_turn.saturating_sub(2) * 2;
        return BurstCheck {
            allowed: false,
            reason: Some(format!(
                "Blocked: fragments unlock on Turn 3, so max {earnable}/8 fragments are achievable by T{target_turn:02}."
            )),
            prev_burst,
            next_burst,
            frags_ready_before,
            max_possible_by_turn: max_possible.min(8),
        };
    }

    // Check gap UNTIL the next burst (must leave at least 4 turns for the next burst to rebuild)
    if let Some(nb) = next_burst {
        let gap_after = nb - target_turn;
        if gap_after < 4 {
            return BurstCheck {
                allowed: false,
                reason: Some(format!(
                    "Blocked: only {gap_after} turn(s) before T{nb:02} burst (need at least 4 turns to rebuild 8 fragments before T{nb:02})."
                )),
                prev_burst,
                next_burst,
                frags_ready_before,
                max_possible_by_turn: max_possible.min(8),
            };
        }
    }

    // Check if logged single fragments already made 8 unreachable by target_turn
    if max_possible < 8 {
        return BurstCheck {
            allowed: false,
            reason: Some(format!(
                "Blocked: max {max_possible}/8 fragments reachable by T{target_turn:02} based on previous turns (switch earlier turns to 2× or move the burst later)."
            )),
            prev_burst,
            next_burst,
            frags_ready_before,
            max_possible_by_turn: max_possible,
        };
    }

    BurstCheck {
        allowed: true,
        reason: None,
        prev_burst,
        next_burst,
        frags_ready_before,
        max_possible_by_turn: max_possible.min(8),
    }
}

/// Finds the next planned burst at or after `turn` and recommends which Goddess fragment
/// (and 1× vs 2×) to acquire on `turn` to hit that burst cleanly.
pub fn recommend_fragment_for_turn(
    career: &CareerPlan,
    turn: usize,
) -> Option<FragmentRecommendation> {
    if turn < 3 {
        return None;
    }
    // Find nearest burst at or after `turn`
    let (&target_turn, target_plan) = career
        .turns
        .iter()
        .find(|(&t, p)| t >= turn && p.activated_wisdom.is_some())?;
    let target_goddess = target_plan.activated_wisdom?;

    // Find the previous burst before `turn`
    let prev_burst = career
        .turns
        .iter()
        .filter(|(&t, p)| t < turn && p.activated_wisdom.is_some())
        .map(|(&t, _)| t)
        .max();
    let start = prev_burst.map(|t| t + 1).unwrap_or(3);

    // Count fragments already on the board BEFORE `turn` (since prev_burst)
    let mut already_have = 0usize;
    let mut first_color: Option<GoddessId> = None;
    for t in start..turn {
        if let Some(p) = career.turns.get(&t) {
            let all = p.all_fragments();
            if !all.is_empty() {
                if first_color.is_none() {
                    first_color = Some(all[0].goddess);
                }
                already_have += all.len();
            }
        }
    }
    already_have = already_have.min(8);

    let needed = 8usize.saturating_sub(already_have);
    let turns_left = (target_turn - turn) + 1;
    let is_left_color_lock = already_have == 0;
    let recommended_goddess = target_goddess;

    // Need 2× this turn if taking only 1× would leave more than (turns_left - 1) * 2 to collect
    let max_if_single_now = 1 + (turns_left.saturating_sub(1)) * 2;
    let needs_double = needed > 0 && needed > max_if_single_now;

    let message = if needed == 0 {
        format!(
            "Board full (8/8) for T{target_turn:02} {} burst — any fragment or training is free.",
            target_goddess.short_color_name()
        )
    } else if is_left_color_lock {
        format!(
            "Slot 1 (Left-Color Rule): Pick {} {} fragment for T{target_turn:02} {} burst ({needed} needed in {turns_left} turn(s)).",
            if needs_double { "2×" } else { "1× or 2×" },
            target_goddess.short_color_name(),
            target_goddess.name()
        )
    } else if needs_double {
        format!(
            "Need 2× fragment this turn! {needed} more needed in {turns_left} turn(s) to hit T{target_turn:02} {} burst.",
            target_goddess.short_color_name()
        )
    } else if first_color.is_some() && first_color != Some(target_goddess) {
        format!(
            "Note: Slot 1 is {} (Left-Color Rule predicts {} instead of {}). Need {needed} more in {turns_left} turn(s).",
            first_color.unwrap().short_color_name(),
            first_color.unwrap().short_color_name(),
            target_goddess.short_color_name()
        )
    } else {
        format!(
            "Grab {} ({}) — need {needed} more fragment(s) in {turns_left} turn(s) for T{target_turn:02} {} burst.",
            target_goddess.short_color_name(),
            target_goddess.name(),
            target_goddess.short_color_name()
        )
    };

    Some(FragmentRecommendation {
        target_turn,
        target_goddess,
        already_have,
        needed,
        turns_left,
        recommended_goddess,
        needs_double,
        is_left_color_lock,
        message,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainHighlight {
    pub goddess: GoddessId,
    pub target_turn: usize,
    pub slot_label: &'static str, // "S1", "S5", "S1+5", or "FIX"
    pub is_wrong: bool,           // Shows '!' at bottom-right corner
    pub is_force: bool,           // Highlighted as needed to force the intended burst
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BurstStatus {
    Ok,
    Contested { other: GoddessId, need_to_force: usize },
    Ruined { forced_color: GoddessId, reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BurstAnalysis {
    pub status: BurstStatus,
    pub intended: GoddessId,
    pub display_primary: GoddessId,
    pub display_secondary: Option<GoddessId>,
}

#[derive(Debug, Clone, Default)]
pub struct BurstPlanOverlay {
    pub highlights: BTreeMap<usize, ChainHighlight>,
    pub analyses: BTreeMap<usize, BurstAnalysis>,
}

/// Computes S1/S5 crucial turns, wrong critical-slot warnings ('!'), contested dual-color
/// gradients, ruined/locked bursts, and the training turns needed to force the intended color.
pub fn compute_burst_overlay(career: &CareerPlan) -> BurstPlanOverlay {
    let mut overlay = BurstPlanOverlay::default();

    let burst_turns: Vec<(usize, GoddessId)> = career
        .turns
        .iter()
        .filter_map(|(&t, p)| p.activated_wisdom.map(|g| (t, g)))
        .collect();

    let mut prev_burst = 0usize;
    for (target_turn, intended) in burst_turns {
        let start_bound = if prev_burst == 0 { 3 } else { prev_burst + 1 };
        if target_turn <= start_bound {
            prev_burst = target_turn;
            continue;
        }

        let turn_frags = |t: usize| -> usize {
            career
                .turns
                .get(&t)
                .map(|p| {
                    let cnt = p.all_fragments().len();
                    if cnt > 0 {
                        cnt
                    } else if p.is_friendship || p.is_objective_race {
                        2
                    } else {
                        1
                    }
                })
                .unwrap_or(1)
        };

        // Pass 1: anchor at earliest explicitly logged fragment turn if any exist,
        // otherwise walk backwards from target_turn - 1 counting 8 fragments.
        let first_logged = (start_bound..target_turn).find(|&t| {
            career
                .turns
                .get(&t)
                .map(|p| !p.all_fragments().is_empty())
                .unwrap_or(false)
        });

        let chain_start = if let Some(fl) = first_logged {
            fl
        } else {
            let mut back_sum = 0usize;
            let mut cs = start_bound;
            for t in (start_bound..target_turn).rev() {
                back_sum += turn_frags(t);
                cs = t;
                if back_sum >= 8 {
                    break;
                }
            }
            cs
        };

        // Pass 2: walk forwards to collect explicit slot colors (1..=8), S1 turn, S5 turn, and counts.
        let mut cum = 0usize;
        let mut slot_1_turn: Option<usize> = None;
        let mut slot_5_turn: Option<usize> = None;
        let mut slot_1_color: Option<GoddessId> = None;
        let mut slot_5_color: Option<GoddessId> = None;
        let mut logged_total = 0usize;
        let mut counts = [0usize; 3]; // Darley, Byerley, Godolphin

        let color_idx = |g: GoddessId| match g {
            GoddessId::Darley => 0,
            GoddessId::Byerley => 1,
            GoddessId::Godolphin => 2,
        };

        for t in chain_start..target_turn {
            let explicit = career
                .turns
                .get(&t)
                .map(|p| p.all_fragments())
                .unwrap_or_default();
            let eff_cnt = turn_frags(t);

            for (i, frag) in explicit.iter().enumerate() {
                let slot_num = cum + i + 1;
                if slot_num <= 8 {
                    counts[color_idx(frag.goddess)] += 1;
                    logged_total += 1;
                    if slot_num == 1 {
                        slot_1_color = Some(frag.goddess);
                    }
                    if slot_num == 5 {
                        slot_5_color = Some(frag.goddess);
                    }
                }
            }

            cum += eff_cnt;
            if slot_1_turn.is_none() && cum >= 1 {
                slot_1_turn = Some(t);
            }
            if slot_5_turn.is_none() && cum >= 5 {
                slot_5_turn = Some(t);
            }
        }

        let s1_wrong = slot_1_color.map(|c| c != intended).unwrap_or(false);
        let s5_wrong = slot_5_color.map(|c| c != intended).unwrap_or(false);
        let open_slots = 8usize.saturating_sub(logged_total);
        let intended_count = counts[color_idx(intended)];

        // Determine burst status
        let analysis = if s1_wrong && s5_wrong {
            let c1 = slot_1_color.unwrap();
            let c5 = slot_5_color.unwrap();
            let winner = if counts[color_idx(c5)] > counts[color_idx(c1)] {
                c5
            } else {
                c1
            };
            BurstAnalysis {
                status: BurstStatus::Ruined {
                    forced_color: winner,
                    reason: format!(
                        "Both critical slots (S1 & S5) are wrong colors ({} / {}). Burst locked to {}.",
                        c1.short_color_name(),
                        c5.short_color_name(),
                        winner.name()
                    ),
                },
                intended,
                display_primary: winner,
                display_secondary: None,
            }
        } else if s1_wrong || s5_wrong {
            let other = if s1_wrong {
                slot_1_color.unwrap()
            } else {
                slot_5_color.unwrap()
            };
            let other_count = counts[color_idx(other)];

            if intended_count + open_slots < other_count {
                BurstAnalysis {
                    status: BurstStatus::Ruined {
                        forced_color: other,
                        reason: format!(
                            "Majority lost to {} ({} vs max {}). Burst locked to {}.",
                            other.short_color_name(),
                            other_count,
                            intended_count + open_slots,
                            other.name()
                        ),
                    },
                    intended,
                    display_primary: other,
                    display_secondary: None,
                }
            } else {
                // Need intended_count + k > other_count (strict majority over other)
                let need_to_force = (other_count + 1).saturating_sub(intended_count);
                BurstAnalysis {
                    status: BurstStatus::Contested {
                        other,
                        need_to_force,
                    },
                    intended,
                    display_primary: intended,
                    display_secondary: Some(other),
                }
            }
        } else {
            BurstAnalysis {
                status: BurstStatus::Ok,
                intended,
                display_primary: intended,
                display_secondary: None,
            }
        };

        // Insert S1 / S5 highlights (with wrong flag '!' if wrong critical color)
        if let (Some(s1), Some(s5)) = (slot_1_turn, slot_5_turn) {
            if s1 == s5 {
                overlay.highlights.insert(
                    s1,
                    ChainHighlight {
                        goddess: intended,
                        target_turn,
                        slot_label: "S1+5",
                        is_wrong: s1_wrong || s5_wrong,
                        is_force: false,
                    },
                );
            } else {
                overlay.highlights.insert(
                    s1,
                    ChainHighlight {
                        goddess: intended,
                        target_turn,
                        slot_label: "S1",
                        is_wrong: s1_wrong,
                        is_force: false,
                    },
                );
                overlay.highlights.insert(
                    s5,
                    ChainHighlight {
                        goddess: intended,
                        target_turn,
                        slot_label: "S5",
                        is_wrong: s5_wrong,
                        is_force: false,
                    },
                );
            }
        } else if let Some(s1) = slot_1_turn {
            overlay.highlights.insert(
                s1,
                ChainHighlight {
                    goddess: intended,
                    target_turn,
                    slot_label: "S1",
                    is_wrong: s1_wrong,
                    is_force: false,
                },
            );
        }

        // If Contested and more intended fragments are needed to force the burst,
        // highlight the remaining unplanned turns in the chain so the user knows which nodes to push.
        if let BurstStatus::Contested { need_to_force, .. } = &analysis.status {
            if *need_to_force > 0 {
                let mut highlighted_slots = 0usize;
                for t in chain_start..target_turn {
                    if highlighted_slots >= *need_to_force {
                        break;
                    }
                    let has_explicit = career
                        .turns
                        .get(&t)
                        .map(|p| !p.all_fragments().is_empty())
                        .unwrap_or(false);
                    if !has_explicit {
                        overlay.highlights.entry(t).or_insert(ChainHighlight {
                            goddess: intended,
                            target_turn,
                            slot_label: "FIX",
                            is_wrong: false,
                            is_force: true,
                        });
                        highlighted_slots += turn_frags(t);
                    }
                }
            }
        }

        overlay.analyses.insert(target_turn, analysis);
        prev_burst = target_turn;
    }

    overlay
}
