use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

const MANIFEST_URL: &str = "https://gametora.com/data/manifests/umamusume.json";
const BASE_DATA_URL: &str = "https://gametora.com/data/umamusume";

fn track_name(track_id: i64) -> String {
    match track_id {
        10001 => "Sapporo",
        10002 => "Hakodate",
        10003 => "Niigata",
        10004 => "Fukushima",
        10005 => "Nakayama",
        10006 => "Tokyo",
        10007 => "Chukyo",
        10008 => "Kyoto",
        10009 => "Hanshin",
        10010 => "Kokura",
        10101 => "Oi",
        10103 => "Kawasaki",
        10104 => "Funabashi",
        10105 => "Morioka",
        10201 => "Longchamp",
        10301 => "Santa Anita",
        10401 => "Del Mar",
        _ => return format!("Track {track_id}"),
    }
    .to_string()
}

fn grade_label(code: i64) -> &'static str {
    match code {
        100 => "G1",
        200 => "G2",
        300 => "G3",
        400 => "OP",
        700 => "Pre-OP",
        800 => "Maiden",
        900 => "Debut",
        999 => "EX",
        _ => "OP",
    }
}

fn terrain_label(code: i64) -> &'static str {
    if code == 2 {
        "Dirt"
    } else {
        "Turf"
    }
}

fn direction_label(code: i64) -> &'static str {
    match code {
        2 => "Left",
        3 => "Right (Outer)",
        4 => "Straight",
        _ => "Right",
    }
}

fn course_label(code: i64) -> &'static str {
    match code {
        2 => "Outer",
        3 => "Outer->Inner",
        4 => "Straight",
        _ => "Inner",
    }
}

fn season_label(code: i64) -> &'static str {
    match code {
        2 => "Summer",
        3 => "Autumn",
        4 => "Winter",
        _ => "Spring",
    }
}

fn month_label(m: i64) -> &'static str {
    match m {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "?",
    }
}

fn year_label(y: i64) -> &'static str {
    match y {
        1 => "Junior",
        2 => "Classic",
        3 => "Senior",
        _ => "Other",
    }
}

fn distance_bucket(distance: i64) -> &'static str {
    if distance <= 1400 {
        "Short"
    } else if distance <= 1800 {
        "Mile"
    } else if distance <= 2400 {
        "Medium"
    } else {
        "Long"
    }
}

fn distance_category(distance: i64, terrain: i64) -> &'static str {
    if terrain == 2 {
        "Dirt"
    } else {
        distance_bucket(distance)
    }
}

fn compute_turn(year: i64, month: i64, half: i64) -> i64 {
    (year - 1) * 24 + (month - 1) * 2 + half
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RaceEntry {
    id: String,
    instance_id: i64,
    race_id: i64,
    name: String,
    url_name: String,
    gametora_url: String,
    grade: String,
    grade_code: i64,
    year: i64,
    year_label: String,
    month: i64,
    month_label: String,
    half: i64,
    half_label: String,
    turn: i64,
    distance: i64,
    distance_bucket: String,
    category: String,
    terrain: String,
    track: String,
    track_id: i64,
    direction: String,
    course: String,
    season: String,
    entries: i64,
    fans_needed: i64,
    fans_1st: i64,
    fan_rewards: Vec<i64>,
    factor: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HardCaps {
    spd: i64,
    sta: i64,
    pwr: i64,
    gut: i64,
    wit: i64,
    sp: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScenarioRaceMeta {
    turn: i64,
    key: &'static str,
    name: &'static str,
    year_label: &'static str,
    date_label: &'static str,
    description: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GrandmastersMeta {
    id: i64,
    name: String,
    short_name: String,
    source: &'static str,
    hard_caps: HardCaps,
    total_regular_turns: i64,
    extended_turns: i64,
    finale_turn: i64,
    scenario_races: Vec<ScenarioRaceMeta>,
}

fn fetch_json(url: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let resp = ureq::get(url)
        .set("User-Agent", "uma-assist-rust-scraper/1.0")
        .set("Accept", "application/json")
        .call()?;
    let val: Value = resp.into_json()?;
    Ok(val)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Fetching manifest: {MANIFEST_URL}");
    let manifest = fetch_json(MANIFEST_URL)?;

    let hash = |key: &str| -> Result<&str, Box<dyn std::error::Error>> {
        manifest
            .get(key)
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("Missing manifest key: {key}").into())
    };

    let races_url = format!("{BASE_DATA_URL}/races.{}.json", hash("races")?);
    let ura_url = format!("{BASE_DATA_URL}/ura-races.{}.json", hash("ura-races")?);
    let fans_url = format!("{BASE_DATA_URL}/en/race-fans.{}.json", hash("en/race-fans")?);
    let scenarios_url = format!("{BASE_DATA_URL}/scenarios.{}.json", hash("scenarios")?);

    println!("Downloading races, ura-races, en/race-fans, scenarios...");
    let raw_races = fetch_json(&races_url)?;
    let raw_ura = fetch_json(&ura_url)?;
    let raw_fans = fetch_json(&fans_url)?;
    let raw_scenarios = fetch_json(&scenarios_url)?;

    // Index fan reward tables by exact id
    let mut fans_by_id: HashMap<i64, Vec<i64>> = HashMap::new();
    if let Some(arr) = raw_fans.as_array() {
        for entry in arr {
            if let (Some(id), Some(rows)) = (
                entry.get("id").and_then(|v| v.as_i64()),
                entry.get("fans").and_then(|v| v.as_array()),
            ) {
                let mut pairs: Vec<(i64, i64)> = rows
                    .iter()
                    .filter_map(|r| {
                        Some((
                            r.get("order")?.as_i64()?,
                            r.get("fans")?.as_i64()?,
                        ))
                    })
                    .collect();
                pairs.sort_by_key(|p| p.0);
                fans_by_id.insert(id, pairs.into_iter().map(|p| p.1).collect());
            }
        }
    }

    // Index races by id
    let mut race_by_id: HashMap<i64, &Value> = HashMap::new();
    if let Some(arr) = raw_races.as_array() {
        for r in arr {
            if let Some(id) = r.get("id").and_then(|v| v.as_i64()) {
                race_by_id.insert(id, r);
            }
        }
    }

    let mut scheduled: Vec<RaceEntry> = Vec::new();
    let mut seen: HashSet<(i64, i64)> = HashSet::new();

    if let Some(arr) = raw_ura.as_array() {
        for entry in arr {
            let year = entry.get("year").and_then(|v| v.as_i64()).unwrap_or(0);
            let month = entry.get("month").and_then(|v| v.as_i64()).unwrap_or(0);
            let half = entry.get("half").and_then(|v| v.as_i64()).unwrap_or(0);
            if !(1..=3).contains(&year) || !(1..=12).contains(&month) || !(1..=2).contains(&half) {
                continue;
            }

            let instance_id = entry.get("instance").and_then(|v| v.as_i64()).unwrap_or(0);
            let Some(race) = race_by_id.get(&instance_id) else {
                continue;
            };

            let turn = compute_turn(year, month, half);
            if !seen.insert((instance_id, turn)) {
                continue;
            }

            let grade_code = race.get("grade").and_then(|v| v.as_i64()).unwrap_or(900);
            let terrain_code = race.get("terrain").and_then(|v| v.as_i64()).unwrap_or(1);
            let distance = race.get("distance").and_then(|v| v.as_i64()).unwrap_or(1600);
            let track_id = race.get("track").and_then(|v| v.as_i64()).unwrap_or(0);
            let direction_code = race.get("direction").and_then(|v| v.as_i64()).unwrap_or(1);
            let course_code = race.get("course").and_then(|v| v.as_i64()).unwrap_or(1);
            let season_code = race.get("season").and_then(|v| v.as_i64()).unwrap_or(1);
            let entries = race.get("entries").and_then(|v| v.as_i64()).unwrap_or(18);
            let race_id = race
                .get("race_id")
                .and_then(|v| v.as_i64())
                .unwrap_or(instance_id / 100);
            let name = race
                .get("name_en")
                .or_else(|| race.get("name_ja"))
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown Race")
                .to_string();
            let url_name = race
                .get("url_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let gametora_url = if url_name.is_empty() {
                "https://gametora.com/umamusume/races".to_string()
            } else {
                format!("https://gametora.com/umamusume/races/{url_name}")
            };

            let fans_needed = entry.get("fans_needed").and_then(|v| v.as_i64()).unwrap_or(0);
            let fan_rewards: Vec<i64> = entry
                .get("fans_gain")
                .and_then(|v| v.as_i64())
                .and_then(|fg| fans_by_id.get(&fg))
                .map(|v| v.iter().take(10).copied().collect())
                .unwrap_or_default();
            let fans_1st = fan_rewards.first().copied().unwrap_or(0);

            let factor = race
                .get("factor")
                .and_then(|f| f.get("effect_2"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            scheduled.push(RaceEntry {
                id: format!("{instance_id}-{turn}"),
                instance_id,
                race_id,
                name,
                url_name,
                gametora_url,
                grade: grade_label(grade_code).to_string(),
                grade_code,
                year,
                year_label: year_label(year).to_string(),
                month,
                month_label: month_label(month).to_string(),
                half,
                half_label: if half == 1 { "Early" } else { "Late" }.to_string(),
                turn,
                distance,
                distance_bucket: distance_bucket(distance).to_string(),
                category: distance_category(distance, terrain_code).to_string(),
                terrain: terrain_label(terrain_code).to_string(),
                track: track_name(track_id),
                track_id,
                direction: direction_label(direction_code).to_string(),
                course: course_label(course_code).to_string(),
                season: season_label(season_code).to_string(),
                entries,
                fans_needed,
                fans_1st,
                fan_rewards,
                factor,
            });
        }
    }

    scheduled.sort_by(|a, b| {
        a.turn
            .cmp(&b.turn)
            .then_with(|| a.grade_code.cmp(&b.grade_code))
            .then_with(|| b.fans_1st.cmp(&a.fans_1st))
            .then_with(|| a.name.cmp(&b.name))
    });

    // Extract Grandmasters metadata (scenario id 5)
    let gm_raw = raw_scenarios
        .as_array()
        .and_then(|arr| arr.iter().find(|s| s.get("id").and_then(|v| v.as_i64()) == Some(5)));

    let caps_arr = gm_raw
        .and_then(|g| g.get("hard_caps"))
        .and_then(|v| v.as_array());
    let cap_at = |idx: usize, fallback: i64| -> i64 {
        caps_arr
            .and_then(|a| a.get(idx))
            .and_then(|v| v.as_i64())
            .unwrap_or(fallback)
    };

    let grandmasters = GrandmastersMeta {
        id: 5,
        name: gm_raw
            .and_then(|g| g.get("name_en_full"))
            .and_then(|v| v.as_str())
            .unwrap_or("Grandmasters Legacies Immortal")
            .to_string(),
        short_name: gm_raw
            .and_then(|g| g.get("name_en"))
            .and_then(|v| v.as_str())
            .unwrap_or("Grandmasters")
            .to_string(),
        source: "https://gametora.com/umamusume/races",
        hard_caps: HardCaps {
            spd: cap_at(0, 2000),
            sta: cap_at(1, 2000),
            pwr: cap_at(2, 2000),
            gut: cap_at(3, 2000),
            wit: cap_at(4, 2000),
            sp: cap_at(5, 9999),
        },
        total_regular_turns: 72,
        extended_turns: 5,
        finale_turn: 78,
        scenario_races: vec![
            ScenarioRaceMeta {
                turn: 24,
                key: "GUR",
                name: "Growth Race (GUR)",
                year_label: "Junior",
                date_label: "Late Dec",
                description: "End of Year 1 scenario race. Distance/surface follows your most-run race category so far.",
            },
            ScenarioRaceMeta {
                turn: 48,
                key: "WBC",
                name: "World Breeders' Cup (WBC)",
                year_label: "Classic",
                date_label: "Late Dec",
                description: "End of Year 2 scenario race. Trigger Darley Arabian (Red) Wisdom on this turn for the race bonus.",
            },
            ScenarioRaceMeta {
                turn: 72,
                key: "SWBC",
                name: "Super World Breeders' Cup (SWBC)",
                year_label: "Senior",
                date_label: "Late Dec",
                description: "End of Year 3 scenario race. Trigger Darley Arabian (Red) Wisdom on this turn for the race bonus.",
            },
            ScenarioRaceMeta {
                turn: 78,
                key: "GM",
                name: "Grandmasters Race",
                year_label: "Finale",
                date_label: "Extended Finale",
                description: "Final showdown against the Three Goddesses after 5 extended training turns.",
            },
        ],
    };

    let out_dir = Path::new("src/data");
    fs::create_dir_all(out_dir)?;

    let races_json = serde_json::to_string_pretty(&scheduled)?;
    let gm_json = serde_json::to_string_pretty(&grandmasters)?;

    fs::write(out_dir.join("races.json"), races_json)?;
    fs::write(out_dir.join("grandmasters.json"), gm_json)?;

    let mut by_grade: HashMap<String, usize> = HashMap::new();
    for r in &scheduled {
        *by_grade.entry(r.grade.clone()).or_insert(0) += 1;
    }

    println!("Saved {} scheduled races to src/data/races.json", scheduled.len());
    println!("Grades breakdown: {:?}", by_grade);
    println!("Saved Grandmasters metadata to src/data/grandmasters.json");
    Ok(())
}
