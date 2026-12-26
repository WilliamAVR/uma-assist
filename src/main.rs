mod components;
mod models;
mod storage;

use components::action_icon::ActionIcon;
use components::custom_select::{CustomSelect, SelectOption};
use components::goddess_panel::GoddessPanel;
use components::race_browser::RaceBrowser;
use components::stat_graph::StatGraphs;
use leptos::*;
use models::{
    check_burst_feasibility, compute_burst_overlay, compute_timeline, format_num,
    get_turn_info, load_grandmasters, load_races, recommend_fragment_for_turn,
    BurstStatus, CareerPlan, GoddessId, InsightFragment, RaceEntry, StatBlock,
    StatKey, TurnActionType, TurnPlan, TOTAL_TURNS,
};
use storage::{
    apply_and_save_theme, download_json, load_careers, load_target_rates, load_theme,
    save_careers, save_target_rates,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Timeline,
    Goddesses,
    Races,
    Graphs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PhaseFilter {
    Junior,
    Classic,
    Senior,
    Extended,
}

fn next_frag_id() -> String {
    let t = js_sys::Date::now() as u64;
    let r = (js_sys::Math::random() * 1_000_000.0) as u64;
    format!("f-{t}-{r}")
}

fn app_root() -> impl IntoView {
    let gm = store_value(load_grandmasters());
    let races = store_value(load_races());

    let initial_careers = load_careers();
    let first_id = initial_careers[0].id.clone();

    let (careers, set_careers) = create_signal(initial_careers);
    let (active_career_id, set_active_career_id) = create_signal(first_id);
    let (selected_turn, set_selected_turn) = create_signal(1usize);
    let (active_tab, set_active_tab) = create_signal(ActiveTab::Timeline);
    let (phase_filter, set_phase_filter) = create_signal(PhaseFilter::Junior);
    let (turn_modal_open, set_turn_modal_open) = create_signal(false);
    let (turn_modal_closing, set_turn_modal_closing) = create_signal(false);
    let (race_drain_open, set_race_drain_open) = create_signal(false);
    let (race_drain_custom, set_race_drain_custom) = create_signal("15".to_string());
    let (rest_popup_open, set_rest_popup_open) = create_signal(false);
    let (rest_custom, set_rest_custom) = create_signal("50".to_string());
    let (rec_popup_open, set_rec_popup_open) = create_signal(false);
    let (rec_custom_mood, set_rec_custom_mood) = create_signal("1".to_string());
    let (rec_custom_energy, set_rec_custom_energy) = create_signal("30".to_string());
    let (theme, set_theme) = create_signal(load_theme());
    let (target_rates, set_target_rates) = create_signal(load_target_rates());
    let is_light_theme = Signal::derive(move || theme.get() == "light");
    let last_turn_click = store_value((0usize, 0.0_f64));

    create_effect(move |_| {
        apply_and_save_theme(&theme.get());
    });

    create_effect(move |_| {
        save_target_rates(&target_rates.get());
    });

    let open_turn_modal = move || {
        set_turn_modal_closing.set(false);
        set_turn_modal_open.set(true);
    };

    let close_turn_modal = move || {
        if !turn_modal_open.get_untracked() || turn_modal_closing.get_untracked() {
            return;
        }
        set_turn_modal_closing.set(true);
        set_timeout(
            move || {
                set_turn_modal_open.set(false);
                set_turn_modal_closing.set(false);
            },
            std::time::Duration::from_millis(130),
        );
    };

    // Persist careers to localStorage whenever they change
    create_effect(move |_| {
        let list = careers.get();
        save_careers(&list);
    });

    let active_career = create_memo(move |_| {
        let list = careers.get();
        let id = active_career_id.get();
        list.iter()
            .find(|c| c.id == id)
            .cloned()
            .unwrap_or_else(|| list[0].clone())
    });

    let snapshots = create_memo(move |_| {
        let c = active_career.get();
        gm.with_value(|g| compute_timeline(&c, g.hard_caps))
    });

    let current_snapshot = create_memo(move |_| {
        let snaps = snapshots.get();
        let t = selected_turn.get().clamp(1, TOTAL_TURNS);
        snaps[t - 1].clone()
    });

    let goddess_snapshot = create_memo(move |_| {
        let snaps = snapshots.get();
        let t = selected_turn.get().clamp(3, TOTAL_TURNS);
        snaps[t - 1].clone()
    });

    let current_turn_plan = create_memo(move |_| {
        let c = active_career.get();
        let t = selected_turn.get();
        c.turns.get(&t).cloned().unwrap_or_else(|| TurnPlan::empty(t))
    });

    let update_career = move |mutator: Box<dyn FnOnce(&mut CareerPlan)>| {
        let id = active_career_id.get();
        set_careers.update(|list| {
            if let Some(c) = list.iter_mut().find(|c| c.id == id) {
                mutator(c);
            }
        });
    };

    let update_turn = move |turn: usize, mutator: Box<dyn FnOnce(&mut TurnPlan)>| {
        let id = active_career_id.get();
        set_careers.update(|list| {
            if let Some(c) = list.iter_mut().find(|c| c.id == id) {
                let entry = c.turns.entry(turn).or_insert_with(|| TurnPlan::empty(turn));
                mutator(entry);
            }
        });
    };

    let on_plan_race = Callback::new(move |race: RaceEntry| {
        let target_turn = race.turn;
        let race_id = race.id.clone();
        let race_name = race.name.clone();
        let race_grade = race.grade.clone();
        let race_cat = race.category.clone();
        let fans_1st = race.fans_1st;

        update_turn(target_turn, Box::new(move |tp| {
            tp.action = TurnActionType::Race;
            tp.label = race_name.clone();
            tp.race_id = Some(race_id);
            tp.race_name = Some(race_name);
            tp.race_grade = Some(race_grade);
            tp.race_category = Some(race_cat);
            tp.race_placement = Some(1);
            tp.fans_delta = fans_1st;
            if tp.energy_delta == 0 {
                tp.energy_delta = -15;
            }
        }));
        set_selected_turn.set(target_turn);
        set_active_tab.set(ActiveTab::Timeline);
        open_turn_modal();
    });

    let on_set_slot = Callback::new(move |(slot_idx, val): (usize, Option<(GoddessId, StatKey)>)| {
        let cur_t = selected_turn.get().max(3);
        let id = active_career_id.get();
        set_careers.update(|list| {
            let Some(c) = list.iter_mut().find(|c| c.id == id) else {
                return;
            };
            let prev_burst = c
                .turns
                .iter()
                .filter(|(&t, p)| t <= cur_t && p.activated_wisdom.is_some())
                .map(|(&t, _)| t)
                .max()
                .unwrap_or(0);
            let start = if prev_burst == 0 { 3 } else { prev_burst + 1 };

            let mut cursor = 0usize;
            for t in start..=cur_t {
                if let Some(tp) = c.turns.get_mut(&t) {
                    let main_len = tp.fragments_gained.len();
                    if slot_idx < cursor + main_len {
                        let local = slot_idx - cursor;
                        if let Some((g, st)) = val {
                            tp.fragments_gained[local] = InsightFragment {
                                id: next_frag_id(),
                                goddess: g,
                                stat: st,
                            };
                        } else {
                            tp.fragments_gained.remove(local);
                        }
                        return;
                    }
                    cursor += main_len;

                    if tp.extra_fragment.is_some() {
                        if slot_idx == cursor {
                            tp.extra_fragment = val.map(|(g, st)| InsightFragment {
                                id: next_frag_id(),
                                goddess: g,
                                stat: st,
                            });
                            return;
                        }
                        cursor += 1;
                    }
                }
            }

            if let Some((g, st)) = val {
                let entry = c.turns.entry(cur_t).or_insert_with(|| TurnPlan::empty(cur_t));
                entry.fragments_gained.push(InsightFragment {
                    id: next_frag_id(),
                    goddess: g,
                    stat: st,
                });
            }
        });
        if selected_turn.get_untracked() < 3 {
            set_selected_turn.set(3);
        }
    });

    let on_activate_wisdom = Callback::new(move |goddess: GoddessId| {
        let t = selected_turn.get();
        let c = active_career.get();
        let currently_same = c
            .turns
            .get(&t)
            .and_then(|p| p.activated_wisdom)
            == Some(goddess);
        if !currently_same && !check_burst_feasibility(&c, t).allowed {
            return;
        }
        update_turn(t, Box::new(move |tp| {
            if tp.activated_wisdom == Some(goddess) {
                tp.activated_wisdom = None;
            } else {
                tp.activated_wisdom = Some(goddess);
            }
        }));
    });

    let on_clear_turn_fragments = Callback::new(move |_: ()| {
        let t = selected_turn.get();
        update_turn(t, Box::new(|tp| {
            tp.fragments_gained.clear();
        }));
    });

    let on_new_career = move |_| {
        let idx = careers.get().len() + 1;
        let new_id = format!("run-{}", js_sys::Date::now() as u64);
        let plan = CareerPlan::new(new_id.clone(), format!("Grandmasters Run #{idx}"));
        set_careers.update(|list| list.push(plan));
        set_active_career_id.set(new_id);
        set_selected_turn.set(1);
    };

    let on_export_json = move |_| {
        let c = active_career.get();
        if let Ok(json) = serde_json::to_string_pretty(&c) {
            let safe_name = c
                .name
                .to_lowercase()
                .replace(' ', "-")
                .chars()
                .filter(|ch| ch.is_alphanumeric() || *ch == '-')
                .collect::<String>();
            download_json(&format!("{safe_name}.json"), &json);
        }
    };

    view! {
        <div class="app-shell">
            // Topbar
            <header class="topbar" style="flex-direction: column; align-items: stretch; gap: 14px;">
                <div class="topbar-top-grid" style="display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 16px;">
                    <div class="brand" style="justify-self: start; width: 175px; justify-content: center;">
                        <img
                            src="assets/logo.png?v=3"
                            alt="Uma Assist"
                            style="height: 96px; width: auto; display: block; object-fit: contain; flex-shrink: 0; background: none; border: none; outline: none; box-shadow: none;"
                        />
                    </div>

                    <div class="topbar-title-block" style="display: flex; flex-direction: column; align-items: center; text-align: center; gap: 5px;">
                        <div class="brand-title" style="font-size: 24px; letter-spacing: -0.02em;">"Uma Assist · Grandmasters"</div>
                        <div class="brand-sub" style="justify-content: center; flex-wrap: wrap;">
                            <span>"Global Career Planner"</span>
                            <span class="pill gold">"Rust + WASM"</span>
                            <span class="pill blue">
                                {move || format!("{} GameTora Races", races.with_value(|r| r.len()))}
                            </span>
                        </div>
                    </div>

                    <div class="row" style="justify-self: end; gap: 8px;">
                        <button
                            class="btn"
                            style="padding: 10px 14px; font-size: 13px; font-weight: 700; min-height: 44px; white-space: nowrap;"
                            title="Switch between Dark and Light mode"
                            on:click=move |_| {
                                set_theme.update(|t| {
                                    *t = if t == "dark" {
                                        "light".to_string()
                                    } else {
                                        "dark".to_string()
                                    };
                                });
                            }
                        >
                            {move || if theme.get() == "dark" { "☀ Light" } else { "☾ Dark" }}
                        </button>
                        <button
                            class="btn btn-danger"
                            style="padding: 10px 20px; font-size: 13.5px; font-weight: 700; min-height: 44px;"
                            title="Clear all turns, bursts, fragments, and reset stats/energy/mood to base"
                            on:click=move |_| {
                                update_career(Box::new(|c| {
                                    c.turns.clear();
                                    c.base_stats = StatBlock {
                                        spd: 100, sta: 100, pwr: 100, gut: 100, wit: 100, sp: 120,
                                    };
                                    c.base_energy = 100;
                                    c.base_mood = 3;
                                }));
                                set_selected_turn.set(1);
                            }
                        >
                            "Full Reset"
                        </button>
                    </div>
                </div>

                <div class="row-between" style="flex-wrap: wrap; gap: 12px;">
                    <div class="row" style="flex-wrap: wrap; gap: 8px;">
                        <div style="width: 195px;">
                            {move || {
                                let opts: Vec<SelectOption> = careers
                                    .get()
                                    .into_iter()
                                    .map(|c| SelectOption { value: c.id, label: c.name })
                                    .collect();
                                view! {
                                    <CustomSelect
                                        options=opts
                                        value=active_career_id.into()
                                        on_change=Callback::new(move |v| set_active_career_id.set(v))
                                        min_width="175px"
                                    />
                                }
                            }}
                        </div>
                        <button class="btn btn-sm" on:click=on_new_career>"+ New"</button>
                        <button class="btn btn-sm" on:click=on_export_json>"Export JSON"</button>

                        <div class="nav-tabs" style="flex-wrap: wrap;">
                            <button
                                class=move || if active_tab.get() == ActiveTab::Timeline { "nav-tab active" } else { "nav-tab" }
                                on:click=move |_| set_active_tab.set(ActiveTab::Timeline)
                            >
                                "Timeline"
                            </button>
                            <button
                                class=move || if active_tab.get() == ActiveTab::Goddesses { "nav-tab active" } else { "nav-tab" }
                                on:click=move |_| set_active_tab.set(ActiveTab::Goddesses)
                            >
                                "Goddesses"
                            </button>
                            <button
                                class=move || if active_tab.get() == ActiveTab::Races { "nav-tab active" } else { "nav-tab" }
                                on:click=move |_| set_active_tab.set(ActiveTab::Races)
                            >
                                "Races"
                            </button>
                            <button
                                class=move || if active_tab.get() == ActiveTab::Graphs { "nav-tab active" } else { "nav-tab" }
                                on:click=move |_| set_active_tab.set(ActiveTab::Graphs)
                            >
                                "Graphs"
                            </button>
                        </div>
                    </div>

                    // Larger Energy Tracker + Full Date Indicator stretched to the right corner
                    <div
                        class="row topbar-energy-bar"
                        style="flex: 1; min-width: 280px; max-width: 560px; gap: 14px; padding: 8px 14px; border: 1px solid var(--border); border-radius: 10px; background: var(--bg); min-height: 40px;"
                    >
                        <div class="row" style="flex: 1; gap: 10px;">
                            <span style="font-size: 12px; font-weight: 800; color: var(--text-muted);">"EN"</span>
                            <div class="progress-track" style="flex: 1; height: 10px;">
                                <div
                                    class="progress-fill"
                                    style=move || {
                                        let en = current_snapshot.get().energy;
                                        let col = if en >= 60 { "#22c55e" } else if en >= 35 { "#f59e0b" } else { "#ef4444" };
                                        format!("width: {en}%; background: {col};")
                                    }
                                ></div>
                            </div>
                            <span style="font-family: 'Outfit', sans-serif; font-size: 14px; font-weight: 800; min-width: 40px; text-align: right;">
                                {move || format!("{}%", current_snapshot.get().energy)}
                            </span>
                        </div>
                        <span
                            class="pill gold"
                            style="font-family: 'Outfit', sans-serif; font-weight: 800; font-size: 13px; padding: 4px 12px; white-space: nowrap;"
                        >
                            {move || {
                                let t = selected_turn.get();
                                gm.with_value(|g| get_turn_info(t, g).full_date_label)
                            }}
                        </span>
                    </div>
                </div>
            </header>

            // Main Content
            {move || match active_tab.get() {
                ActiveTab::Timeline => view! {
                    <aside class="card stack" style="width: 100%;">
                        <div class="row-between" style="flex-wrap: wrap;">
                            <div>
                                <div class="card-title">"Grandmasters Timeline (4×6 per Year)"</div>
                                <div class="muted">"Click a turn to select it for bursts, double-click to open its editor popup"</div>
                            </div>
                            <div class="row">
                                <span class="pill">"78 Turns"</span>
                                <button
                                    class="btn btn-sm btn-primary"
                                    on:click=move |_| open_turn_modal()
                                >
                                    {move || format!("Edit T{:02}", selected_turn.get())}
                                </button>
                            </div>
                        </div>

                        // Burst (Divine Wisdom) selector for the selected turn
                        <div
                            class="stack"
                            style="gap: 8px; padding: 10px 12px; border: 1px solid var(--border); border-radius: 10px; background: var(--bg);"
                        >
                            <div class="row-between" style="flex-wrap: wrap; gap: 8px;">
                                <div class="row" style="gap: 8px; flex-wrap: wrap;">
                                    <span class="dim" style="font-weight: 700; text-transform: uppercase;">
                                        {move || {
                                            let t = selected_turn.get();
                                            let compact = gm.with_value(|g| get_turn_info(t, g).compact_label);
                                            format!("Burst on T{t:02} ({compact}):")
                                        }}
                                    </span>
                                    {GoddessId::ALL
                                        .into_iter()
                                        .map(|g| {
                                            let is_active = move || current_turn_plan.get().activated_wisdom == Some(g);
                                            let is_blocked = move || {
                                                let t = selected_turn.get();
                                                let c = active_career.get();
                                                let overlay = compute_burst_overlay(&c);
                                                let is_ruined = matches!(
                                                    overlay.analyses.get(&t).map(|a| &a.status),
                                                    Some(BurstStatus::Ruined { .. })
                                                );
                                                if is_ruined {
                                                    return true;
                                                }
                                                !is_active() && !check_burst_feasibility(&c, t).allowed
                                            };
                                            view! {
                                                <button
                                                    class="btn btn-sm"
                                                    disabled=is_blocked
                                                    style=move || {
                                                        if is_active() {
                                                            format!(
                                                                "border-color: {}; background: {}; color: {}; font-weight: 800;",
                                                                g.color(), g.soft_bg(), g.color()
                                                            )
                                                        } else {
                                                            format!("border-color: {};", g.border())
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        let t = selected_turn.get();
                                                        let c = active_career.get();
                                                        let overlay = compute_burst_overlay(&c);
                                                        if matches!(overlay.analyses.get(&t).map(|a| &a.status), Some(BurstStatus::Ruined { .. })) {
                                                            return;
                                                        }
                                                        let same = c.turns.get(&t).and_then(|p| p.activated_wisdom) == Some(g);
                                                        if !same && !check_burst_feasibility(&c, t).allowed {
                                                            return;
                                                        }
                                                        update_turn(t, Box::new(move |p| {
                                                            if p.activated_wisdom == Some(g) {
                                                                p.activated_wisdom = None;
                                                            } else {
                                                                p.activated_wisdom = Some(g);
                                                            }
                                                        }));
                                                    }
                                                >
                                                    {format!("✦ {} ({})", g.short_color_name(), g.name())}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                                <button
                                    class="btn btn-sm"
                                    disabled={move || {
                                        let t = selected_turn.get();
                                        let c = active_career.get();
                                        let overlay = compute_burst_overlay(&c);
                                        let is_ruined = matches!(
                                            overlay.analyses.get(&t).map(|a| &a.status),
                                            Some(BurstStatus::Ruined { .. })
                                        );
                                        is_ruined || current_turn_plan.get().activated_wisdom.is_none()
                                    }}
                                    on:click=move |_| {
                                        let t = selected_turn.get();
                                        let c = active_career.get();
                                        let overlay = compute_burst_overlay(&c);
                                        if matches!(overlay.analyses.get(&t).map(|a| &a.status), Some(BurstStatus::Ruined { .. })) {
                                            return;
                                        }
                                        update_turn(t, Box::new(|p| p.activated_wisdom = None));
                                    }
                                >
                                    "Clear Burst"
                                </button>
                            </div>
                            {move || {
                                let t = selected_turn.get();
                                let c = active_career.get();
                                let overlay = compute_burst_overlay(&c);
                                if let Some(analysis) = overlay.analyses.get(&t) {
                                    match &analysis.status {
                                        BurstStatus::Ruined { reason, .. } => {
                                            return view! {
                                                <div style="font-size: 11.5px; color: #fca5a5; background: rgba(239,68,68,0.12); border: 1px solid rgba(239,68,68,0.45); border-radius: 8px; padding: 6px 10px;">
                                                    {format!("🔒 {reason}")}
                                                </div>
                                            }.into_view();
                                        }
                                        BurstStatus::Contested { other, need_to_force } => {
                                            return view! {
                                                <div style=format!(
                                                    "font-size: 11.5px; color: #fef08a; background: linear-gradient(135deg, {}, {}); border: 1px solid {}; border-radius: 8px; padding: 6px 10px;",
                                                    analysis.intended.soft_bg(),
                                                    other.soft_bg(),
                                                    analysis.intended.border()
                                                )>
                                                    {format!(
                                                        "⚠ Contested burst ({} vs {}): need {} more {} fragment(s) to guarantee {} (highlighted turns). Fix the '!' critical slot to unlock.",
                                                        analysis.intended.short_color_name(),
                                                        other.short_color_name(),
                                                        need_to_force,
                                                        analysis.intended.short_color_name(),
                                                        analysis.intended.short_color_name()
                                                    )}
                                                </div>
                                            }.into_view();
                                        }
                                        BurstStatus::Ok => {}
                                    }
                                }
                                let check = check_burst_feasibility(&c, t);
                                if let Some(reason) = check.reason {
                                    view! {
                                        <div style="font-size: 11.5px; color: #fca5a5; background: rgba(239,68,68,0.1); border: 1px solid rgba(239,68,68,0.35); border-radius: 8px; padding: 6px 10px;">
                                            {format!("⛔ {reason}")}
                                        </div>
                                    }.into_view()
                                } else if let Some(rec) = recommend_fragment_for_turn(&c, t) {
                                    view! {
                                        <div style=format!(
                                            "font-size: 11.5px; color: {}; background: {}; border: 1px solid {}; border-radius: 8px; padding: 6px 10px;",
                                            rec.recommended_goddess.color(),
                                            rec.recommended_goddess.soft_bg(),
                                            rec.recommended_goddess.border()
                                        )>
                                            {format!("💡 {}", rec.message)}
                                        </div>
                                    }.into_view()
                                } else {
                                    view! {
                                        <div class="dim">
                                            {format!("Eligible for burst (ready before T{t:02}: {}/8 · max possible: {}/8)", check.frags_ready_before, check.max_possible_by_turn)}
                                        </div>
                                    }.into_view()
                                }
                            }}
                        </div>

                            <div class="phase-tabs" style="grid-template-columns: repeat(4, 1fr);">
                                {[
                                    (PhaseFilter::Junior, "Y1 · Junior"),
                                    (PhaseFilter::Classic, "Y2 · Classic"),
                                    (PhaseFilter::Senior, "Y3 · Senior"),
                                    (PhaseFilter::Extended, "Ext · Finale"),
                                ]
                                    .into_iter()
                                    .map(|(pf, label)| {
                                        view! {
                                            <button
                                                class=move || if phase_filter.get() == pf { "phase-tab active" } else { "phase-tab" }
                                                on:click=move |_| set_phase_filter.set(pf)
                                            >
                                                {label}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>

                            <div class="timeline-scroll" style="overflow: visible;">
                                {move || {
                                    let pf = phase_filter.get();
                                    let c = active_career.get();
                                    let sel = selected_turn.get();
                                    let overlay = compute_burst_overlay(&c);
                                    let highlights = &overlay.highlights;
                                    let analyses = &overlay.analyses;

                                    let groups: Vec<(&str, &str, std::ops::RangeInclusive<usize>, PhaseFilter)> = vec![
                                        ("Junior Year (Y1)", "24 turns", 1..=24, PhaseFilter::Junior),
                                        ("Classic Year (Y2)", "24 turns", 25..=48, PhaseFilter::Classic),
                                        ("Senior Year (Y3)", "24 turns", 49..=72, PhaseFilter::Senior),
                                        ("Extended & Finale", "6 turns", 73..=78, PhaseFilter::Extended),
                                    ];

                                    groups
                                        .into_iter()
                                        .filter(|(_, _, _, group_pf)| pf == *group_pf)
                                        .map(|(heading, sub, range, _)| {
                                            view! {
                                                <div class="year-section">
                                                    <div class="year-header">
                                                        <span>{heading}</span>
                                                        <span class="dim">{sub}</span>
                                                    </div>
                                                    <div class="turn-grid">
                                                        {range
                                                            .map(|t| {
                                                                let info = gm.with_value(|g| get_turn_info(t, g));
                                                                let plan = c.turns.get(&t);
                                                                let is_scen = info.scenario_race.is_some();
                                                                let is_finale = t == TOTAL_TURNS;
                                                                let action = if is_finale {
                                                                    TurnActionType::Race
                                                                } else {
                                                                    plan.map(|p| p.action).unwrap_or(TurnActionType::Unplanned)
                                                                };
                                                                let is_sel = sel == t;

                                                                let mut cls = String::from("turn-cell");
                                                                if is_sel { cls.push_str(" selected"); }
                                                                if is_scen { cls.push_str(" scenario-race"); }
                                                                if info.is_summer_camp { cls.push_str(" summer-camp"); }

                                                                let wisdom = plan.and_then(|p| p.activated_wisdom);
                                                                let analysis = analyses.get(&t);
                                                                let chain_hl = highlights.get(&t).copied();
                                                                let is_ruined_burst = matches!(
                                                                    analysis.map(|a| &a.status),
                                                                    Some(BurstStatus::Ruined { .. })
                                                                );
                                                                let wisdom_style = if let Some(a) = analysis {
                                                                    match &a.status {
                                                                        BurstStatus::Contested { other, .. } => {
                                                                            format!(
                                                                                "border: 1.5px solid {}; background: linear-gradient(135deg, {} 0%, {} 100%); box-shadow: inset 0 0 10px {};",
                                                                                a.intended.color(),
                                                                                a.intended.soft_bg(),
                                                                                other.soft_bg(),
                                                                                a.intended.soft_bg()
                                                                            )
                                                                        }
                                                                        BurstStatus::Ruined { forced_color, .. } => {
                                                                            format!(
                                                                                "border: 1.5px solid {}; background: {}; opacity: 0.92; box-shadow: inset 0 0 12px {};",
                                                                                forced_color.color(),
                                                                                forced_color.soft_bg(),
                                                                                forced_color.soft_bg()
                                                                            )
                                                                        }
                                                                        BurstStatus::Ok => {
                                                                            format!(
                                                                                "border: 1.5px solid {}; background: {}; box-shadow: inset 0 0 12px {};",
                                                                                a.intended.color(),
                                                                                a.intended.soft_bg(),
                                                                                a.intended.soft_bg()
                                                                            )
                                                                        }
                                                                    }
                                                                } else if let Some(w) = wisdom {
                                                                    format!(
                                                                        "border: 1.5px solid {}; background: {}; box-shadow: inset 0 0 12px {};",
                                                                        w.color(),
                                                                        w.soft_bg(),
                                                                        w.soft_bg()
                                                                    )
                                                                } else if let Some(hl) = chain_hl {
                                                                    let grad_start = match hl.goddess {
                                                                        GoddessId::Darley => "rgba(239, 68, 68, 0.30)",
                                                                        GoddessId::Byerley => "rgba(59, 130, 246, 0.30)",
                                                                        GoddessId::Godolphin => "rgba(234, 179, 8, 0.28)",
                                                                    };
                                                                    format!(
                                                                        "border-color: {}; background: linear-gradient(135deg, {grad_start} 0%, rgba(255, 255, 255, 0.02) 72%);",
                                                                        hl.goddess.border()
                                                                    )
                                                                } else {
                                                                    String::new()
                                                                };

                                                                let short_title = if let Some(p) = plan {
                                                                    if !p.label.is_empty() {
                                                                        p.label.clone()
                                                                    } else if p.action != TurnActionType::Unplanned {
                                                                        p.action.label().to_string()
                                                                    } else if let Some(ref sr) = info.scenario_race {
                                                                        sr.key.clone()
                                                                    } else {
                                                                        "—".to_string()
                                                                    }
                                                                } else if let Some(ref sr) = info.scenario_race {
                                                                    sr.key.clone()
                                                                } else {
                                                                    "—".to_string()
                                                                };

                                                                let tooltip = format!("T{t:02} · {} — {short_title}", info.date_label);
                                                                let frags = plan.map(|p| p.all_fragments()).unwrap_or_default();

                                                                view! {
                                                                    <button
                                                                        class=cls
                                                                        style=wisdom_style
                                                                        title=tooltip
                                                                        on:click=move |_| {
                                                                            let now = js_sys::Date::now();
                                                                            let (prev_t, prev_ts) = last_turn_click.get_value();
                                                                            if prev_t == t && (now - prev_ts) < 420.0 {
                                                                                last_turn_click.set_value((0, 0.0));
                                                                                set_selected_turn.set(t);
                                                                                open_turn_modal();
                                                                            } else {
                                                                                last_turn_click.set_value((t, now));
                                                                                set_selected_turn.set(t);
                                                                            }
                                                                        }
                                                                    >
                                                                        <div class="turn-cell-top">
                                                                            <span class="turn-num" style="font-size: 11px;">{format!("T{t:02}")}</span>
                                                                            <span class="turn-date" style="font-size: 9.5px;">{info.short_label}</span>
                                                                        </div>
                                                                        <div class="turn-cell-mid">
                                                                            <ActionIcon action=action is_light=is_light_theme size=13 />
                                                                            <span class="turn-cell-label">{short_title}</span>
                                                                        </div>
                                                                        <div class="turn-cell-bottom">
                                                                            <div class="row" style="gap: 2px; flex-wrap: nowrap; overflow: hidden;">
                                                                                {frags
                                                                                    .into_iter()
                                                                                    .take(4)
                                                                                    .map(|f| {
                                                                                        view! {
                                                                                            <span
                                                                                                class="frag-dot"
                                                                                                style=format!("width: 6px; height: 6px; background: {};", f.goddess.color())
                                                                                            ></span>
                                                                                        }
                                                                                    })
                                                                                    .collect_view()}
                                                                            </div>
                                                                            {if let Some(a) = analysis {
                                                                                let disp = a.display_primary;
                                                                                let badge_txt = if is_ruined_burst {
                                                                                    format!("🔒{}", disp.short_color_name())
                                                                                } else if let Some(other) = a.display_secondary {
                                                                                    format!("{} / {}", disp.short_color_name(), other.short_color_name())
                                                                                } else {
                                                                                    format!("✦{}", disp.short_color_name())
                                                                                };
                                                                                view! {
                                                                                    <span
                                                                                        class="pill"
                                                                                        style=format!("padding: 0 4px; font-size: 8.5px; line-height: 1.3; border-color: {}; color: {}; background: {};", disp.border(), disp.color(), disp.soft_bg())
                                                                                    >
                                                                                        {badge_txt}
                                                                                    </span>
                                                                                }.into_view()
                                                                            } else if let Some(hl) = chain_hl {
                                                                                let badge_title = if hl.is_wrong {
                                                                                    format!("Wrong color on critical {} slot for T{:02} {} burst!", hl.slot_label, hl.target_turn, hl.goddess.short_color_name())
                                                                                } else if hl.is_force {
                                                                                    format!("Recommended turn to force T{:02} {} burst", hl.target_turn, hl.goddess.short_color_name())
                                                                                } else {
                                                                                    format!("Crucial {} fragment turn for T{:02} {} burst", hl.slot_label, hl.target_turn, hl.goddess.short_color_name())
                                                                                };
                                                                                view! {
                                                                                    <div class="row" style="gap: 3px;">
                                                                                        <span
                                                                                            class="pill"
                                                                                            title=badge_title
                                                                                            style=format!("padding: 0 4px; font-size: 8.5px; line-height: 1.3; border-color: {}; color: {}; font-weight: 800;", hl.goddess.color(), hl.goddess.color())
                                                                                        >
                                                                                            {hl.slot_label}
                                                                                        </span>
                                                                                        {if hl.is_wrong {
                                                                                            view! {
                                                                                                <span
                                                                                                    title="Wrong critical fragment color!"
                                                                                                    style="display: inline-grid; place-items: center; width: 14px; height: 14px; border-radius: 50%; background: #ef4444; color: #fff; font-size: 9.5px; font-weight: 900; line-height: 1;"
                                                                                                >
                                                                                                    "!"
                                                                                                </span>
                                                                                            }.into_view()
                                                                                        } else {
                                                                                            ().into_view()
                                                                                        }}
                                                                                    </div>
                                                                                }.into_view()
                                                                            } else if let Some(ref sr) = info.scenario_race {
                                                                                view! { <span class="pill gold" style="padding: 0 4px; font-size: 8.5px; line-height: 1.3;">{sr.key.clone()}</span> }.into_view()
                                                                            } else {
                                                                                ().into_view()
                                                                            }}
                                                                        </div>
                                                                    </button>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </div>
                        </aside>
                    }.into_view(),

                    ActiveTab::Goddesses => view! {
                        <section style="max-width: 780px; width: 100%; margin: 0 auto;">
                            <GoddessPanel
                                snapshot=goddess_snapshot
                                on_set_slot=on_set_slot
                                on_activate_wisdom=on_activate_wisdom
                            />
                        </section>
                    }.into_view(),

                ActiveTab::Races => view! {
                    <RaceBrowser
                        races=races
                        selected_turn=selected_turn
                        on_plan_race=on_plan_race
                    />
                }.into_view(),

                ActiveTab::Graphs => {
                    let base_stats = Signal::derive(move || active_career.get().base_stats);
                    view! {
                        <StatGraphs
                            snapshots=snapshots
                            selected_turn=selected_turn
                            base_stats=base_stats
                            target_rates=target_rates
                            set_target_rates=set_target_rates
                            is_light=is_light_theme
                        />
                    }.into_view()
                }
            }}

            // Turn Editor Modal Popup (opened when pressing any turn in the Timeline)
            {move || {
                if !turn_modal_open.get() {
                    return ().into_view();
                }
                view! {
                    <div
                        class=move || if turn_modal_closing.get() { "modal-backdrop closing" } else { "modal-backdrop" }
                        on:click=move |_| close_turn_modal()
                        on:contextmenu=move |ev| {
                            ev.prevent_default();
                            close_turn_modal();
                        }
                    >
                        <section
                            class=move || if turn_modal_closing.get() { "modal stack closing" } else { "modal stack" }
                            style="max-width: 820px;"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            {move || {
                                let t = selected_turn.get();
                                let info = gm.with_value(|g| get_turn_info(t, g));
                                let tp = current_turn_plan.get();
                                let turn_races = races.with_value(|all| {
                                    all.iter().filter(|r| r.turn == t).cloned().collect::<Vec<_>>()
                                });

                                view! {
                                    // Header & Prev/Next
                                    <div class="row-between" style="flex-wrap: wrap;">
                                        <div>
                                            <div class="row" style="gap: 8px;">
                                                <h2 style="font-size: 20px; font-weight: 800;">
                                                    {format!("Turn {t:02} · {}", info.date_label)}
                                                </h2>
                                                {if info.is_summer_camp {
                                                    view! { <span class="pill red">"Summer Camp"</span> }.into_view()
                                                } else {
                                                    ().into_view()
                                                }}
                                            </div>
                                            <div class="muted">"Log your choice, stat gains, race outcome, and Insight Fragments"</div>
                                        </div>
                                        <div class="row">
                                            <button
                                                class="btn btn-sm"
                                                style="white-space: nowrap;"
                                                disabled={t <= 1}
                                                on:click=move |_| set_selected_turn.set(t.saturating_sub(1).max(1))
                                            >
                                                "← Prev"
                                            </button>
                                            <button
                                                class="btn btn-sm"
                                                style="white-space: nowrap;"
                                                disabled={t >= TOTAL_TURNS}
                                                on:click=move |_| set_selected_turn.set((t + 1).min(TOTAL_TURNS))
                                            >
                                                "Next →"
                                            </button>
                                            <button
                                                class="btn btn-sm btn-danger"
                                                on:click=move |_| {
                                                    let id = active_career_id.get();
                                                    set_careers.update(|list| {
                                                        if let Some(c) = list.iter_mut().find(|c| c.id == id) {
                                                            c.turns.remove(&t);
                                                        }
                                                    });
                                                }
                                            >
                                                "Clear"
                                            </button>
                                            <button
                                                class="btn btn-sm"
                                                on:click=move |_| close_turn_modal()
                                            >
                                                "Close ×"
                                            </button>
                                        </div>
                                    </div>

                                    // Scenario Race Banner
                                    {info.scenario_race.as_ref().map(|sr| {
                                        let dom = current_snapshot.get().dominant_category;
                                        view! {
                                            <div style="border: 1px solid rgba(234,179,8,0.45); background: rgba(234,179,8,0.1); border-radius: 12px; padding: 12px;">
                                                <div class="row-between">
                                                    <div style="font-weight: 800; color: #fde047;">
                                                        {format!("♛ {} — {}", sr.key, sr.name)}
                                                    </div>
                                                    <span class="pill gold">{format!("Projected: {}", dom.as_str())}</span>
                                                </div>
                                                <div class="muted" style="margin-top: 4px; color: #fef08a;">
                                                    {sr.description.clone()}
                                                </div>
                                            </div>
                                        }
                                    })}

                                    // Action Picker (T24/T48/T72 have a regular turn BEFORE the end-of-year race; only T78 Finale is Race-only)
                                    <div>
                                        <div class="row-between" style="margin-bottom: 6px;">
                                            <div class="dim" style="font-weight: 700; text-transform: uppercase;">
                                                {if t == 24 || t == 48 || t == 72 {
                                                    "Regular Turn Action (Before Year-End Race)"
                                                } else {
                                                    "Action"
                                                }}
                                            </div>
                                            {if t == TOTAL_TURNS {
                                                view! { <span class="pill gold">"Race Only (Finale Locked)"</span> }.into_view()
                                            } else if info.scenario_race.is_some() {
                                                view! { <span class="pill gold">"Regular Turn + Year-End Race"</span> }.into_view()
                                            } else {
                                                ().into_view()
                                            }}
                                        </div>
                                        {if t == TOTAL_TURNS {
                                            let sr_opt = info.scenario_race.as_ref();
                                            let sr_name = sr_opt.map(|s| s.name.clone()).unwrap_or_else(|| "Grandmasters Race".to_string());
                                            let sr_key = sr_opt.map(|s| s.key.clone()).unwrap_or_else(|| "GM".to_string());
                                            let dom = current_snapshot.get().dominant_category;
                                            view! {
                                                <div class="action-grid" style="grid-template-columns: 1fr;">
                                                    <button
                                                        class="action-btn active"
                                                        style="--action-color: #facc15; flex-direction: row; justify-content: center; gap: 8px; padding: 11px 12px;"
                                                        on:click=move |_| {
                                                            let sr_name = sr_name.clone();
                                                            let cat = dom.as_str().to_string();
                                                            update_turn(t, Box::new(move |p| {
                                                                p.action = TurnActionType::Race;
                                                                if p.label.is_empty() {
                                                                    p.label = sr_name;
                                                                }
                                                                if p.race_category.is_none() {
                                                                    p.race_category = Some(cat);
                                                                }
                                                            }));
                                                        }
                                                    >
                                                        <ActionIcon action=TurnActionType::Race is_light=is_light_theme size=18 />
                                                        <span>{format!("Race — {sr_key}")}</span>
                                                    </button>
                                                </div>
                                            }.into_view()
                                        } else {
                                            view! {
                                                <div class="action-grid">
                                                    {TurnActionType::ALL
                                                        .into_iter()
                                                        .map(|act| {
                                                            let is_active = tp.action == act;
                                                            view! {
                                                                <button
                                                                    class=if is_active { "action-btn active" } else { "action-btn" }
                                                                    style=format!("--action-color: {};", act.color())
                                                                    on:click=move |_| {
                                                                        update_turn(t, Box::new(move |p| {
                                                                            p.action = act;
                                                                            if p.label.is_empty() && act != TurnActionType::Race {
                                                                                p.label = act.label().to_string();
                                                                            }
                                                                            match act {
                                                                                TurnActionType::Spd => {
                                                                                    p.energy_delta = -19;
                                                                                    p.stat_delta = StatBlock { spd: 10, sta: 0, pwr: 3, gut: 0, wit: 0, sp: 5 };
                                                                                }
                                                                                TurnActionType::Sta => {
                                                                                    p.energy_delta = -20;
                                                                                    p.stat_delta = StatBlock { spd: 0, sta: 8, pwr: 0, gut: 6, wit: 0, sp: 5 };
                                                                                }
                                                                                TurnActionType::Pwr => {
                                                                                    p.energy_delta = -20;
                                                                                    p.stat_delta = StatBlock { spd: 0, sta: 4, pwr: 9, gut: 0, wit: 0, sp: 5 };
                                                                                }
                                                                                TurnActionType::Gut => {
                                                                                    p.energy_delta = -20;
                                                                                    p.stat_delta = StatBlock { spd: 2, sta: 0, pwr: 3, gut: 9, wit: 0, sp: 5 };
                                                                                }
                                                                                TurnActionType::Wit => {
                                                                                    p.energy_delta = 5;
                                                                                    p.stat_delta = StatBlock { spd: 2, sta: 0, pwr: 0, gut: 0, wit: 8, sp: 5 };
                                                                                }
                                                                                _ => {}
                                                                            }
                                                                        }));
                                                                        if act == TurnActionType::Race {
                                                                            set_race_drain_open.set(true);
                                                                        } else if act == TurnActionType::Rest {
                                                                            set_rest_popup_open.set(true);
                                                                        } else if act == TurnActionType::Recreation {
                                                                            set_rec_popup_open.set(true);
                                                                        }
                                                                    }
                                                                >
                                                                    <ActionIcon action=act is_light=is_light_theme size=18 />
                                                                    <span>{act.label()}</span>
                                                                </button>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </div>
                                            }.into_view()
                                        }}
                                    </div>

                                    // Goddess Fragment Granted This Turn
                                    {if t < 3 {
                                        view! {
                                            <div style="border: 1px solid var(--border); background: var(--bg); border-radius: 10px; padding: 10px; font-size: 12px; color: var(--text-muted);">
                                                {format!("🔒 Goddess fragments unlock on Turn 3 (Early Feb) — unavailable on T{t:02}.")}
                                            </div>
                                        }.into_view()
                                    } else {
                                        view! {
                                    <div style="border: 1px solid var(--border); background: var(--bg); border-radius: 10px; padding: 10px;">
                                        <div class="row-between" style="margin-bottom: 8px; flex-wrap: wrap; gap: 6px;">
                                            <div class="row" style="gap: 8px;">
                                                <span class="dim" style="font-weight: 700; text-transform: uppercase;">"Goddess Fragment Granted"</span>
                                                <span class={if current_snapshot.get().fragments.len() >= 8 { "pill gold" } else { "pill" }}>
                                                    {format!("{}/8 Board", current_snapshot.get().fragments.len())}
                                                </span>
                                                <button
                                                    class={if tp.is_friendship || tp.is_objective_race || tp.fragments_gained.len() >= 2 { "btn btn-sm btn-primary" } else { "btn btn-sm" }}
                                                    style="padding: 2px 8px; font-size: 10.5px;"
                                                    on:click=move |_| {
                                                        update_turn(t, Box::new(|p| {
                                                            let next_double = !(p.is_friendship || p.is_objective_race || p.fragments_gained.len() >= 2);
                                                            p.is_friendship = next_double;
                                                            p.is_objective_race = false;
                                                            if let Some(first) = p.fragments_gained.first().cloned() {
                                                                let count = if next_double { 2 } else { 1 };
                                                                p.fragments_gained = (0..count)
                                                                    .map(|_| InsightFragment {
                                                                        id: next_frag_id(),
                                                                        goddess: first.goddess,
                                                                        stat: first.stat,
                                                                    })
                                                                    .collect();
                                                            }
                                                        }));
                                                    }
                                                >
                                                    "2×"
                                                </button>
                                            </div>
                                            <div class="row" style="gap: 6px;">
                                                {current_snapshot.get().preview_wisdom.map(|w| {
                                                    view! {
                                                        <span style=format!("font-size: 11px; font-weight: 700; color: {};", w.color())>
                                                            {format!("Next: {}", w.name())}
                                                        </span>
                                                    }
                                                })}
                                                <button
                                                    class="btn btn-sm"
                                                    style="font-size: 10px; padding: 2px 7px;"
                                                    disabled={tp.fragments_gained.is_empty() && tp.extra_fragment.is_none()}
                                                    on:click=move |_| {
                                                        update_turn(t, Box::new(|p| {
                                                            p.fragments_gained.clear();
                                                            p.extra_fragment = None;
                                                        }));
                                                    }
                                                >
                                                    "Clear Frags"
                                                </button>
                                            </div>
                                        </div>
                                        {recommend_fragment_for_turn(&active_career.get(), t).map(|rec| {
                                            view! {
                                                <div style=format!(
                                                    "font-size: 11.5px; margin-bottom: 8px; color: {}; background: {}; border: 1px solid {}; border-radius: 8px; padding: 6px 10px;",
                                                    rec.recommended_goddess.color(),
                                                    rec.recommended_goddess.soft_bg(),
                                                    rec.recommended_goddess.border()
                                                )>
                                                    {format!("💡 {}", rec.message)}
                                                </div>
                                            }
                                        })}
                                        <div class="stack" style="gap: 5px;">
                                            {GoddessId::ALL
                                                .into_iter()
                                                .map(|g| {
                                                    let cur_frag = tp.fragments_gained.first().cloned();
                                                    view! {
                                                        <div class="row" style="gap: 5px; flex-wrap: wrap;">
                                                            <span style=format!("width: 52px; font-size: 11px; font-weight: 700; color: {};", g.color())>
                                                                {g.short_color_name()}
                                                            </span>
                                                            {StatKey::ALL
                                                                .into_iter()
                                                                .map(|st| {
                                                                    let is_selected = cur_frag
                                                                        .as_ref()
                                                                        .map(|f| f.goddess == g && f.stat == st)
                                                                        .unwrap_or(false);
                                                                    view! {
                                                                        <button
                                                                            class={if is_selected { "btn btn-sm active" } else { "btn btn-sm" }}
                                                                            style=format!(
                                                                                "padding: 3px 8px; font-size: 10.5px; border-color: {}; {}",
                                                                                if is_selected { g.color() } else { g.border() },
                                                                                if is_selected { format!("background: {}; color: {}; font-weight: 800;", g.soft_bg(), g.color()) } else { String::new() }
                                                                            )
                                                                            on:click=move |_| {
                                                                                update_turn(t, Box::new(move |p| {
                                                                                    let count = if p.is_friendship || p.is_objective_race { 2 } else { 1 };
                                                                                    p.fragments_gained = (0..count)
                                                                                        .map(|_| InsightFragment {
                                                                                            id: next_frag_id(),
                                                                                            goddess: g,
                                                                                            stat: st,
                                                                                        })
                                                                                        .collect();
                                                                                }));
                                                                            }
                                                                        >
                                                                            {st.short()}
                                                                        </button>
                                                                    }
                                                                })
                                                                .collect_view()}
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>

                                        // Goddess Training extra fragment picker (any color)
                                        <div style="border-top: 1px dashed var(--border); padding-top: 8px; margin-top: 8px;">
                                            <div class="row-between" style="flex-wrap: wrap; gap: 6px;">
                                                <div class="row" style="gap: 6px; flex-wrap: wrap;">
                                                    <span class="dim" style="font-weight: 700; text-transform: uppercase;">
                                                        "+ Goddess Training Extra:"
                                                    </span>
                                                    {GoddessId::ALL
                                                        .into_iter()
                                                        .map(|g| {
                                                            let is_extra_sel = tp
                                                                .extra_fragment
                                                                .as_ref()
                                                                .map(|f| f.goddess == g)
                                                                .unwrap_or(false);
                                                            view! {
                                                                <button
                                                                    class="btn btn-sm"
                                                                    style=format!(
                                                                        "padding: 3px 9px; font-size: 10.5px; border-color: {}; {}",
                                                                        if is_extra_sel { g.color() } else { g.border() },
                                                                        if is_extra_sel { format!("background: {}; color: {}; font-weight: 800;", g.soft_bg(), g.color()) } else { String::new() }
                                                                    )
                                                                    on:click=move |_| {
                                                                        update_turn(t, Box::new(move |p| {
                                                                            if p.extra_fragment.as_ref().map(|f| f.goddess) == Some(g) {
                                                                                p.extra_fragment = None;
                                                                            } else {
                                                                                p.extra_fragment = Some(InsightFragment {
                                                                                    id: next_frag_id(),
                                                                                    goddess: g,
                                                                                    stat: StatKey::Spd,
                                                                                });
                                                                            }
                                                                        }));
                                                                    }
                                                                >
                                                                    {format!("+ {} Frag", g.short_color_name())}
                                                                </button>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </div>
                                                {tp.extra_fragment.as_ref().map(|ef| {
                                                    view! {
                                                        <span
                                                            class="pill"
                                                            style=format!("border-color: {}; color: {}; background: {}; font-size: 10px;", ef.goddess.border(), ef.goddess.color(), ef.goddess.soft_bg())
                                                        >
                                                            {format!("Bonus: {}", ef.goddess.short_color_name())}
                                                        </span>
                                                    }
                                                })}
                                            </div>
                                        </div>
                                    </div>
                                        }.into_view()
                                    }}

                                    // GameTora Races on THIS Turn
                                    {if !turn_races.is_empty() || tp.action == TurnActionType::Race || info.scenario_race.is_some() {
                                        view! {
                                            <div style="border: 1px solid var(--border); background: var(--bg); border-radius: 10px; padding: 10px;">
                                                <div class="row-between" style="margin-bottom: 6px;">
                                                    <span class="dim" style="font-weight: 700;">
                                                        {format!("Races Scheduled on Turn {t} ({} found)", turn_races.len())}
                                                    </span>
                                                    <button
                                                        class="btn btn-sm"
                                                        on:click=move |_| {
                                                            set_turn_modal_open.set(false);
                                                            set_active_tab.set(ActiveTab::Races);
                                                        }
                                                    >
                                                        "Open Full Browser"
                                                    </button>
                                                </div>
                                                {if turn_races.is_empty() {
                                                    view! {
                                                        <div class="dim">"No standard GameTora race scheduled on this turn."</div>
                                                    }.into_view()
                                                } else {
                                                    view! {
                                                    {
                                                        let mut race_opts = vec![SelectOption {
                                                            value: String::new(),
                                                            label: "Pick a GameTora race for this turn...".to_string(),
                                                        }];
                                                        for r in turn_races.into_iter() {
                                                            race_opts.push(SelectOption {
                                                                value: r.id.clone(),
                                                                label: format!("[{}] {} — {} {}m (+{} fans)", r.grade, r.name, r.track, r.distance, format_num(r.fans_1st)),
                                                            });
                                                        }
                                                        let cur_race_id = Signal::derive(move || {
                                                            current_turn_plan.get().race_id.unwrap_or_default()
                                                        });
                                                        view! {
                                                            <CustomSelect
                                                                options=race_opts
                                                                value=cur_race_id
                                                                on_change=Callback::new(move |rid: String| {
                                                                    if let Some(r) = races.with_value(|all| all.iter().find(|r| r.id == rid).cloned()) {
                                                                        on_plan_race.call(r);
                                                                    }
                                                                })
                                                            />
                                                        }
                                                    }
                                                    }.into_view()
                                                }}
                                            </div>
                                        }.into_view()
                                    } else {
                                        ().into_view()
                                    }}

                                    // Stat Deltas
                                    <div>
                                        <div class="dim" style="margin-bottom: 6px; font-weight: 700; text-transform: uppercase;">"Stat Results (Δ)"</div>
                                        <div class="delta-grid">
                                            {StatKey::ALL
                                                .into_iter()
                                                .map(|key| {
                                                    let cur_val = tp.stat_delta.get(key);
                                                    view! {
                                                        <div class="delta-field">
                                                            <label style=format!("color: {}", key.color())>{key.short()}</label>
                                                            <input
                                                                class="input"
                                                                type="number"
                                                                prop:value=cur_val.to_string()
                                                                on:input=move |ev| {
                                                                    let n = event_target_value(&ev).parse::<i32>().unwrap_or(0);
                                                                    update_turn(t, Box::new(move |p| p.stat_delta.set(key, n)));
                                                                }
                                                            />
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </div>

                                    // Energy, Mood, Fans Deltas
                                    <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px;">
                                        <div class="delta-field">
                                            <label class="dim">"ENERGY Δ"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                prop:value=tp.energy_delta.to_string()
                                                on:input=move |ev| {
                                                    let n = event_target_value(&ev).parse::<i32>().unwrap_or(0);
                                                    update_turn(t, Box::new(move |p| p.energy_delta = n));
                                                }
                                            />
                                        </div>
                                        <div class="delta-field">
                                            <label class="dim">"MOOD Δ (-2 to +2)"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                min="-2"
                                                max="2"
                                                prop:value=tp.mood_delta.to_string()
                                                on:input=move |ev| {
                                                    let n = event_target_value(&ev).parse::<i32>().unwrap_or(0).clamp(-2, 2);
                                                    update_turn(t, Box::new(move |p| p.mood_delta = n));
                                                }
                                            />
                                        </div>
                                        <div class="delta-field">
                                            <label class="dim">"FANS Δ"</label>
                                            <input
                                                class="input"
                                                type="number"
                                                prop:value=tp.fans_delta.to_string()
                                                on:input=move |ev| {
                                                    let n = event_target_value(&ev).parse::<i32>().unwrap_or(0);
                                                    update_turn(t, Box::new(move |p| p.fans_delta = n));
                                                }
                                            />
                                        </div>
                                    </div>

                                    // Active wisdom / fragment pills on this turn
                                    <div class="row" style="flex-wrap: wrap; gap: 6px;">
                                        <span class="dim">"This turn:"</span>
                                        {if let Some(w) = tp.activated_wisdom {
                                            view! {
                                                <button
                                                    class="pill"
                                                    style=format!("border-color: {}; color: {}; background: {}; cursor: pointer;", w.border(), w.color(), w.soft_bg())
                                                    on:click=move |_| update_turn(t, Box::new(|p| p.activated_wisdom = None))
                                                >
                                                    {format!("✦ {} Wisdom Activated ×", w.name())}
                                                </button>
                                            }.into_view()
                                        } else {
                                            ().into_view()
                                        }}
                                        {tp.fragments_gained
                                            .into_iter()
                                            .map(|f| {
                                                let fid = f.id.clone();
                                                view! {
                                                    <button
                                                        class="pill"
                                                        style=format!("border-color: {}; color: {}; cursor: pointer;", f.goddess.border(), f.goddess.color())
                                                        on:click=move |_| {
                                                            let fid = fid.clone();
                                                            update_turn(t, Box::new(move |p| p.fragments_gained.retain(|x| x.id != fid)));
                                                        }
                                                    >
                                                        {format!("{} {} ×", f.goddess.short_color_name(), f.stat.short())}
                                                    </button>
                                                }
                                            })
                                            .collect_view()}
                                    </div>

                                    // Notes
                                    <div>
                                        <div class="dim" style="margin-bottom: 4px; font-weight: 700; text-transform: uppercase;">"Notes & Event Choices"</div>
                                        <textarea
                                            class="textarea"
                                            placeholder="Record support card choices, skill hints, Goddess events, or race notes..."
                                            prop:value=tp.notes.clone()
                                            on:input=move |ev| {
                                                let v = event_target_value(&ev);
                                                update_turn(t, Box::new(move |p| p.notes = v));
                                            }
                                        ></textarea>
                                    </div>
                                }
                            }}
                        </section>
                    </div>
                }.into_view()
            }}

            // Race Energy Drain Popup (opens after choosing Race action)
            {move || {
                if !race_drain_open.get() {
                    return ().into_view();
                }
                let t = selected_turn.get();
                view! {
                    <div
                        class="modal-backdrop"
                        style="z-index: 200;"
                        on:click=move |_| set_race_drain_open.set(false)
                        on:contextmenu=move |ev| {
                            ev.prevent_default();
                            set_race_drain_open.set(false);
                        }
                    >
                        <section
                            class="modal stack"
                            style="max-width: 400px;"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            <div class="row-between">
                                <div>
                                    <div class="card-title" style="font-size: 16px;">
                                        {format!("Race Energy Drain — Turn {t:02}")}
                                    </div>
                                    <div class="dim">"Non-mandatory races drain 5, 15, or 20 energy on win"</div>
                                </div>
                                <button
                                    class="btn btn-sm"
                                    on:click=move |_| set_race_drain_open.set(false)
                                >
                                    "×"
                                </button>
                            </div>

                            <div style="display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px;">
                                {[(5, "-5"), (15, "-15"), (20, "-20"), (0, "0 (Mand.)")]
                                    .into_iter()
                                    .map(|(drain, lbl)| {
                                        view! {
                                            <button
                                                class="btn"
                                                style="font-weight: 800; padding: 10px 6px;"
                                                on:click=move |_| {
                                                    update_turn(t, Box::new(move |p| p.energy_delta = -drain));
                                                    set_race_drain_open.set(false);
                                                }
                                            >
                                                {lbl}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>

                            <div class="row" style="gap: 8px;">
                                <input
                                    class="input"
                                    type="number"
                                    min="0"
                                    max="100"
                                    placeholder="Custom energy drain..."
                                    prop:value=race_drain_custom
                                    on:input=move |ev| set_race_drain_custom.set(event_target_value(&ev))
                                />
                                <button
                                    class="btn btn-primary"
                                    style="white-space: nowrap;"
                                    on:click=move |_| {
                                        let v = race_drain_custom.get().trim().parse::<i32>().unwrap_or(0).abs();
                                        update_turn(t, Box::new(move |p| p.energy_delta = -v));
                                        set_race_drain_open.set(false);
                                    }
                                >
                                    "Apply"
                                </button>
                            </div>
                        </section>
                    </div>
                }.into_view()
            }}

            // Rest Recovery Popup
            {move || {
                if !rest_popup_open.get() {
                    return ().into_view();
                }
                let t = selected_turn.get();
                view! {
                    <div
                        class="modal-backdrop"
                        style="z-index: 200;"
                        on:click=move |_| set_rest_popup_open.set(false)
                        on:contextmenu=move |ev| {
                            ev.prevent_default();
                            set_rest_popup_open.set(false);
                        }
                    >
                        <section
                            class="modal stack"
                            style="max-width: 420px;"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            <div class="row-between">
                                <div>
                                    <div class="card-title" style="font-size: 16px;">
                                        {format!("Rest Recovery — Turn {t:02}")}
                                    </div>
                                    <div class="dim">"Choose Rest outcome (+30 / +50 / +70 energy)"</div>
                                </div>
                                <button
                                    class="btn btn-sm"
                                    on:click=move |_| set_rest_popup_open.set(false)
                                >
                                    "×"
                                </button>
                            </div>

                            <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px;">
                                {[(30, "+30", "Sleep Deprived"), (50, "+50", "Normal"), (70, "+70", "Well Rested")]
                                    .into_iter()
                                    .map(|(gain, lbl, sub)| {
                                        view! {
                                            <button
                                                class="btn"
                                                style="flex-direction: column; padding: 10px 6px; gap: 2px;"
                                                on:click=move |_| {
                                                    update_turn(t, Box::new(move |p| {
                                                        p.action = TurnActionType::Rest;
                                                        p.label = format!("Rest ({lbl})");
                                                        p.energy_delta = gain;
                                                    }));
                                                    set_rest_popup_open.set(false);
                                                }
                                            >
                                                <span style="font-weight: 800; font-size: 14px; color: #6ee7b7;">{lbl}</span>
                                                <span class="dim" style="font-size: 10px;">{sub}</span>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>

                            <div class="row" style="gap: 8px;">
                                <input
                                    class="input"
                                    type="number"
                                    min="0"
                                    max="100"
                                    placeholder="Custom energy gain..."
                                    prop:value=rest_custom
                                    on:input=move |ev| set_rest_custom.set(event_target_value(&ev))
                                />
                                <button
                                    class="btn btn-primary"
                                    style="white-space: nowrap;"
                                    on:click=move |_| {
                                        let v = rest_custom.get().trim().parse::<i32>().unwrap_or(50);
                                        update_turn(t, Box::new(move |p| {
                                            p.action = TurnActionType::Rest;
                                            p.label = format!("Rest (+{v})");
                                            p.energy_delta = v;
                                        }));
                                        set_rest_popup_open.set(false);
                                    }
                                >
                                    "Apply"
                                </button>
                            </div>
                        </section>
                    </div>
                }.into_view()
            }}

            // Recreation & Pal Recreation Popup
            {move || {
                if !rec_popup_open.get() {
                    return ().into_view();
                }
                let t = selected_turn.get();
                view! {
                    <div
                        class="modal-backdrop"
                        style="z-index: 200;"
                        on:click=move |_| set_rec_popup_open.set(false)
                        on:contextmenu=move |ev| {
                            ev.prevent_default();
                            set_rec_popup_open.set(false);
                        }
                    >
                        <section
                            class="modal stack"
                            style="max-width: 440px;"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            <div class="row-between">
                                <div>
                                    <div class="card-title" style="font-size: 16px;">
                                        {format!("Recreation — Turn {t:02}")}
                                    </div>
                                    <div class="dim">"Standard outing or custom Pal Recreation"</div>
                                </div>
                                <button
                                    class="btn btn-sm"
                                    on:click=move |_| set_rec_popup_open.set(false)
                                >
                                    "×"
                                </button>
                            </div>

                            <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px;">
                                {[("Karaoke", 2, 0), ("Stroll", 1, 15), ("Shrine", 1, 30)]
                                    .into_iter()
                                    .map(|(name, mood, en)| {
                                        view! {
                                            <button
                                                class="btn"
                                                style="flex-direction: column; padding: 10px 6px; gap: 2px;"
                                                on:click=move |_| {
                                                    update_turn(t, Box::new(move |p| {
                                                        p.action = TurnActionType::Recreation;
                                                        p.label = name.to_string();
                                                        p.mood_delta = mood;
                                                        p.energy_delta = en;
                                                    }));
                                                    set_rec_popup_open.set(false);
                                                }
                                            >
                                                <span style="font-weight: 800; font-size: 12.5px;">{name}</span>
                                                <span class="dim" style="font-size: 10px;">
                                                    {format!("+{mood} Mood · +{en} EN")}
                                                </span>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>

                            <div style="border-top: 1px dashed var(--border); padding-top: 10px;" class="stack">
                                <span class="dim" style="font-weight: 700; text-transform: uppercase;">"Pal Recreation (Custom)"</span>
                                <div style="display: grid; grid-template-columns: 1fr 1fr auto; gap: 8px; align-items: end;">
                                    <div class="delta-field">
                                        <label class="dim">"MOOD Δ"</label>
                                        <input
                                            class="input"
                                            type="number"
                                            min="-2"
                                            max="4"
                                            prop:value=rec_custom_mood
                                            on:input=move |ev| set_rec_custom_mood.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="delta-field">
                                        <label class="dim">"ENERGY Δ"</label>
                                        <input
                                            class="input"
                                            type="number"
                                            min="-100"
                                            max="100"
                                            prop:value=rec_custom_energy
                                            on:input=move |ev| set_rec_custom_energy.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <button
                                        class="btn btn-primary"
                                        style="white-space: nowrap; height: 36px;"
                                        on:click=move |_| {
                                            let m = rec_custom_mood.get().trim().parse::<i32>().unwrap_or(0);
                                            let e = rec_custom_energy.get().trim().parse::<i32>().unwrap_or(0);
                                            update_turn(t, Box::new(move |p| {
                                                p.action = TurnActionType::Recreation;
                                                p.label = "Pal Recreation".to_string();
                                                p.mood_delta = m;
                                                p.energy_delta = e;
                                            }));
                                            set_rec_popup_open.set(false);
                                        }
                                    >
                                        "Apply"
                                    </button>
                                </div>
                            </div>
                        </section>
                    </div>
                }.into_view()
            }}
        </div>
    }
}

fn main() {
    mount_to_body(app_root);
}
