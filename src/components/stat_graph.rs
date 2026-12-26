use crate::models::{ComputedSnapshot, StatBlock, StatKey, TOTAL_TURNS};
use leptos::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaceStatus {
    Under,
    Exact,
    Over,
}

impl PaceStatus {
    fn from_diff(actual: i32, target: i32) -> Self {
        if actual < target {
            PaceStatus::Under
        } else if actual > target {
            PaceStatus::Over
        } else {
            PaceStatus::Exact
        }
    }

    fn color(self, is_light: bool) -> &'static str {
        if is_light {
            match self {
                PaceStatus::Under => "#dc2626",
                PaceStatus::Exact => "#2563eb",
                PaceStatus::Over => "#16a34a",
            }
        } else {
            match self {
                PaceStatus::Under => "#ef4444",
                PaceStatus::Exact => "#3b82f6",
                PaceStatus::Over => "#22c55e",
            }
        }
    }

    fn label(self) -> &'static str {
        match self {
            PaceStatus::Under => "Under",
            PaceStatus::Exact => "Exact",
            PaceStatus::Over => "Over",
        }
    }
}

#[component]
pub fn StatGraphs(
    snapshots: Memo<Vec<ComputedSnapshot>>,
    selected_turn: ReadSignal<usize>,
    base_stats: Signal<StatBlock>,
    target_rates: ReadSignal<[f64; 6]>,
    set_target_rates: WriteSignal<[f64; 6]>,
    is_light: Signal<bool>,
) -> impl IntoView {
    let (visible, set_visible) = create_signal([true; 6]);

    let width = 760.0_f64;
    let height = 310.0_f64;
    let pad_l = 44.0_f64;
    let pad_r = 16.0_f64;
    let pad_t = 16.0_f64;
    let pad_b = 26.0_f64;
    let inner_w = width - pad_l - pad_r;
    let inner_h = height - pad_t - pad_b;

    view! {
        <section class="stack" style="width: 100%;">
            <div class="card stack" style="gap: 12px;">
                <div class="card-header" style="margin-bottom: 0; flex-wrap: wrap;">
                    <div>
                        <div class="card-title">"Continuous Stat Graphs & Target Pace"</div>
                        <div class="muted">"All stats on one plot. Red = under target · Blue = exact · Green = over target."</div>
                    </div>
                    <div class="row" style="gap: 6px; flex-wrap: wrap;">
                        <span class="pill" style="color: #ef4444; border-color: rgba(239,68,68,0.45);">"Red = Under"</span>
                        <span class="pill" style="color: #3b82f6; border-color: rgba(59,130,246,0.45);">"Blue = Exact"</span>
                        <span class="pill" style="color: #22c55e; border-color: rgba(34,197,94,0.45);">"Green = Over"</span>
                    </div>
                </div>

                // Desired average gain per turn inputs for all 6 stats
                <div class="delta-grid">
                    {StatKey::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(idx, key)| {
                            view! {
                                <div class="delta-field">
                                    <label style=format!("color: {};", key.color())>
                                        {format!("{} / turn", key.short())}
                                    </label>
                                    <input
                                        class="input"
                                        type="number"
                                        step="0.5"
                                        min="0"
                                        max="200"
                                        prop:value=move || format!("{}", target_rates.get()[idx])
                                        on:input=move |ev| {
                                            let v = event_target_value(&ev)
                                                .trim()
                                                .parse::<f64>()
                                                .unwrap_or(0.0)
                                                .clamp(0.0, 200.0);
                                            set_target_rates.update(|arr| arr[idx] = v);
                                        }
                                    />
                                </div>
                            }
                        })
                        .collect_view()}
                </div>

                // Toggleable legend / filter pills
                <div class="row" style="gap: 6px; flex-wrap: wrap;">
                    <span class="dim" style="font-weight: 700; text-transform: uppercase;">"Show:"</span>
                    {StatKey::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(idx, key)| {
                            let is_on = move || visible.get()[idx];
                            view! {
                                <button
                                    type="button"
                                    class="btn btn-sm"
                                    style=move || {
                                        if is_on() {
                                            format!(
                                                "padding: 3px 9px; font-size: 11px; font-weight: 700; border-color: {}; color: {};",
                                                key.color(),
                                                key.color()
                                            )
                                        } else {
                                            "padding: 3px 9px; font-size: 11px; opacity: 0.45;".to_string()
                                        }
                                    }
                                    on:click=move |_| {
                                        set_visible.update(|v| v[idx] = !v[idx]);
                                    }
                                >
                                    {key.short()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                // Combined single SVG plot for all visible stats
                {move || {
                    let snaps = snapshots.get();
                    let sel = selected_turn.get().clamp(1, TOTAL_TURNS);
                    let bases = base_stats.get();
                    let rates = target_rates.get();
                    let vis = visible.get();
                    let light = is_light.get();

                    let grid_stroke = if light { "rgba(15,23,42,0.10)" } else { "rgba(148,163,184,0.12)" };
                    let axis_text = if light { "#475569" } else { "#64748b" };
                    let target_stroke_alpha = if light { "0.28" } else { "0.28" };

                    // Shared Y axis max across all visible stats (actual & target)
                    let mut raw_max = 200.0_f64;
                    for (idx, key) in StatKey::ALL.into_iter().enumerate() {
                        if !vis[idx] {
                            continue;
                        }
                        let base = bases.get(key) as f64;
                        let rate = rates[idx];
                        let max_actual = snaps
                            .iter()
                            .map(|s| s.stats.get(key) as f64)
                            .fold(base, f64::max);
                        let max_target = base + rate * (TOTAL_TURNS as f64);
                        raw_max = raw_max.max(max_actual).max(max_target);
                    }
                    let y_max = ((raw_max / 100.0).ceil() * 100.0).max(200.0);

                    let x_of = |t: usize| -> f64 {
                        pad_l + inner_w * ((t - 1) as f64 / (TOTAL_TURNS - 1) as f64)
                    };
                    let y_of = |val: f64| -> f64 {
                        let v = val.clamp(0.0, y_max);
                        pad_t + inner_h * (1.0 - v / y_max)
                    };

                    view! {
                        <div style="width: 100%; border: 1px solid var(--border); border-radius: 12px; padding: 10px 8px 6px; background: var(--bg);">
                            <svg viewBox=format!("0 0 {width} {height}") style="width: 100%; height: auto; display: block;">
                                // Horizontal gridlines
                                {[0.0, 0.25, 0.5, 0.75, 1.0]
                                    .into_iter()
                                    .map(|frac| {
                                        let val = (y_max * frac).round() as i32;
                                        let y = y_of(y_max * frac);
                                        view! {
                                            <g>
                                                <line
                                                    x1=pad_l
                                                    y1=y
                                                    x2=width - pad_r
                                                    y2=y
                                                    stroke=grid_stroke
                                                    stroke-width="1"
                                                />
                                                <text
                                                    x=pad_l - 6.0
                                                    y=y + 3.0
                                                    text-anchor="end"
                                                    fill=axis_text
                                                    font-size="10"
                                                >
                                                    {val}
                                                </text>
                                            </g>
                                        }
                                    })
                                    .collect_view()}

                                // Scenario race markers
                                {[(24usize, "GUR"), (48, "WBC"), (72, "SWBC"), (78, "GM")]
                                    .into_iter()
                                    .map(|(t, lbl)| {
                                        let x = x_of(t);
                                        view! {
                                            <g>
                                                <line
                                                    x1=x
                                                    y1=pad_t
                                                    x2=x
                                                    y2=height - pad_b
                                                    stroke="rgba(234,179,8,0.28)"
                                                    stroke-dasharray="3 3"
                                                    stroke-width="1"
                                                />
                                                <text
                                                    x=x
                                                    y=height - 7.0
                                                    text-anchor="middle"
                                                    fill="#ca8a04"
                                                    font-size="9.5"
                                                    font-weight="700"
                                                >
                                                    {lbl}
                                                </text>
                                            </g>
                                        }
                                    })
                                    .collect_view()}

                                // Dashed target lines for all visible stats
                                {StatKey::ALL
                                    .into_iter()
                                    .enumerate()
                                    .filter(|(idx, _)| vis[*idx])
                                    .map(|(idx, key)| {
                                        let base = bases.get(key) as f64;
                                        let rate = rates[idx];
                                        let pts = format!(
                                            "{:.1},{:.1} {:.1},{:.1}",
                                            x_of(1),
                                            y_of(base + rate * 1.0),
                                            x_of(TOTAL_TURNS),
                                            y_of(base + rate * (TOTAL_TURNS as f64))
                                        );
                                        view! {
                                            <polyline
                                                fill="none"
                                                stroke=key.color()
                                                stroke-opacity=target_stroke_alpha
                                                stroke-width="1.3"
                                                stroke-dasharray="4 4"
                                                points=pts
                                            />
                                        }
                                    })
                                    .collect_view()}

                                // Actual continuous lines colored red/blue/green vs target
                                {StatKey::ALL
                                    .into_iter()
                                    .enumerate()
                                    .filter(|(idx, _)| vis[*idx])
                                    .map(|(idx, key)| {
                                        let base = bases.get(key) as f64;
                                        let rate = rates[idx];
                                        let segs = (1..TOTAL_TURNS)
                                            .map(|t| {
                                                let a0 = snaps[t - 1].stats.get(key);
                                                let a1 = snaps[t].stats.get(key);
                                                let tgt1 = (base + rate * ((t + 1) as f64)).round() as i32;
                                                let col = PaceStatus::from_diff(a1, tgt1).color(light);
                                                view! {
                                                    <line
                                                        x1=x_of(t)
                                                        y1=y_of(a0 as f64)
                                                        x2=x_of(t + 1)
                                                        y2=y_of(a1 as f64)
                                                        stroke=col
                                                        stroke-width="2.1"
                                                        stroke-linecap="round"
                                                    />
                                                }
                                            })
                                            .collect_view();

                                        let end_val = snaps[TOTAL_TURNS - 1].stats.get(key);
                                        let dot_val = snaps[sel - 1].stats.get(key);
                                        let dot_tgt = (base + rate * (sel as f64)).round() as i32;
                                        let dot_col = PaceStatus::from_diff(dot_val, dot_tgt).color(light);

                                        view! {
                                            <g>
                                                {segs}
                                                <circle
                                                    cx=x_of(sel)
                                                    cy=y_of(dot_val as f64)
                                                    r="3.8"
                                                    fill=dot_col
                                                    stroke=if light { "#ffffff" } else { "#0b0d14" }
                                                    stroke-width="1.3"
                                                />
                                                <text
                                                    x=width - pad_r - 2.0
                                                    y=y_of(end_val as f64) - 4.0
                                                    text-anchor="end"
                                                    fill=key.color()
                                                    font-size="9"
                                                    font-weight="800"
                                                >
                                                    {key.short()}
                                                </text>
                                            </g>
                                        }
                                    })
                                    .collect_view()}

                                // Selected turn cursor line
                                <line
                                    x1=x_of(sel)
                                    y1=pad_t
                                    x2=x_of(sel)
                                    y2=height - pad_b
                                    stroke="rgba(245,158,11,0.7)"
                                    stroke-width="1.3"
                                />
                            </svg>
                        </div>

                        // Per-stat summary strip at selected turn
                        <div class="graph-summary-grid">
                            {StatKey::ALL
                                .into_iter()
                                .enumerate()
                                .map(|(idx, key)| {
                                    let base = bases.get(key) as f64;
                                    let rate = rates[idx];
                                    let actual = snaps[sel - 1].stats.get(key);
                                    let target = (base + rate * (sel as f64)).round() as i32;
                                    let diff = actual - target;
                                    let status = PaceStatus::from_diff(actual, target);
                                    let st_col = status.color(light);
                                    let diff_str = if diff > 0 { format!("+{diff}") } else { format!("{diff}") };
                                    view! {
                                        <div style=format!(
                                            "border: 1px solid {st_col}; border-radius: 10px; padding: 8px 10px; background: var(--bg); opacity: {};",
                                            if vis[idx] { "1" } else { "0.45" }
                                        )>
                                            <div class="row-between">
                                                <span style=format!("font-size: 11px; font-weight: 800; color: {};", key.color())>{key.short()}</span>
                                                <span style=format!("font-size: 10px; font-weight: 800; color: {st_col};")>{status.label()}</span>
                                            </div>
                                            <div style="font-family: 'Outfit', sans-serif; font-size: 14px; font-weight: 800; margin-top: 2px;">
                                                {format!("{actual} / {target}")}
                                            </div>
                                            <div class="dim" style=format!("color: {st_col};")>
                                                {format!("T{sel:02} ({diff_str})")}
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                }}
            </div>
        </section>
    }
}
