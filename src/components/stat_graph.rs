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
            PaceStatus::Exact => "On Target",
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
    let width = 460.0_f64;
    let height = 180.0_f64;
    let pad_l = 42.0_f64;
    let pad_r = 14.0_f64;
    let pad_t = 14.0_f64;
    let pad_b = 24.0_f64;
    let inner_w = width - pad_l - pad_r;
    let inner_h = height - pad_t - pad_b;

    view! {
        <section class="stack" style="width: 100%;">
            <div class="card">
                <div class="card-header" style="margin-bottom: 10px; flex-wrap: wrap;">
                    <div>
                        <div class="card-title">"Continuous Stat Graphs & Target Pace"</div>
                        <div class="muted">"Set your desired average linear stat gain per turn. Lines turn red (under), green (over), or blue (exact)."</div>
                    </div>
                    <div class="row" style="gap: 8px; flex-wrap: wrap;">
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
            </div>

            // 6 Continuous Line Graphs (2 columns on desktop, 1 on mobile)
            <div class="graph-grid">
                {StatKey::ALL
                    .into_iter()
                    .enumerate()
                    .map(|(idx, key)| {
                        view! {
                            <div class="card" style="padding: 14px;">
                                {move || {
                                    let snaps = snapshots.get();
                                    let sel = selected_turn.get().clamp(1, TOTAL_TURNS);
                                    let base = base_stats.get().get(key) as f64;
                                    let rate = target_rates.get()[idx];
                                    let light = is_light.get();

                                    let grid_stroke = if light { "rgba(15,23,42,0.10)" } else { "rgba(148,163,184,0.12)" };
                                    let axis_text = if light { "#475569" } else { "#64748b" };
                                    let target_stroke = if light { "rgba(15,23,42,0.38)" } else { "rgba(226,232,240,0.38)" };

                                    let actual_sel = snaps[sel - 1].stats.get(key);
                                    let target_sel = (base + rate * (sel as f64)).round() as i32;
                                    let diff = actual_sel - target_sel;
                                    let status = PaceStatus::from_diff(actual_sel, target_sel);
                                    let st_color = status.color(light);

                                    // Compute Y axis max cleanly so both actual and target lines fit nicely
                                    let max_actual = snaps
                                        .iter()
                                        .map(|s| s.stats.get(key) as f64)
                                        .fold(base, f64::max);
                                    let max_target = base + rate * (TOTAL_TURNS as f64);
                                    let raw_max = max_actual.max(max_target).max(100.0);
                                    let y_max = ((raw_max / 100.0).ceil() * 100.0).max(200.0);

                                    let x_of = |t: usize| -> f64 {
                                        pad_l + inner_w * ((t - 1) as f64 / (TOTAL_TURNS - 1) as f64)
                                    };
                                    let y_of = |val: f64| -> f64 {
                                        let v = val.clamp(0.0, y_max);
                                        pad_t + inner_h * (1.0 - v / y_max)
                                    };

                                    // Build target dashed polyline
                                    let target_pts = format!(
                                        "{:.1},{:.1} {:.1},{:.1}",
                                        x_of(1),
                                        y_of(base + rate * 1.0),
                                        x_of(TOTAL_TURNS),
                                        y_of(base + rate * (TOTAL_TURNS as f64))
                                    );

                                    // Build per-segment colored actual line so color transitions immediately
                                    // whenever you fall under, hit exact, or rise over the target line!
                                    let segments = (1..TOTAL_TURNS)
                                        .map(|t| {
                                            let a0 = snaps[t - 1].stats.get(key);
                                            let a1 = snaps[t].stats.get(key);
                                            let tgt1 = (base + rate * ((t + 1) as f64)).round() as i32;
                                            let seg_status = PaceStatus::from_diff(a1, tgt1);
                                            (
                                                x_of(t),
                                                y_of(a0 as f64),
                                                x_of(t + 1),
                                                y_of(a1 as f64),
                                                seg_status.color(light),
                                            )
                                        })
                                        .collect::<Vec<_>>();

                                    let diff_str = if diff > 0 {
                                        format!("+{diff}")
                                    } else {
                                        format!("{diff}")
                                    };

                                    view! {
                                        <div class="row-between" style="margin-bottom: 8px; flex-wrap: wrap; gap: 6px;">
                                            <div class="row" style="gap: 8px;">
                                                <span style=format!("font-weight: 800; font-size: 14px; color: {};", key.color())>
                                                    {key.label()}
                                                </span>
                                                <span class="dim">{format!("Target: +{rate}/turn")}</span>
                                            </div>
                                            <div class="row" style="gap: 6px;">
                                                <span style="font-size: 12px; font-weight: 700;">
                                                    {format!("T{sel:02}: {actual_sel} / {target_sel} ({diff_str})")}
                                                </span>
                                                <span
                                                    class="pill"
                                                    style=format!("color: {st_color}; border-color: {st_color}; font-weight: 800;")
                                                >
                                                    {status.label()}
                                                </span>
                                            </div>
                                        </div>

                                        <svg viewBox=format!("0 0 {width} {height}") style="width: 100%; height: auto; display: block;">
                                            // Horizontal gridlines (0, 25%, 50%, 75%, 100%)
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
                                                                font-size="9"
                                                            >
                                                                {val}
                                                            </text>
                                                        </g>
                                                    }
                                                })
                                                .collect_view()}

                                            // Scenario race markers (T24, T48, T72, T78)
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
                                                                y=height - 6.0
                                                                text-anchor="middle"
                                                                fill="#ca8a04"
                                                                font-size="8.5"
                                                                font-weight="700"
                                                            >
                                                                {lbl}
                                                            </text>
                                                        </g>
                                                    }
                                                })
                                                .collect_view()}

                                            // Dashed linear target reference line
                                            <polyline
                                                fill="none"
                                                stroke=target_stroke
                                                stroke-width="1.6"
                                                stroke-dasharray="5 4"
                                                points=target_pts
                                            />

                                            // Segment-colored actual continuous line
                                            {segments
                                                .into_iter()
                                                .map(|(x1, y1, x2, y2, col)| {
                                                    view! {
                                                        <line
                                                            x1=x1
                                                            y1=y1
                                                            x2=x2
                                                            y2=y2
                                                            stroke=col
                                                            stroke-width="2.5"
                                                            stroke-linecap="round"
                                                        />
                                                    }
                                                })
                                                .collect_view()}

                                            // Selected turn vertical cursor & highlighted dot
                                            <line
                                                x1=x_of(sel)
                                                y1=pad_t
                                                x2=x_of(sel)
                                                y2=height - pad_b
                                                stroke="rgba(245,158,11,0.65)"
                                                stroke-width="1.2"
                                            />
                                            <circle
                                                cx=x_of(sel)
                                                cy=y_of(actual_sel as f64)
                                                r="4"
                                                fill=st_color
                                                stroke=if light { "#ffffff" } else { "#0b0d14" }
                                                stroke-width="1.5"
                                            />
                                        </svg>
                                    }
                                }}
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </section>
    }
}
