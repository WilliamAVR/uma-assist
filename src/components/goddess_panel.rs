use crate::models::{ComputedSnapshot, GoddessId, RaceCategory};
use leptos::*;

#[component]
pub fn GoddessPanel(
    snapshot: Memo<ComputedSnapshot>,
    #[prop(into)] on_add_fragment: Callback<(GoddessId, crate::models::StatKey)>,
    #[prop(into)] on_activate_wisdom: Callback<GoddessId>,
    #[prop(into)] on_clear_turn_fragments: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="card stack">
            <div class="card-header" style="margin-bottom: 2px;">
                <div class="card-title">"Three Goddesses & Insight Board"</div>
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

            // 8 Fragment Slots
            <div>
                <div class="row-between" style="margin-bottom: 6px;">
                    <span class="dim">"Fragment Tree (Left-Color Rule)"</span>
                    {move || {
                        if let Some(w) = snapshot.get().preview_wisdom {
                            view! {
                                <span style=format!("font-size: 11px; font-weight: 700; color: {};", w.color())>
                                    {format!("Next Wisdom: {}", w.name())}
                                </span>
                            }.into_view()
                        } else {
                            view! {
                                <span class="dim">"Add fragments below"</span>
                            }.into_view()
                        }
                    }}
                </div>
                <div class="fragment-board">
                    {move || {
                        let frags = snapshot.get().fragments;
                        (0..8)
                            .map(|idx| {
                                if let Some(f) = frags.get(idx) {
                                    view! {
                                        <div
                                            class="frag-slot filled"
                                            title=format!("{} · {}", f.goddess.name(), f.stat.label())
                                            style=format!(
                                                "border-color: {}; background: {}; color: {};",
                                                f.goddess.color(),
                                                f.goddess.soft_bg(),
                                                f.goddess.color()
                                            )
                                        >
                                            <span>{f.stat.short()}</span>
                                        </div>
                                    }
                                    .into_view()
                                } else {
                                    view! {
                                        <div class="frag-slot">
                                            <span class="dim">{idx + 1}</span>
                                        </div>
                                    }
                                    .into_view()
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>

            // Quick add fragment buttons
            <div class="stack" style="gap: 6px;">
                <div class="row-between">
                    <span class="dim">"Quick-Add Fragment to This Turn"</span>
                    <button
                        class="btn btn-sm"
                        style="font-size: 10px; padding: 2px 7px;"
                        on:click=move |_| on_clear_turn_fragments.call(())
                    >
                        "Clear Turn Frags"
                    </button>
                </div>
                {GoddessId::ALL
                    .into_iter()
                    .map(|g| {
                        view! {
                            <div class="row" style="gap: 4px; flex-wrap: wrap;">
                                <span
                                    style=format!("width: 44px; font-size: 10.5px; font-weight: 700; color: {};", g.color())
                                >
                                    {g.short_color_name()}
                                </span>
                                {crate::models::StatKey::ALL
                                    .into_iter()
                                    .map(|st| {
                                        view! {
                                            <button
                                                class="btn btn-sm"
                                                style=format!("padding: 3px 6px; font-size: 10px; border-color: {};", g.border())
                                                on:click=move |_| on_add_fragment.call((g, st))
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
        </div>
    }
}
