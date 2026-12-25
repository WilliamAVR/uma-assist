use leptos::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

#[component]
pub fn CustomSelect(
    options: Vec<SelectOption>,
    value: Signal<String>,
    #[prop(into)] on_change: Callback<String>,
    #[prop(optional, into)] min_width: Option<String>,
) -> impl IntoView {
    let (open, set_open) = create_signal(false);
    let opts_stored = store_value(options);

    let wrapper_style = min_width
        .map(|mw| format!("min-width: {mw};"))
        .unwrap_or_default();

    view! {
        <div class="custom-select" style=wrapper_style>
            <button
                type="button"
                class="custom-select-trigger"
                on:click=move |_| set_open.update(|v| *v = !*v)
            >
                <span class="custom-select-label">
                    {move || {
                        let cur = value.get();
                        opts_stored.with_value(|all| {
                            all.iter()
                                .find(|o| o.value == cur)
                                .or_else(|| all.first())
                                .map(|o| o.label.clone())
                                .unwrap_or_default()
                        })
                    }}
                </span>
                <span class=move || if open.get() { "custom-select-chevron open" } else { "custom-select-chevron" }>
                    "▾"
                </span>
            </button>

            {move || {
                if !open.get() {
                    return ().into_view();
                }
                let cur = value.get();
                view! {
                    <>
                        <div
                            class="custom-select-backdrop"
                            on:click=move |_| set_open.set(false)
                        ></div>
                        <div class="custom-select-menu">
                            {opts_stored.with_value(|all| {
                                all.iter()
                                    .map(|opt| {
                                        let is_sel = opt.value == cur;
                                        let val = opt.value.clone();
                                        let lbl = opt.label.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class=if is_sel { "custom-select-option selected" } else { "custom-select-option" }
                                                on:click=move |_| {
                                                    on_change.call(val.clone());
                                                    set_open.set(false);
                                                }
                                            >
                                                {lbl}
                                            </button>
                                        }
                                    })
                                    .collect_view()
                            })}
                        </div>
                    </>
                }.into_view()
            }}
        </div>
    }
}
