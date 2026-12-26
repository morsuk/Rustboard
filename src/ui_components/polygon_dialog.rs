//! The polygon generator modal.

use leptos::prelude::*;

use crate::i18n::t;

use crate::app::{commands, ApplicationContext, Dialog};
use crate::core::color::Color;
use crate::core::style::{DashStyle, FillPattern};
use crate::math::vector2::Vector2;
use crate::ui_components::fields::dash_buttons;
use crate::whiteboard::objects::polygon::{
    auto_label, generate, sanitize_label, CircleMode, PolygonSpec, MAX_SIDES, MIN_SIDES,
};

// ---------------------------------------------------------------- small form helpers

pub fn flag_row(
    label: &'static str,
    checked: impl Fn() -> bool + Send + Sync + 'static,
    on_toggle: impl Fn(bool) + 'static,
    disabled: impl Fn() -> bool + Send + Sync + 'static,
) -> impl IntoView {
    let label = t(label);
    view! {
        <label class="field field-toggle">
            <span class="field-label">{label}</span>
            <input
                type="checkbox"
                class="switch"
                disabled=disabled
                prop:checked=checked
                on:change:target=move |ev| on_toggle(ev.target().checked())
            />
        </label>
    }
}

pub fn slider_row(
    label: &'static str,
    min: f64,
    max: f64,
    unit: &'static str,
    get: impl Fn() -> f64 + Copy + Send + Sync + 'static,
    set: impl Fn(f64) + 'static,
) -> impl IntoView {
    let label = t(label);
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <input
                type="range"
                min=min
                max=max
                step=1
                prop:value=get
                on:input:target=move |ev| {
                    if let Ok(v) = ev.target().value().parse::<f64>() {
                        set(v);
                    }
                }
            />
            <span class="field-value">{move || format!("{}{}", get().round(), unit)}</span>
        </label>
    }
}

pub fn color_row(
    label: &'static str,
    get: impl Fn() -> Color + Copy + Send + Sync + 'static,
    set: impl Fn(Color) + 'static,
) -> impl IntoView {
    let label = t(label);
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <input
                type="color"
                prop:value=move || get().to_hex_rgb()
                on:input:target=move |ev| {
                    if let Ok(color) = Color::hex(&ev.target().value()) {
                        set(color);
                    }
                }
            />
            <span class="field-value">{move || get().to_hex_rgb().to_uppercase()}</span>
        </label>
    }
}

fn random_seed() -> u32 {
    (js_sys::Math::random() * 1_000_000_000.0) as u32
}

// ---------------------------------------------------------------- live preview

fn dash_attr(dash: DashStyle, width: f32) -> String {
    let pattern = dash.pattern(width);
    if pattern.is_empty() {
        "none".to_string()
    } else {
        pattern.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(",")
    }
}

fn preview(spec: &PolygonSpec, style: &crate::core::style::ObjectStyle) -> AnyView {
    const BOX: f32 = 240.0;
    let geometry = generate(spec);
    let scale = (BOX - 90.0) / geometry.aspect.x.max(geometry.aspect.y);
    let (w, h) = (geometry.aspect.x * scale, geometry.aspect.y * scale);
    let (ox, oy) = ((BOX - w) / 2.0, (BOX - h) / 2.0);
    let to_box = |u: Vector2| Vector2::new(ox + u.x * w, oy + u.y * h);

    let points: Vec<Vector2> = geometry.points.iter().map(|p| to_box(*p)).collect();
    let n = points.len();
    let width = style.width.clamp(1.0, 5.0);
    let centroid = points.iter().fold(Vector2::ZERO, |a, p| a + *p) / n as f32;

    let polygon_points = points.iter().map(|p| format!("{:.1},{:.1}", p.x, p.y)).collect::<Vec<_>>().join(" ");
    let fill = match (style.fill, style.fill_pattern) {
        (None, _) => "none".to_string(),
        (Some(c), FillPattern::Solid) => c.to_hex_rgb(),
        (Some(_), _) => "url(#poly-hatch)".to_string(),
    };
    let hatch_color = style.fill.map(|c| c.to_hex_rgb()).unwrap_or_default();
    let cross = style.fill_pattern == FillPattern::Cross;
    let gap = (style.hatch_gap * scale / 60.0).clamp(4.0, 24.0);

    let circles: Vec<AnyView> = [
        (spec.circle.has_circumscribed(), geometry.circumcircle),
        (spec.circle.has_inscribed(), geometry.incircle),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, e)| {
        let c = to_box(e.center);
        view! {
            <ellipse
                cx=c.x
                cy=c.y
                rx={e.radius.x * w}
                ry={e.radius.y * h}
                fill="none"
                stroke=spec.circle_color.to_hex_rgb()
                stroke-width=1.5
                stroke-dasharray=dash_attr(spec.circle_dash, 1.5)
                stroke-linecap="round"
            />
        }
        .into_any()
    })
    .collect();

    let edges: Vec<AnyView> = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            let edge = spec.edges.get(i).copied().unwrap_or_default();
            view! {
                <line
                    x1=a.x
                    y1=a.y
                    x2=b.x
                    y2=b.y
                    stroke=edge.color.to_hex_rgb()
                    stroke-width=width
                    stroke-dasharray=dash_attr(edge.dash, width)
                    stroke-linecap="round"
                />
            }
            .into_any()
        })
        .collect();

    let labels: Vec<AnyView> = if spec.show_labels {
        points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let at = *p + (*p - centroid).normalized() * 16.0;
                view! {
                    <text x=at.x y=at.y text-anchor="middle" dominant-baseline="central" class="poly-label">
                        {spec.vertex_label(i)}
                    </text>
                }
                .into_any()
            })
            .collect()
    } else {
        Vec::new()
    };

    view! {
        <svg class="poly-svg" viewBox="0 0 240 240">
            <defs>
                <pattern id="poly-hatch" width=gap height=gap patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
                    <line x1="0" y1="0" x2="0" y2=gap stroke=hatch_color.clone() stroke-width="1.2"/>
                    {cross.then(|| view! { <line x1="0" y1="0" x2=gap y2="0" stroke=hatch_color.clone() stroke-width="1.2"/> })}
                </pattern>
            </defs>
            <polygon points=polygon_points fill=fill stroke="none"/>
            {circles.into_iter().collect_view()}
            {edges.into_iter().collect_view()}
            {labels.into_iter().collect_view()}
        </svg>
    }
    .into_any()
}

// ---------------------------------------------------------------- the dialog body

#[component]
pub fn PolygonDialog() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    let spec = state.polygon_spec;
    let style = state.polygon_style;

    // Rows are rebuilt only when the side count changes, so typing in a label keeps focus.
    let sides = Memo::new(move |_| spec.get().sides);

    let side_rows = move || {
        (0..sides.get())
            .map(|i| {
                view! {
                    <div class="poly-row">
                        <input
                            class="poly-label-input"
                            type="text"
                            maxlength="8"
                            placeholder=auto_label(i)
                            prop:value=move || spec.get().labels.get(i).cloned().unwrap_or_default()
                            on:input:target=move |ev| {
                                let text = sanitize_label(&ev.target().value());
                                spec.update(|s| {
                                    if let Some(slot) = s.labels.get_mut(i) {
                                        *slot = text;
                                    }
                                });
                            }
                        />
                        <span class="poly-side">{move || spec.get().side_name(i)}</span>
                        <input
                            type="color"
                            prop:value=move || {
                                spec.get().edges.get(i).map(|e| e.color).unwrap_or(Color::BLACK).to_hex_rgb()
                            }
                            on:input:target=move |ev| {
                                if let Ok(color) = Color::hex(&ev.target().value()) {
                                    spec.update(|s| {
                                        if let Some(edge) = s.edges.get_mut(i) {
                                            edge.color = color;
                                        }
                                    });
                                }
                            }
                        />
                        <select
                            class="poly-select"
                            on:change:target=move |ev| {
                                let dash = DashStyle::from_id(&ev.target().value());
                                spec.update(|s| {
                                    if let Some(edge) = s.edges.get_mut(i) {
                                        edge.dash = dash;
                                    }
                                });
                            }
                        >
                            {DashStyle::ALL
                                .iter()
                                .map(|d| {
                                    let d = *d;
                                    view! {
                                        <option
                                            value=d.id()
                                            selected=move || spec.get().edges.get(i).map(|e| e.dash) == Some(d)
                                        >
                                            {t(d.label())}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                    </div>
                }
            })
            .collect_view()
    };

    let circle_buttons = CircleMode::ALL
        .iter()
        .map(|mode| {
            let mode = *mode;
            view! {
                <button
                    class="seg-btn"
                    class:active=move || spec.get().circle == mode
                    on:click=move |_| spec.update(|s| s.circle = mode)
                >
                    {t(mode.label())}
                </button>
            }
        })
        .collect_view();

    view! {
        <div class="poly">
            <div class="poly-left">
                <div class="poly-preview">{move || preview(&spec.get(), &style.get())}</div>
                <button
                    class="action-btn"
                    hidden=move || spec.get().regular
                    on:click=move |_| spec.update(|s| s.seed = random_seed())
                >
                    {t("Randomize shape")}
                </button>
            </div>

            <div class="poly-options">
                <div class="poly-section">{t("Shape")}</div>
                {slider_row(
                    "Sides",
                    MIN_SIDES as f64,
                    MAX_SIDES as f64,
                    "",
                    move || spec.get().sides as f64,
                    move |v| spec.update(|s| s.set_sides(v as usize)),
                )}
                {flag_row(
                    "Regular polygon",
                    move || spec.get().regular,
                    move |on| {
                        spec.update(|s| {
                            s.regular = on;
                            if on {
                                s.right_angle = false;
                            }
                        })
                    },
                    || false,
                )}
                {flag_row(
                    "Right angle at A",
                    move || spec.get().right_angle && !spec.get().regular,
                    move |on| {
                        spec.update(|s| {
                            s.right_angle = on;
                            if on {
                                s.regular = false;
                            }
                        })
                    },
                    || false,
                )}
                <p class="panel-note" hidden=move || spec.get().sides != 4 || !spec.get().regular>
                    {t("A regular quadrilateral is a square, so it already has right angles.")}
                </p>

                <div class="poly-section">{t("Circles")}</div>
                <div class="segmented poly-seg">{circle_buttons}</div>
                <div class="panel-stack" hidden=move || spec.get().circle == CircleMode::None>
                    {color_row(
                        "Color",
                        move || spec.get().circle_color,
                        move |c| spec.update(|s| s.circle_color = c),
                    )}
                    <div class="field field-seg">
                        <span class="field-label">{t("Style")}</span>
                        <div class="segmented">
                            {dash_buttons(
                                move || spec.get().circle_dash,
                                move |d| spec.update(|s| s.circle_dash = d),
                            )}
                        </div>
                    </div>
                </div>

                <div class="poly-section">{t("Look")}</div>
                {slider_row(
                    "Width",
                    1.0,
                    16.0,
                    " px",
                    move || style.get().width as f64,
                    move |v| style.update(|st| st.width = v as f32),
                )}
                {flag_row(
                    "Fill",
                    move || style.get().fill.is_some(),
                    move |on| {
                        style.update(|st| {
                            st.fill = if on {
                                Some(st.fill.unwrap_or(crate::core::style::DEFAULT_FILL))
                            } else {
                                None
                            }
                        })
                    },
                    || false,
                )}
                <div class="panel-stack" hidden=move || style.get().fill.is_none()>
                    {color_row(
                        "Fill color",
                        move || style.get().fill.unwrap_or(crate::core::style::DEFAULT_FILL),
                        move |c| style.update(|st| st.fill = Some(c)),
                    )}
                    <div class="field field-seg">
                        <span class="field-label">{t("Pattern")}</span>
                        <div class="segmented">
                            {FillPattern::ALL
                                .iter()
                                .map(|p| {
                                    let p = *p;
                                    view! {
                                        <button
                                            class="seg-btn"
                                            class:active=move || style.get().fill_pattern == p
                                            on:click=move |_| style.update(|st| st.fill_pattern = p)
                                        >
                                            {t(p.label())}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                    <div hidden=move || style.get().fill_pattern == FillPattern::Solid>
                        {slider_row(
                            "Hatch gap",
                            3.0,
                            40.0,
                            " px",
                            move || style.get().hatch_gap as f64,
                            move |v| style.update(|st| st.hatch_gap = v as f32),
                        )}
                    </div>
                </div>

                <div class="poly-section">{t("Vertices and sides")}</div>
                {flag_row(
                    "Show vertex labels",
                    move || spec.get().show_labels,
                    move |on| spec.update(|s| s.show_labels = on),
                    || false,
                )}
                <p class="panel-note">
                    {t("Leave a label empty for automatic letters. Each side has its own color and style.")}
                </p>
                <div class="poly-table">
                    <div class="poly-row poly-head">
                        <span>{t("Vertex")}</span>
                        <span>{t("Side")}</span>
                        <span>{t("Color")}</span>
                        <span>{t("Style")}</span>
                    </div>
                    {side_rows}
                </div>
                <div class="button-row">
                    <button
                        class="action-btn"
                        on:click=move |_| {
                            spec.update(|s| {
                                if let Some(first) = s.edges.first().copied() {
                                    for edge in &mut s.edges {
                                        *edge = first;
                                    }
                                }
                            })
                        }
                    >
                        {t("Copy first side to all")}
                    </button>
                </div>
            </div>
        </div>

        <div class="dialog-actions">
            <button class="action-btn" on:click=move |_| state.dialog.set(None)>{t("Cancel")}</button>
            <button class="action-btn primary" on:click=move |_| commands::create_polygon(&app)>
                {move || if state.polygon_editing.get() { t("Update polygon") } else { t("Create polygon") }}
            </button>
        </div>
    }
}

/// Re-exported so `DialogHost` can tell which dialogs are wide.
pub fn is_wide(dialog: Dialog) -> bool {
    dialog == Dialog::Polygon
}
