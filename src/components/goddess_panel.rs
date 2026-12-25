use crate::models::{ComputedSnapshot, GoddessId, InsightFragment, RaceCategory, StatBlock, StatKey};
use leptos::*;

fn pair_crystal(
    a: Option<&InsightFragment>,
    b: Option<&InsightFragment>,
) -> Option<(GoddessId, bool, Vec<StatKey>)> {
    let fa = a?;
    let fb = b?;
    let is_mixed = fa.goddess != fb.goddess;
    let stats = if fa.stat == fb.stat {
        vec![fa.stat]
    } else {
        vec![fa.stat, fb.stat]
    };
    // Left-color rule: resulting crystal inherits the left fragment's color
    Some((fa.goddess, is_mixed, stats))
}

fn calc_pyramid_bonuses(frags: &[InsightFragment]) -> StatBlock {
    let mut bonus = StatBlock::default();

    // Base fragments: +1 to each fragment's stat
    for f in frags.iter().take(8) {
        let cur = bonus.get(f.stat);
        bonus.set(f.stat, cur + 1);
    }

    // Formed Row 3 fusion crystals: +2 if same color, +3 if mixed colors
    for pair in 0..4 {
        let i = pair * 2;
        if let (Some(fa), Some(fb)) = (frags.get(i), frags.get(i + 1)) {
            let add = if fa.goddess != fb.goddess { 3 } else { 2 };
            let cur_a = bonus.get(fa.stat);
            bonus.set(fa.stat, cur_a + add);
            if fb.stat != fa.stat {
                let cur_b = bonus.get(fb.stat);
                bonus.set(fb.stat, cur_b + add);
            }
        }
    }

    bonus
}

#[component]
pub fn GoddessPanel(
    snapshot: Memo<ComputedSnapshot>,
    #[prop(into)] on_set_slot: Callback<(usize, Option<(GoddessId, StatKey)>)>,
    #[prop(into)] on_activate_wisdom: Callback<GoddessId>,
) -> impl IntoView {
    let (active_slot, set_active_slot) = create_signal::<Option<usize>>(None);
    let (modal_closing, set_modal_closing) = create_signal(false);
    let last_slot_click = store_value((99usize, 0.0_f64));

    let open_slot_modal = move |idx: usize| {
        set_modal_closing.set(false);
        set_active_slot.set(Some(idx));
    };

    let close_slot_modal = move || {
        if active_slot.get_untracked().is_none() || modal_closing.get_untracked() {
            return;
        }
        set_modal_closing.set(true);
        set_timeout(
            move || {
                set_active_slot.set(None);
                set_modal_closing.set(false);
            },
            std::time::Duration::from_millis(130),
        );
    };

    view! {
        <div class="card stack">
            <div class="card-header" style="margin-bottom: 2px;">
                <div class="card-title">"Three Goddesses & Fusion Pyramid"</div>
                {move || {
                    let count = snapshot.get().fragments.len();
                    view! {
                        <span class={if count >= 8 { "pill gold" } else { "pill" }}>
                            {format!("{count}/8 Fragments")}
                        </span>
                    }
                }}
            </div>

            // Goddess Insight Levels
            <div class="goddess-row">
                {GoddessId::ALL
                    .into_iter()
                    .map(|g| {
                        view! {
                            <div
                                class="goddess-card"
                                style=format!("border-color: {}; background: {};", g.border(), g.soft_bg())
                            >
                                <div class="row-between">
                                    <span style=format!("font-size: 11px; font-weight: 800; color: {};", g.color())>
                                        {g.short_color_name()}
                                    </span>
                                    <span class="pill" style="padding: 1px 6px; font-size: 10px;">
                                        {move || format!("Lv.{}", snapshot.get().goddess_level(g))}
                                    </span>
                                </div>
                                <div style="font-size: 11px; font-weight: 700; line-height: 1.2;">
                                    {g.name()}
                                </div>
                                <button
                                    class="btn btn-sm"
                                    style=format!("margin-top: 4px; border-color: {}; font-size: 10.5px;", g.border())
                                    on:click=move |_| on_activate_wisdom.call(g)
                                >
                                    "Activate"
                                </button>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>

            // 4-Level Fusion Crystal Pyramid (Apex -> L2 -> L1 Crystals -> 8 Base Fragments)
            {move || {
                let frags = snapshot.get().fragments;
                let c1 = pair_crystal(frags.get(0), frags.get(1));
                let c2 = pair_crystal(frags.get(2), frags.get(3));
                let c3 = pair_crystal(frags.get(4), frags.get(5));
                let c4 = pair_crystal(frags.get(6), frags.get(7));

                let left_branch = frags.get(0).map(|f| f.goddess);
                let right_branch = frags.get(4).map(|f| f.goddess);

                let (apex_style, apex_label, apex_sub) = match (left_branch, right_branch) {
                    (Some(l), Some(r)) if l == r => (
                        format!("border-color: {}; background: {}; color: {};", l.color(), l.soft_bg(), l.color()),
                        format!("✦ {} Wisdom", l.short_color_name()),
                        "100% Guaranteed".to_string(),
                    ),
                    (Some(l), Some(r)) => {
                        let cl = frags.iter().take(8).filter(|f| f.goddess == l).count();
                        let cr = frags.iter().take(8).filter(|f| f.goddess == r).count();
                        let sub = if cl > cr {
                            format!("{} leads ({cl}–{cr})", l.short_color_name())
                        } else if cr > cl {
                            format!("{} leads ({cr}–{cl})", r.short_color_name())
                        } else {
                            format!("50/50 Tie ({cl}–{cr})")
                        };
                        (
                            format!("border-color: {}; background: linear-gradient(135deg, {} 0%, {} 100%); color: var(--text);", l.color(), l.soft_bg(), r.soft_bg()),
                            format!("{} / {}", l.short_color_name(), r.short_color_name()),
                            sub,
                        )
                    }
                    (Some(l), None) => (
                        format!("border-color: {}; background: {}; color: {};", l.border(), l.soft_bg(), l.color()),
                        format!("Leading: {}", l.short_color_name()),
                        "Need S5 to lock".to_string(),
                    ),
                    _ => (
                        String::new(),
                        "Divine Wisdom".to_string(),
                        "Double-tap S1–S8 to add".to_string(),
                    ),
                };

                let render_crystal = |c: Option<(GoddessId, bool, Vec<StatKey>)>, pair_label: &'static str| {
                    if let Some((g, is_mixed, stats)) = c {
                        let st_txt = stats.iter().map(|s| s.short()).collect::<Vec<_>>().join("·");
                        let bonus_txt = if is_mixed { "+3 Mix" } else { "+2 Same" };
                        view! {
                            <div
                                class="pyramid-node filled"
                                style=format!("border-color: {}; background: {}; color: {};", g.color(), g.soft_bg(), g.color())
                            >
                                <span style="font-size: 10.5px; font-weight: 800;">{st_txt}</span>
                                <span style="font-size: 9px; opacity: 0.9;">{bonus_txt}</span>
                            </div>
                        }
                        .into_view()
                    } else {
                        view! {
                            <div class="pyramid-node">
                                <span class="dim" style="font-size: 9.5px;">{pair_label}</span>
                            </div>
                        }
                        .into_view()
                    }
                };

                view! {
                    <div class="pyramid">
                        <div class="row-between" style="width: 100%; margin-bottom: 2px; flex-wrap: wrap; gap: 4px;">
                            <span class="dim" style="font-weight: 700; text-transform: uppercase;">"Fusion Crystal Pyramid"</span>
                            <span class="dim">"Double-tap S1–S8 to edit · Left-Color Rule"</span>
                        </div>

                        // Row 1: Apex Wisdom
                        <div class="pyramid-row apex">
                            <div class="pyramid-node apex filled" style=apex_style>
                                <span style="font-size: 12px; font-weight: 800;">{apex_label}</span>
                                <span style="font-size: 9.5px; opacity: 0.85;">{apex_sub}</span>
                            </div>
                        </div>

                        // Row 2: Two Branch Crystals (Left S1, Right S5)
                        <div class="pyramid-row branches">
                            {if let Some(l) = left_branch {
                                view! {
                                    <div
                                        class="pyramid-node filled"
                                        style=format!("border-color: {}; background: {}; color: {};", l.color(), l.soft_bg(), l.color())
                                    >
                                        <span style="font-size: 10.5px; font-weight: 800;">{format!("Left · {}", l.short_color_name())}</span>
                                        <span style="font-size: 9px; opacity: 0.85;">"Locked by S1"</span>
                                    </div>
                                }
                                .into_view()
                            } else {
                                view! { <div class="pyramid-node"><span class="dim">"Left Branch (S1)"</span></div> }.into_view()
                            }}
                            {if let Some(r) = right_branch {
                                view! {
                                    <div
                                        class="pyramid-node filled"
                                        style=format!("border-color: {}; background: {}; color: {};", r.color(), r.soft_bg(), r.color())
                                    >
                                        <span style="font-size: 10.5px; font-weight: 800;">{format!("Right · {}", r.short_color_name())}</span>
                                        <span style="font-size: 9px; opacity: 0.85;">"Locked by S5"</span>
                                    </div>
                                }
                                .into_view()
                            } else {
                                view! { <div class="pyramid-node"><span class="dim">"Right Branch (S5)"</span></div> }.into_view()
                            }}
                        </div>

                        // Row 3: Four Level-1 Fusion Crystals
                        <div class="pyramid-row crystals">
                            {render_crystal(c1, "C1 (1+2)")}
                            {render_crystal(c2, "C2 (3+4)")}
                            {render_crystal(c3, "C3 (5+6)")}
                            {render_crystal(c4, "C4 (7+8)")}
                        </div>

                        // Row 4: Interactive Base 8 Insight Fragments (double-tap to open picker modal)
                        <div class="fragment-board">
                            {(0..8)
                                .map(|idx| {
                                    let existing = frags.get(idx).cloned();
                                    let on_tap = move |_| {
                                        let now = js_sys::Date::now();
                                        let (prev_i, prev_ts) = last_slot_click.get_value();
                                        if prev_i == idx && (now - prev_ts) < 420.0 {
                                            last_slot_click.set_value((99, 0.0));
                                            open_slot_modal(idx);
                                        } else {
                                            last_slot_click.set_value((idx, now));
                                        }
                                    };
                                    if let Some(f) = existing {
                                        view! {
                                            <button
                                                type="button"
                                                class="frag-slot filled"
                                                title=format!("S{}: {} · {} (+1) — double-tap to edit", idx + 1, f.goddess.name(), f.stat.label())
                                                style=format!(
                                                    "border-color: {}; background: {}; color: {}; cursor: pointer;",
                                                    f.goddess.color(),
                                                    f.goddess.soft_bg(),
                                                    f.goddess.color()
                                                )
                                                on:click=on_tap
                                            >
                                                <span style="font-size: 8.5px; opacity: 0.8;">{format!("S{}", idx + 1)}</span>
                                                <span>{f.stat.short()}</span>
                                            </button>
                                        }
                                        .into_view()
                                    } else {
                                        view! {
                                            <button
                                                type="button"
                                                class="frag-slot"
                                                title=format!("Double-tap to set S{}", idx + 1)
                                                style="cursor: pointer;"
                                                on:click=on_tap
                                            >
                                                <span class="dim">{format!("S{}", idx + 1)}</span>
                                            </button>
                                        }
                                        .into_view()
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                }
            }}

            // Calculated Stat Bonus from Fragments (+1) & Fusion Crystals (+2 same / +3 mixed)
            <div style="border-top: 1px solid var(--border); padding-top: 10px;">
                <div class="row-between" style="margin-bottom: 6px; flex-wrap: wrap; gap: 4px;">
                    <span class="dim" style="font-weight: 700; text-transform: uppercase;">"Crystal & Fragment Stat Bonus"</span>
                    <span class="dim">"+1 Frag · +2 Same Crystal · +3 Mixed Crystal"</span>
                </div>
                {move || {
                    let frags = snapshot.get().fragments;
                    let bonuses = calc_pyramid_bonuses(&frags);
                    view! {
                        <div style="display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 6px;">
                            {StatKey::ALL
                                .into_iter()
                                .map(|st| {
                                    let val = bonuses.get(st);
                                    view! {
                                        <div style=format!(
                                            "border: 1px solid {}; background: {}; border-radius: 9px; padding: 7px 4px; text-align: center;",
                                            if val > 0 { st.color() } else { "var(--border)" },
                                            if val > 0 { "rgba(255,255,255,0.04)" } else { "var(--bg)" }
                                        )>
                                            <div style=format!("font-size: 10px; font-weight: 700; color: {};", st.color())>{st.short()}</div>
                                            <div style="font-family: 'Outfit', sans-serif; font-size: 16px; font-weight: 800;">
                                                {format!("+{val}")}
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                }}
            </div>

            // Dynamic Scenario Race Distance Tracker
            <div style="border-top: 1px solid var(--border); padding-top: 10px;">
                <div class="row-between" style="margin-bottom: 6px;">
                    <span class="dim">"Year-End / GM Race Distance"</span>
                    {move || {
                        let dom = snapshot.get().dominant_category;
                        view! {
                            <span class="pill gold">{format!("Current: {}", dom.as_str())}</span>
                        }
                    }}
                </div>
                <div style="display: grid; grid-template-columns: repeat(5, 1fr); gap: 4px;">
                    {move || {
                        let snap = snapshot.get();
                        RaceCategory::ALL
                            .into_iter()
                            .enumerate()
                            .map(|(i, cat)| {
                                let is_dom = snap.dominant_category == cat;
                                view! {
                                    <div style=format!(
                                        "border: 1px solid {}; background: {}; border-radius: 7px; padding: 5px 4px; text-align: center;",
                                        if is_dom { "rgba(234,179,8,0.55)" } else { "var(--border)" },
                                        if is_dom { "rgba(234,179,8,0.12)" } else { "var(--bg)" }
                                    )>
                                        <div style="font-size: 10px; font-weight: 700;">{cat.as_str()}</div>
                                        <div style="font-family: 'Outfit', sans-serif; font-size: 14px; font-weight: 800;">
                                            {snap.race_counts[i]}
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>

            // Double-tap Slot Fragment Picker Modal (right-click or click backdrop to close)
            {move || {
                let Some(slot_idx) = active_slot.get() else {
                    return ().into_view();
                };
                let cur_frag = snapshot.get().fragments.get(slot_idx).cloned();
                view! {
                    <div
                        class=move || if modal_closing.get() { "modal-backdrop closing" } else { "modal-backdrop" }
                        on:click=move |_| close_slot_modal()
                        on:contextmenu=move |ev| {
                            ev.prevent_default();
                            close_slot_modal();
                        }
                    >
                        <section
                            class=move || if modal_closing.get() { "modal stack closing" } else { "modal stack" }
                            style="max-width: 460px;"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            <div class="row-between">
                                <div>
                                    <div class="card-title" style="font-size: 16px;">
                                        {format!("Select Fragment — Slot S{}", slot_idx + 1)}
                                    </div>
                                    <div class="dim">"Right-click or click outside to close"</div>
                                </div>
                                <div class="row">
                                    <button
                                        class="btn btn-sm btn-danger"
                                        disabled={cur_frag.is_none()}
                                        on:click=move |_| {
                                            on_set_slot.call((slot_idx, None));
                                            close_slot_modal();
                                        }
                                    >
                                        "Clear"
                                    </button>
                                    <button
                                        class="btn btn-sm"
                                        on:click=move |_| close_slot_modal()
                                    >
                                        "Close ×"
                                    </button>
                                </div>
                            </div>

                            <div class="stack" style="gap: 8px;">
                                {GoddessId::ALL
                                    .into_iter()
                                    .map(|g| {
                                        let cur_frag = cur_frag.clone();
                                        view! {
                                            <div class="row" style="gap: 6px; flex-wrap: wrap;">
                                                <span style=format!("width: 56px; font-size: 12px; font-weight: 800; color: {};", g.color())>
                                                    {g.short_color_name()}
                                                </span>
                                                {StatKey::ALL
                                                    .into_iter()
                                                    .map(|st| {
                                                        let is_sel = cur_frag
                                                            .as_ref()
                                                            .map(|f| f.goddess == g && f.stat == st)
                                                            .unwrap_or(false);
                                                        view! {
                                                            <button
                                                                class="btn btn-sm"
                                                                style=format!(
                                                                    "padding: 6px 10px; font-size: 11.5px; border-color: {}; {}",
                                                                    if is_sel { g.color() } else { g.border() },
                                                                    if is_sel {
                                                                        format!("background: {}; color: {}; font-weight: 800;", g.soft_bg(), g.color())
                                                                    } else {
                                                                        String::new()
                                                                    }
                                                                )
                                                                on:click=move |_| {
                                                                    on_set_slot.call((slot_idx, Some((g, st))));
                                                                    close_slot_modal();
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
                        </section>
                    </div>
                }.into_view()
            }}
        </div>
    }
}
