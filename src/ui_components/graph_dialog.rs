//! The graph (graphing calculator) modal.

use leptos::prelude::*;

use crate::i18n::t;

use crate::app::{commands, ApplicationContext};
use crate::core::color::Color;
use crate::core::style::ObjectStyle;
use crate::math::vector2::Vector2;
use crate::ui_components::polygon_dialog::{color_row, flag_row, slider_row};
use crate::whiteboard::objects::expr::parse;
use crate::whiteboard::objects::graph::{generate, GraphSpec, TickSide, MAX_FUNCTIONS};

fn function_error(spec: &GraphSpec, index: usize) -> Option<String> {
    let f = spec.functions.get(index)?;
    if !f.enabled || f.expr.trim().is_empty() {
        return None;
    }
    parse(&f.expr).err()
}

fn preview(spec: &GraphSpec, style: &ObjectStyle) -> AnyView {
    const W: f32 = 300.0;
    const H: f32 = 216.0;
    let g = generate(spec);
    let to_box = |u: Vector2| Vector2::new(u.x * W, u.y * H);

    let lines = |items: &[[Vector2; 2]], stroke: &'static str, width: f32| -> AnyView {
        items
            .iter()
            .map(|[a, b]| {
                let (a, b) = (to_box(*a), to_box(*b));
                view! { <line x1=a.x y1=a.y x2=b.x y2=b.y stroke=stroke stroke-width=width/> }
            })
            .collect_view()
            .into_any()
    };

    let curves: Vec<AnyView> = g
        .curves
        .iter()
        .flat_map(|(color, segments)| {
            let stroke = color.to_hex_rgb();
            segments.iter().map(move |segment| {
                let points = segment
                    .iter()
                    .map(|p| {
                        let q = to_box(*p);
                        format!("{:.1},{:.1}", q.x, q.y.clamp(-400.0, 600.0))
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                view! { <polyline points=points fill="none" stroke=stroke.clone() stroke-width="2" stroke-linejoin="round"/> }
                    .into_any()
            })
        })
        .collect();

    let marks: Vec<AnyView> = g
        .marks
        .iter()
        .map(|m| {
            let q = to_box(*m);
            view! { <circle cx=q.x cy=q.y r="3.4" fill="#ffffff" stroke="#222222" stroke-width="1.4"/> }.into_any()
        })
        .collect();

    let ticks: Vec<AnyView> = g
        .ticks
        .iter()
        .map(|(p, text, side)| {
            let q = to_box(*p);
            match side {
                TickSide::Below => view! {
                    <text x=q.x y={q.y + 3.0} text-anchor="middle" dominant-baseline="hanging" class="graph-tick">{text.clone()}</text>
                }
                .into_any(),
                TickSide::Left => view! {
                    <text x={q.x - 4.0} y=q.y text-anchor="end" dominant-baseline="central" class="graph-tick">{text.clone()}</text>
                }
                .into_any(),
            }
        })
        .collect();

    let background = style.fill.map(|c| c.to_hex_rgb()).unwrap_or_else(|| "#ffffff".to_string());
    view! {
        <svg class="poly-svg graph-svg" viewBox="-30 -8 340 236">
            <rect x="0" y="0" width=W height=H fill=background/>
            {lines(&g.grid, "rgba(0,0,0,0.13)", 1.0)}
            {lines(&g.axes, "rgba(0,0,0,0.75)", 1.6)}
            {curves.into_iter().collect_view()}
            {marks.into_iter().collect_view()}
            {ticks.into_iter().collect_view()}
            <rect x="0" y="0" width=W height=H fill="none" stroke=style.color.to_hex_rgb() stroke-width="1.5"/>
        </svg>
    }
    .into_any()
}

/// A number box that applies its value when the field loses focus / Enter is pressed.
fn number_row(
    label: &'static str,
    get: impl Fn() -> f32 + Send + Sync + 'static,
    set: impl Fn(f32) + 'static,
) -> impl IntoView {
    let label = t(label);
    view! {
        <label class="field field-seg">
            <span class="field-label">{label}</span>
            <input
                class="poly-label-input"
                type="number"
                step="any"
                prop:value=move || get().to_string()
                on:change:target=move |ev| {
                    if let Ok(v) = ev.target().value().parse::<f32>() {
                        set(v);
                    }
                }
            />
        </label>
    }
}

#[component]
pub fn GraphDialog() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    let spec = state.graph_spec;
    let style = state.graph_style;

    let function_rows = (0..MAX_FUNCTIONS)
        .map(|i| {
            view! {
                <div class="graph-fn">
                    <input
                        type="checkbox"
                        class="switch"
                        prop:checked=move || spec.get().functions.get(i).map(|f| f.enabled).unwrap_or(false)
                        on:change:target=move |ev| {
                            let on = ev.target().checked();
                            spec.update(|s| {
                                if let Some(f) = s.functions.get_mut(i) {
                                    f.enabled = on;
                                }
                            });
                        }
                    />
                    <input
                        type="color"
                        prop:value=move || {
                            spec.get().functions.get(i).map(|f| f.color).unwrap_or(Color::BLACK).to_hex_rgb()
                        }
                        on:input:target=move |ev| {
                            if let Ok(color) = Color::hex(&ev.target().value()) {
                                spec.update(|s| {
                                    if let Some(f) = s.functions.get_mut(i) {
                                        f.color = color;
                                    }
                                });
                            }
                        }
                    />
                    <input
                        class="poly-label-input graph-expr"
                        type="text"
                        placeholder=format!("y = f{}(x)", i + 1)
                        prop:value=move || spec.get().functions.get(i).map(|f| f.expr.clone()).unwrap_or_default()
                        on:input:target=move |ev| {
                            let text = GraphSpec::sanitize_expr(&ev.target().value());
                            spec.update(|s| {
                                if let Some(f) = s.functions.get_mut(i) {
                                    f.expr = text;
                                    if !f.expr.trim().is_empty() {
                                        f.enabled = true;
                                    }
                                }
                            });
                        }
                    />
                </div>
                <div class="field-error" hidden=move || function_error(&spec.get(), i).is_none()>
                    {move || function_error(&spec.get(), i).unwrap_or_default()}
                </div>
            }
        })
        .collect_view();

    let set_range = move |x0: f32, x1: f32, y0: f32, y1: f32| {
        spec.update(|s| {
            s.x_min = x0;
            s.x_max = x1;
            s.y_min = y0;
            s.y_max = y1;
            s.auto_y = false;
        })
    };

    view! {
        <div class="poly">
            <div class="poly-left graph-left">
                <div class="poly-preview">{move || preview(&spec.get(), &style.get())}</div>
                <p class="panel-note">
                    {t("Operators + - * / ^, functions sin cos tan asin acos atan sqrt abs ln log exp floor ceil, constants pi and e.")}
                </p>
            </div>

            <div class="poly-options">
                <div class="poly-section">{t("Functions")}</div>
                <div class="graph-fns">{function_rows}</div>

                <div class="poly-section">{t("Range")}</div>
                {number_row("x min", move || spec.get().x_min, move |v| spec.update(|s| s.x_min = v))}
                {number_row("x max", move || spec.get().x_max, move |v| spec.update(|s| s.x_max = v))}
                {number_row("y min", move || spec.get().y_min, move |v| spec.update(|s| s.y_min = v))}
                {number_row("y max", move || spec.get().y_max, move |v| spec.update(|s| s.y_max = v))}
                <div class="button-row">
                    <button class="action-btn" on:click=move |_| set_range(-10.0, 10.0, -10.0, 10.0)>"±10"</button>
                    <button class="action-btn" on:click=move |_| set_range(-5.0, 5.0, -5.0, 5.0)>"±5"</button>
                    <button class="action-btn" on:click=move |_| set_range(-6.3, 6.3, -2.0, 2.0)>{t("Trig")}</button>
                </div>
                {flag_row(
                    "Fit y range to curves",
                    move || spec.get().auto_y,
                    move |on| spec.update(|s| s.auto_y = on),
                    || false,
                )}

                <div class="poly-section">{t("Display")}</div>
                {flag_row("Grid", move || spec.get().show_grid, move |on| spec.update(|s| s.show_grid = on), || false)}
                {flag_row("Axes", move || spec.get().show_axes, move |on| spec.update(|s| s.show_axes = on), || false)}
                {flag_row(
                    "Numbers on axes",
                    move || spec.get().show_numbers,
                    move |on| spec.update(|s| s.show_numbers = on),
                    || false,
                )}
                {flag_row(
                    "Mark roots and intersections",
                    move || spec.get().show_points,
                    move |on| spec.update(|s| s.show_points = on),
                    || false,
                )}
                {color_row("Border color", move || style.get().color, move |c| style.update(|st| st.color = c))}
                {slider_row(
                    "Border",
                    0.0,
                    8.0,
                    " px",
                    move || style.get().width as f64,
                    move |v| style.update(|st| st.width = v as f32),
                )}
                {flag_row(
                    "Tinted background",
                    move || style.get().fill.is_some(),
                    move |on| {
                        style.update(|st| {
                            st.fill = if on { Some(Color::rgb(0xf4, 0xf6, 0xfb)) } else { None }
                        })
                    },
                    || false,
                )}
            </div>
        </div>

        <div class="dialog-actions">
            <button class="action-btn" on:click=move |_| state.dialog.set(None)>{t("Cancel")}</button>
            <button class="action-btn primary" on:click=move |_| commands::create_graph(&app)>
                {move || if state.graph_editing.get() { t("Update graph") } else { t("Create graph") }}
            </button>
        </div>
    }
}

pub fn is_wide(dialog: crate::app::Dialog) -> bool {
    matches!(dialog, crate::app::Dialog::Graph)
}
