use crate::models::TurnActionType;
use leptos::*;

/// Returns the stroke color for a turn action icon in either dark mode or light mode.
pub fn action_icon_color(action: TurnActionType, is_light: bool) -> &'static str {
    if is_light {
        // Deeper, high-contrast minimalist palette for Light Mode
        match action {
            TurnActionType::Unplanned => "#94a3b8",
            TurnActionType::Spd => "#0284c7",
            TurnActionType::Sta => "#e11d48",
            TurnActionType::Pwr => "#d97706",
            TurnActionType::Gut => "#ea580c",
            TurnActionType::Wit => "#059669",
            TurnActionType::Rest => "#475569",
            TurnActionType::Recreation => "#db2777",
            TurnActionType::Infirmary => "#0891b2",
            TurnActionType::Race => "#ca8a04",
            TurnActionType::Event => "#7c3aed",
        }
    } else {
        // Luminous minimalist palette for Dark Mode
        match action {
            TurnActionType::Unplanned => "#64748b",
            TurnActionType::Spd => "#38bdf8",
            TurnActionType::Sta => "#fb7185",
            TurnActionType::Pwr => "#fbbf24",
            TurnActionType::Gut => "#f97316",
            TurnActionType::Wit => "#34d399",
            TurnActionType::Rest => "#cbd5e1",
            TurnActionType::Recreation => "#f472b6",
            TurnActionType::Infirmary => "#22d3ee",
            TurnActionType::Race => "#facc15",
            TurnActionType::Event => "#c084fc",
        }
    }
}

#[component]
pub fn ActionIcon(
    action: TurnActionType,
    is_light: Signal<bool>,
    #[prop(default = 16)] size: u32,
) -> impl IntoView {
    view! {
        {move || {
            let light = is_light.get();
            let color = action_icon_color(action, light);
            let sw = if light { "2.0" } else { "1.8" };
            let s = size.to_string();

            let inner = match action {
                TurnActionType::Unplanned => view! {
                    <circle cx="12" cy="12" r="5" stroke-dasharray="2.5 2.5" />
                }.into_view(),
                TurnActionType::Spd => view! {
                    <path d="M13 2L4.5 13H11l-1 9L19.5 11H13l0-9z" />
                }.into_view(),
                TurnActionType::Sta => view! {
                    <path d="M12 20.5s-7-4.5-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10.5c0 5.5-7 10-7 10z" />
                }.into_view(),
                TurnActionType::Pwr => view! {
                    <path d="M6.5 9.5L4 12l2.5 2.5M17.5 9.5L20 12l-2.5 2.5M8 7v10M16 7v10M8 12h8" />
                }.into_view(),
                TurnActionType::Gut => view! {
                    <path d="M12 3c2 3.5 5.5 6 5.5 10.5a5.5 5.5 0 0 1-11 0C6.5 10.5 8 8.5 9.5 7c0 2 1.2 3 2.5 3.5-.5-2.5 0-5.2 0-7.5z" />
                }.into_view(),
                TurnActionType::Wit => view! {
                    <g>
                        <path d="M9.5 18h5M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.7.5 1 1.3 1 2.1h5c0-.8.3-1.6 1-2.1A6 6 0 0 0 12 3z" />
                    </g>
                }.into_view(),
                TurnActionType::Rest => view! {
                    <path d="M20 14.5A8 8 0 0 1 9.5 4a6.5 6.5 0 1 0 10.5 10.5z" />
                }.into_view(),
                TurnActionType::Recreation => view! {
                    <g>
                        <circle cx="8" cy="17.5" r="2.5" />
                        <circle cx="17" cy="15.5" r="2.5" />
                        <path d="M10.5 17.5V6.5l9-2v11" />
                    </g>
                }.into_view(),
                TurnActionType::Infirmary => view! {
                    <g>
                        <rect x="4" y="4" width="16" height="16" rx="4" />
                        <path d="M12 8v8M8 12h8" />
                    </g>
                }.into_view(),
                TurnActionType::Race => view! {
                    <g>
                        <path d="M8 21h8M12 17v4M7 4h10v5a5 5 0 0 1-10 0V4z" />
                        <path d="M7 6H4.5v2A2.5 2.5 0 0 0 7 10.5M17 6h2.5v2A2.5 2.5 0 0 1 17 10.5" />
                    </g>
                }.into_view(),
                TurnActionType::Event => view! {
                    <path d="M12 3l2.1 5.9L20 11l-5.9 2.1L12 19l-2.1-5.9L4 11l5.9-2.1L12 3z" />
                }.into_view(),
            };

            view! {
                <svg
                    width=s.clone()
                    height=s
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke=color
                    stroke-width=sw
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    style="display: block; flex-shrink: 0;"
                >
                    {inner}
                </svg>
            }
        }}
    }
}
