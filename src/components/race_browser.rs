use crate::components::custom_select::{CustomSelect, SelectOption};
use crate::models::{format_num, RaceEntry};
use leptos::*;

#[component]
pub fn RaceBrowser(
    races: StoredValue<Vec<RaceEntry>>,
    selected_turn: ReadSignal<usize>,
    #[prop(into)] on_plan_race: Callback<RaceEntry>,
) -> impl IntoView {
    let (search, set_search) = create_signal(String::new());
    let (grade_filter, set_grade_filter) = create_signal("ALL".to_string());
    let (terrain_filter, set_terrain_filter) = create_signal("ALL".to_string());
    let (year_filter, set_year_filter) = create_signal("ALL".to_string());
    let (only_turn, set_only_turn) = create_signal(false);

    let filtered = create_memo(move |_| {
        let q = search.get().trim().to_lowercase();
        let gf = grade_filter.get();
        let tf = terrain_filter.get();
        let yf = year_filter.get();
        let ot = only_turn.get();
        let cur_turn = selected_turn.get();

        races.with_value(|all| {
            all.iter()
                .filter(|r| {
                    if ot && r.turn != cur_turn {
                        return false;
                    }
                    if gf != "ALL" && r.grade != gf {
                        return false;
                    }
                    if tf != "ALL" && r.terrain != tf {
                        return false;
                    }
                    if yf != "ALL" && r.year_label != yf {
                        return false;
                    }
                    if !q.is_empty() {
                        let dist_label = if r.distance_bucket == "Short" {
                            "Sprint"
                        } else {
                            &r.distance_bucket
                        };
                        let hay = format!(
                            "{} {} {}/{} {} {} {}",
                            r.name, r.track, dist_label, r.terrain, r.category, r.grade, r.month_label
                        )
                        .to_lowercase();
                        if !hay.contains(&q) {
                            return false;
                        }
                    }
                    true
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    view! {
        <div class="card stack">
            <div class="card-header" style="margin-bottom: 0; flex-wrap: wrap;">
                <div>
                    <div class="card-title">"GameTora Race Database"</div>
                    <div class="muted">
                        "Scraped from gametora.com/umamusume/races · Click Plan to assign directly to that turn"
                    </div>
                </div>
                <span class="pill gold">
                    {move || format!("{} races shown", filtered.get().len())}
                </span>
            </div>

            <div style="display: grid; grid-template-columns: 2fr 1fr 1fr 1fr auto; gap: 8px; align-items: center;">
                <input
                    class="input"
                    type="text"
                    placeholder="Search race name, track (Tokyo, Nakayama...), distance..."
                    prop:value=search
                    on:input=move |ev| set_search.set(event_target_value(&ev))
                />
                <CustomSelect
                    options=vec![
                        SelectOption { value: "ALL".into(), label: "All Grades".into() },
                        SelectOption { value: "G1".into(), label: "G1".into() },
                        SelectOption { value: "G2".into(), label: "G2".into() },
                        SelectOption { value: "G3".into(), label: "G3".into() },
                        SelectOption { value: "OP".into(), label: "OP".into() },
                        SelectOption { value: "Pre-OP".into(), label: "Pre-OP".into() },
                    ]
                    value=grade_filter.into()
                    on_change=Callback::new(move |v| set_grade_filter.set(v))
                />
                <CustomSelect
                    options=vec![
                        SelectOption { value: "ALL".into(), label: "All Terrain".into() },
                        SelectOption { value: "Turf".into(), label: "Turf".into() },
                        SelectOption { value: "Dirt".into(), label: "Dirt".into() },
                    ]
                    value=terrain_filter.into()
                    on_change=Callback::new(move |v| set_terrain_filter.set(v))
                />
                <CustomSelect
                    options=vec![
                        SelectOption { value: "ALL".into(), label: "All Years".into() },
                        SelectOption { value: "Junior".into(), label: "Junior (Y1)".into() },
                        SelectOption { value: "Classic".into(), label: "Classic (Y2)".into() },
                        SelectOption { value: "Senior".into(), label: "Senior (Y3)".into() },
                    ]
                    value=year_filter.into()
                    on_change=Callback::new(move |v| set_year_filter.set(v))
                />
                <button
                    class=move || if only_turn.get() { "btn btn-primary" } else { "btn" }
                    on:click=move |_| set_only_turn.update(|v| *v = !*v)
                >
                    {move || format!("Turn {} Only", selected_turn.get())}
                </button>
            </div>

            <div class="table-wrap" style="max-height: 62vh; overflow-y: auto;">
                <table class="race-table">
                    <thead>
                        <tr>
                            <th>"Turn"</th>
                            <th>"Date"</th>
                            <th>"Grade"</th>
                            <th>"Race"</th>
                            <th>"Course"</th>
                            <th>"Type / Ground"</th>
                            <th>"Fans Req."</th>
                            <th>"1st Fans"</th>
                            <th>""</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            let cur_turn = selected_turn.get();
                            filtered
                                .get()
                                .into_iter()
                                .map(|race| {
                                    let is_cur = race.turn == cur_turn;
                                    let grade_class = match race.grade.as_str() {
                                        "G1" => "pill gold",
                                        "G2" => "pill blue",
                                        "G3" => "pill green",
                                        _ => "pill",
                                    };
                                    let r_for_btn = race.clone();
                                    view! {
                                        <tr class=if is_cur { "current-turn-row" } else { "" }>
                                            <td style="font-family: 'Outfit', sans-serif; font-weight: 800;">
                                                {format!("T{:02}", race.turn)}
                                            </td>
                                            <td class="muted" style="white-space: nowrap;">
                                                {format!("{} · {} {}", race.year_label, race.half_label, race.month_label)}
                                            </td>
                                            <td><span class=grade_class>{race.grade.clone()}</span></td>
                                            <td>
                                                <div style="font-weight: 600;">{race.name.clone()}</div>
                                                <a
                                                    href=race.gametora_url.clone()
                                                    target="_blank"
                                                    rel="noreferrer"
                                                    style="font-size: 10.5px; color: #60a5fa; text-decoration: none;"
                                                >
                                                    "GameTora ↗"
                                                </a>
                                            </td>
                                            <td style="white-space: nowrap;">
                                                {format!("{} {}m", race.track, race.distance)}
                                            </td>
                                            <td>
                                                <span class="pill">
                                                    {format!(
                                                        "{}/{}",
                                                        if race.distance_bucket == "Short" { "Sprint" } else { &race.distance_bucket },
                                                        race.terrain
                                                    )}
                                                </span>
                                            </td>
                                            <td class="muted">{format_num(race.fans_needed)}</td>
                                            <td style="color: #fde047; font-weight: 600;">
                                                {format!("+{}", format_num(race.fans_1st))}
                                            </td>
                                            <td>
                                                <button
                                                    class="btn btn-sm btn-primary"
                                                    on:click=move |_| on_plan_race.call(r_for_btn.clone())
                                                >
                                                    {format!("Plan T{}", race.turn)}
                                                </button>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view()
                        }}
                    </tbody>
                </table>
            </div>
        </div>
    }
}
