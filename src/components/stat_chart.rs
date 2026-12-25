use crate::models::{ComputedSnapshot, StatKey, TOTAL_TURNS};
use leptos::*;

#[component]
pub fn StatChart(
    snapshots: Memo<Vec<ComputedSnapshot>>,
    selected_turn: ReadSignal<usize>,
) -> impl IntoView {
    let series_keys = [
        StatKey::Spd,
        StatKey::Sta,
        StatKey::Pwr,
        StatKey::Gut,
        StatKey::Wit,
    ];

    let width = 320.0_f64;
    let height = 165.0_f64;
    let pad_l = 28.0_f64;
    let pad_r = 10.0_f64;
    let pad_t = 10.0_f64;
    let pad_b = 20.0_f64;
    let inner_w = width - pad_l - pad_r;
    let inner_h = height - pad_t - pad_b;

    view! {
        <div class="card">
            <div class="card-header">
                <div class="card-title">"Stat Progression (Turns 1–78)"</div>
                <span class="pill">"Cap 2000"</span>
            </div>
            <svg viewBox=format!("0 0 {width} {height}") style="width: 100%; height: auto; display: block;">
                // Horizontal grid lines
                {move || {
                    [0, 500, 1000, 1500, 2000]
                        .into_iter()
                        .map(|val| {
                            let y = pad_t + inner_h * (1.0 - (val as f64 / 2000.0));
                            view! {
                                <g>
                                    <line
                                        x1=pad_l
                                        y1=y
                                        x2=width - pad_r
                                        y2=y
                                        stroke="rgba(148,163,184,0.12)"
                                        stroke-width="1"
                                    />
                                    <text
                                        x=pad_l - 4.0
                                        y=y + 3.0
                                        text-anchor="end"
                                        fill="#64748b"
                                        font-size="8.5"
                                    >
                                        {val}
                                    </text>
                                </g>
                            }
                        })
                        .collect_view()
                }}

                // Scenario race markers (T24, T48, T72, T78)
                {move || {
                    [(24usize, "GUR"), (48, "WBC"), (72, "SWBC"), (78, "GM")]
                        .into_iter()
                        .map(|(t, label)| {
                            let x = pad_l + inner_w * ((t - 1) as f64 / (TOTAL_TURNS - 1) as f64);
                            view! {
                                <g>
                                    <line
                                        x1=x
                                        y1=pad_t
                                        x2=x
                                        y2=height - pad_b
                                        stroke="rgba(234,179,8,0.28)"
                                        stroke-dasharray="2 2"
                                        stroke-width="1"
                                    />
                                    <text
                                        x=x
                                        y=height - 5.0
                                        text-anchor="middle"
                                        fill="#eab308"
                                        font-size="7.5"
                                        font-weight="700"
                                    >
                                        {label}
                                    </text>
                                </g>
                            }
                        })
                        .collect_view()
                }}

                // Selected turn cursor
                {move || {
                    let t = selected_turn.get();
                    let x = pad_l + inner_w * ((t - 1) as f64 / (TOTAL_TURNS - 1) as f64);
                    view! {
                        <line
                            x1=x
                            y1=pad_t
                            x2=x
                            y2=height - pad_b
                            stroke="rgba(245,158,11,0.7)"
                            stroke-width="1.5"
                        />
                    }
                }}

                // Stat polylines
                {move || {
                    let snaps = snapshots.get();
                    series_keys
                        .into_iter()
                        .map(|key| {
                            let pts: String = snaps
                                .iter()
                                .map(|s| {
                                    let x = pad_l
                                        + inner_w
                                            * ((s.turn - 1) as f64 / (TOTAL_TURNS - 1) as f64);
                                    let v = s.stats.get(key).clamp(0, 2000) as f64;
                                    let y = pad_t + inner_h * (1.0 - v / 2000.0);
                                    format!("{x:.1},{y:.1}")
                                })
                                .collect::<Vec<_>>()
                                .join(" ");
                            view! {
                                <polyline
                                    fill="none"
                                    stroke=key.color()
                                    stroke-width="2"
                                    stroke-linejoin="round"
                                    stroke-linecap="round"
                                    points=pts
                                />
                            }
                        })
                        .collect_view()
                }}
            </svg>
            <div class="row" style="flex-wrap: wrap; gap: 10px; margin-top: 8px; justify-content: center;">
                {series_keys
                    .into_iter()
                    .map(|k| {
                        view! {
                            <span class="row" style="gap: 4px; font-size: 11px; color: var(--text-muted);">
                                <span class="frag-dot" style=format!("background: {}", k.color())></span>
                                {k.short()}
                            </span>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
