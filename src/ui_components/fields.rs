use leptos::prelude::*;

use crate::i18n::t;

use crate::core::color::Color;

#[component]
pub fn SliderField(
    #[prop(into)] label: String,
    value: RwSignal<f64>,
    min: f64,
    max: f64,
    #[prop(default = 1.0)] step: f64,
    #[prop(into, default = String::new())] unit: String,
) -> impl IntoView {
    let label = t(&label);
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <input
                type="range"
                min=min
                max=max
                step=step
                prop:value=move || value.get()
                on:input:target=move |ev| {
                    if let Ok(v) = ev.target().value().parse::<f64>() {
                        value.set(v);
                    }
                }
            />
            <span class="field-value">{move || format!("{}{}", value.get().round(), unit)}</span>
        </label>
    }
}

#[component]
pub fn ColorField(#[prop(into)] label: String, value: RwSignal<Color>) -> impl IntoView {
    let label = t(&label);
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <input
                type="color"
                prop:value=move || value.get().to_hex_rgb()
                on:input:target=move |ev| {
                    if let Ok(parsed) = Color::hex(&ev.target().value()) {
                        value.update(|current| *current = parsed.with_alpha(current.a));
                    }
                }
            />
            <span class="field-value">{move || value.get().to_hex_rgb().to_uppercase()}</span>
        </label>
    }
}

#[component]
pub fn ToggleField(#[prop(into)] label: String, value: RwSignal<bool>) -> impl IntoView {
    let label = t(&label);
    view! {
        <label class="field field-toggle">
            <span class="field-label">{label}</span>
            <input
                type="checkbox"
                class="switch"
                prop:checked=move || value.get()
                on:change:target=move |ev| value.set(ev.target().checked())
            />
        </label>
    }
}

#[component]
pub fn SelectField(
    #[prop(into)] label: String,
    value: RwSignal<String>,
    options: Vec<(&'static str, &'static str)>,
) -> impl IntoView {
    let label = t(&label);
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <select on:change:target=move |ev| value.set(ev.target().value())>
                {options
                    .into_iter()
                    .map(|(id, text)| {
                        view! { <option value=id selected=move || value.get() == id>{text}</option> }
                    })
                    .collect_view()}
            </select>
        </label>
    }
}

// ====================================================================
// Controls bound to the *current selection* (edit objects after drawing)
// ====================================================================

use crate::app::{commands, ApplicationContext};
use crate::core::style::{DashStyle, FillPattern, StyleProp, PALETTE};

/// Slider editing a numeric property of every selected object.
#[component]
pub fn SelSlider(
    #[prop(into)] label: String,
    target: StyleProp,
    min: f64,
    max: f64,
    #[prop(into, default = String::new())] unit: String,
) -> impl IntoView {
    let label = t(&label);
    let app = expect_context::<ApplicationContext>();
    let value = move || target.read_number(&app.state.selection.get().style);
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <input
                type="range"
                min=min
                max=max
                step=1
                prop:value=value
                on:input:target=move |ev| {
                    if let Ok(v) = ev.target().value().parse::<f64>() {
                        commands::edit_style(&app, move |s| target.write_number(s, v));
                    }
                }
                on:change=move |_| commands::end_edit(&app)
            />
            <span class="field-value">{move || format!("{}{}", value().round(), unit)}</span>
        </label>
    }
}

/// Colour picker (stroke colour or fill colour) for the selection.
#[component]
pub fn SelColor(#[prop(into)] label: String, target: StyleProp) -> impl IntoView {
    let label = t(&label);
    let app = expect_context::<ApplicationContext>();
    let current = move || target.read_color(&app.state.selection.get().style);
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <input
                type="color"
                prop:value=move || current().to_hex_rgb()
                on:input:target=move |ev| {
                    if let Ok(parsed) = Color::hex(&ev.target().value()) {
                        commands::edit_style(&app, move |s| target.write_color(s, parsed));
                    }
                }
                on:change=move |_| commands::end_edit(&app)
            />
            <span class="field-value">{move || current().to_hex_rgb().to_uppercase()}</span>
        </label>
    }
}

/// Fill on/off for the selection.
#[component]
pub fn SelFillToggle(#[prop(into)] label: String) -> impl IntoView {
    let label = t(&label);
    let app = expect_context::<ApplicationContext>();
    view! {
        <label class="field field-toggle">
            <span class="field-label">{label}</span>
            <input
                type="checkbox"
                class="switch"
                prop:checked=move || app.state.selection.get().style.fill.is_some()
                on:change:target=move |ev| {
                    let on = ev.target().checked();
                    commands::edit_style(&app, move |s| {
                        s.fill = if on { Some(StyleProp::Fill.read_color(s)) } else { None };
                    });
                    commands::end_edit(&app);
                }
            />
        </label>
    }
}

fn swatch_buttons(apply: impl Fn(Color) + Copy + 'static) -> AnyView {
    PALETTE
        .iter()
        .map(|hex| {
            let color = Color::hex(hex).unwrap_or(Color::BLACK);
            view! {
                <button
                    class="swatch"
                    style=format!("background:{hex}")
                    aria-label=*hex
                    on:click=move |_| apply(color)
                ></button>
            }
        })
        .collect_view()
        .into_any()
}

/// Preset colours that set a tool default colour.
#[component]
pub fn Swatches(value: RwSignal<Color>) -> impl IntoView {
    view! { <div class="swatches">{swatch_buttons(move |c| value.set(c))}</div> }
}

/// Preset colours that recolour the selection.
#[component]
pub fn SelSwatches(target: StyleProp) -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    view! {
        <div class="swatches">
            {swatch_buttons(move |c| {
                commands::edit_style(&app, move |s| target.write_color(s, c));
                commands::end_edit(&app);
            })}
        </div>
    }
}

pub fn dash_buttons(
    current: impl Fn() -> DashStyle + Copy + Send + Sync + 'static,
    pick: impl Fn(DashStyle) + Copy + 'static,
) -> AnyView {
    DashStyle::ALL
        .iter()
        .map(|dash| {
            let dash = *dash;
            view! {
                <button class="seg-btn" class:active=move || current() == dash on:click=move |_| pick(dash)>
                    {t(dash.label())}
                </button>
            }
        })
        .collect_view()
        .into_any()
}

/// Stroke style (solid / dashed / dotted) for new shapes.
#[component]
pub fn DashField(#[prop(into)] label: String, value: RwSignal<DashStyle>) -> impl IntoView {
    let label = t(&label);
    view! {
        <div class="field field-seg">
            <span class="field-label">{label}</span>
            <div class="segmented">{dash_buttons(move || value.get(), move |d| value.set(d))}</div>
        </div>
    }
}

/// Stroke style for the selection.
#[component]
pub fn SelDashField(#[prop(into)] label: String) -> impl IntoView {
    let label = t(&label);
    let app = expect_context::<ApplicationContext>();
    view! {
        <div class="field field-seg">
            <span class="field-label">{label}</span>
            <div class="segmented">
                {dash_buttons(
                    move || app.state.selection.get().style.dash,
                    move |d| {
                        commands::edit_style(&app, move |s| s.dash = d);
                        commands::end_edit(&app);
                    },
                )}
            </div>
        </div>
    }
}

/// A plain button in an inspector panel.
#[component]
pub fn ActionButton(
    #[prop(into)] label: String,
    run: fn(&ApplicationContext),
) -> impl IntoView {
    let label = t(&label);
    let app = expect_context::<ApplicationContext>();
    view! { <button class="action-btn" on:click=move |_| run(&app)>{label}</button> }
}

fn pattern_buttons(
    current: impl Fn() -> FillPattern + Copy + Send + Sync + 'static,
    pick: impl Fn(FillPattern) + Copy + 'static,
) -> AnyView {
    FillPattern::ALL
        .iter()
        .map(|pattern| {
            let pattern = *pattern;
            view! {
                <button class="seg-btn" class:active=move || current() == pattern on:click=move |_| pick(pattern)>
                    {t(pattern.label())}
                </button>
            }
        })
        .collect_view()
        .into_any()
}

/// Fill pattern (solid / hatch / cross-hatch) for new shapes.
#[component]
pub fn PatternField(#[prop(into)] label: String, value: RwSignal<FillPattern>) -> impl IntoView {
    let label = t(&label);
    view! {
        <div class="field field-seg">
            <span class="field-label">{label}</span>
            <div class="segmented">{pattern_buttons(move || value.get(), move |p| value.set(p))}</div>
        </div>
    }
}

/// Fill pattern for the selection.
#[component]
pub fn SelPatternField(#[prop(into)] label: String) -> impl IntoView {
    let label = t(&label);
    let app = expect_context::<ApplicationContext>();
    view! {
        <div class="field field-seg">
            <span class="field-label">{label}</span>
            <div class="segmented">
                {pattern_buttons(
                    move || app.state.selection.get().style.fill_pattern,
                    move |p| {
                        commands::edit_style(&app, move |s| s.fill_pattern = p);
                        commands::end_edit(&app);
                    },
                )}
            </div>
        </div>
    }
}
