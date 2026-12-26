//! The 3D shape generator modal.

use leptos::prelude::*;

use crate::i18n::t;

use crate::app::{commands, ApplicationContext, Dialog};
use crate::core::style::{DashStyle, FillPattern, ObjectStyle};
use crate::math::vector2::Vector2;
use crate::ui_components::fields::dash_buttons;
use crate::ui_components::polygon_dialog::{color_row, flag_row, slider_row};
use crate::whiteboard::objects::polygon::{auto_label, sanitize_label};
use crate::whiteboard::objects::solid::{generate, SolidKind, SolidSpec, MAX_SIDES, MIN_SIDES};

fn dash_attr(dash: DashStyle, width: f32) -> String {
    let pattern = dash.pattern(width);
    if pattern.is_empty() {
        "none".to_string()
    } else {
        pattern.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(",")
    }
}

fn polyline(points: &[Vector2], to_box: &impl Fn(Vector2) -> Vector2) -> String {
    points
        .iter()
        .map(|p| {
            let q = to_box(*p);
            format!("{:.1},{:.1}", q.x, q.y)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn preview(spec: &SolidSpec, style: &ObjectStyle) -> AnyView {
    const BOX: f32 = 240.0;
    let g = generate(spec);
    let scale = (BOX - 90.0) / g.aspect.x.max(g.aspect.y);
    let (w, h) = (g.aspect.x * scale, g.aspect.y * scale);
    let (ox, oy) = ((BOX - w) / 2.0, (BOX - h) / 2.0);
    let to_box = move |u: Vector2| Vector2::new(ox + u.x * w, oy + u.y * h);

    let line_width = style.width.clamp(1.0, 4.0);
    let color = style.color.to_hex_rgb();
    let fill = match (style.fill, style.fill_pattern) {
        (None, _) => "none".to_string(),
        (Some(c), FillPattern::Solid) => c.to_hex_rgb(),
        (Some(_), _) => "url(#solid-hatch)".to_string(),
    };
    let hatch_color = style.fill.map(|c| c.to_hex_rgb()).unwrap_or_default();
    let cross = style.fill_pattern == FillPattern::Cross;
    let gap = (style.hatch_gap * scale / 60.0).clamp(4.0, 24.0);

    let fills: Vec<AnyView> = g
        .fills
        .iter()
        .map(|f| view! { <polygon points=polyline(f, &to_box) fill=fill.clone() stroke="none"/> }.into_any())
        .collect();
    let hidden: Vec<AnyView> = if spec.show_hidden {
        g.hidden
            .iter()
            .map(|l| {
                view! {
                    <polyline
                        points=polyline(l, &to_box)
                        fill="none"
                        stroke=color.clone()
                        stroke-width=line_width
                        stroke-opacity=spec.hidden_opacity
                        stroke-dasharray=dash_attr(spec.hidden_dash, line_width)
                        stroke-linecap="round"
                    />
                }
                .into_any()
            })
            .collect()
    } else {
        Vec::new()
    };
    let helpers: Vec<AnyView> = g
        .helpers
        .iter()
        .map(|l| {
            view! {
                <polyline
                    points=polyline(l, &to_box)
                    fill="none"
                    stroke=color.clone()
                    stroke-width=line_width
                    stroke-opacity="0.8"
                    stroke-dasharray=dash_attr(DashStyle::Dashed, line_width)
                />
            }
            .into_any()
        })
        .collect();
    let visible: Vec<AnyView> = g
        .visible
        .iter()
        .map(|l| {
            view! {
                <polyline
                    points=polyline(l, &to_box)
                    fill="none"
                    stroke=color.clone()
                    stroke-width=line_width
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />
            }
            .into_any()
        })
        .collect();
    let labels: Vec<AnyView> = if spec.show_labels {
        g.label_points
            .iter()
            .enumerate()
            .take(spec.label_count())
            .map(|(i, (p, d))| {
                let at = to_box(*p) + *d * 16.0;
                view! {
                    <text x=at.x y=at.y text-anchor="middle" dominant-baseline="central" class="poly-label">
                        {spec.label(i)}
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
                <pattern id="solid-hatch" width=gap height=gap patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
                    <line x1="0" y1="0" x2="0" y2=gap stroke=hatch_color.clone() stroke-width="1.2"/>
                    {cross.then(|| view! { <line x1="0" y1="0" x2=gap y2="0" stroke=hatch_color.clone() stroke-width="1.2"/> })}
                </pattern>
            </defs>
            {fills.into_iter().collect_view()}
            {hidden.into_iter().collect_view()}
            {helpers.into_iter().collect_view()}
            {visible.into_iter().collect_view()}
            {labels.into_iter().collect_view()}
        </svg>
    }
    .into_any()
}

#[component]
pub fn SolidDialog() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    let spec = state.solid_spec;
    let style = state.solid_style;

    // Label rows are rebuilt only when their number changes.
    let label_count = Memo::new(move |_| spec.get().label_count());

    let kind_buttons = SolidKind::ALL
        .iter()
        .map(|kind| {
            let kind = *kind;
            view! {
                <button
                    class="seg-btn kind-btn"
                    class:active=move || spec.get().kind == kind
                    on:click=move |_| spec.update(|s| s.kind = kind)
                >
                    {t(kind.label())}
                </button>
            }
        })
        .collect_view();

    let label_rows = move || {
        (0..label_count.get())
            .map(|i| {
                view! {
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
                }
            })
            .collect_view()
    };

    view! {
        <div class="poly">
            <div class="poly-left">
                <div class="poly-preview">{move || preview(&spec.get(), &style.get())}</div>
            </div>

            <div class="poly-options">
                <div class="poly-section">{t("Solid")}</div>
                <div class="kind-grid">{kind_buttons}</div>

                <div hidden=move || !spec.get().kind.uses_sides()>
                    {slider_row(
                        "Base sides",
                        MIN_SIDES as f64,
                        MAX_SIDES as f64,
                        "",
                        move || spec.get().sides as f64,
                        move |v| spec.update(|s| s.sides = v as usize),
                    )}
                </div>
                <div hidden=move || !(spec.get().kind.uses_height() || spec.get().kind.uses_box_size())>
                    {slider_row(
                        "Height",
                        2.0,
                        40.0,
                        "/10",
                        move || (spec.get().height * 10.0) as f64,
                        move |v| spec.update(|s| s.height = v as f32 / 10.0),
                    )}
                </div>
                <div class="panel-stack" hidden=move || !spec.get().kind.uses_box_size()>
                    {slider_row(
                        "Width",
                        2.0,
                        40.0,
                        "/10",
                        move || (spec.get().width * 10.0) as f64,
                        move |v| spec.update(|s| s.width = v as f32 / 10.0),
                    )}
                    {slider_row(
                        "Depth",
                        2.0,
                        40.0,
                        "/10",
                        move || (spec.get().depth * 10.0) as f64,
                        move |v| spec.update(|s| s.depth = v as f32 / 10.0),
                    )}
                </div>

                <div class="poly-section">{t("View")}</div>
                {slider_row(
                    "Rotate",
                    -180.0,
                    180.0,
                    "°",
                    move || spec.get().yaw as f64,
                    move |v| spec.update(|s| s.yaw = v as f32),
                )}
                {slider_row(
                    "Tilt",
                    -85.0,
                    85.0,
                    "°",
                    move || spec.get().pitch as f64,
                    move |v| spec.update(|s| s.pitch = v as f32),
                )}

                <div class="poly-section">{t("Hidden edges")}</div>
                {flag_row(
                    "Show hidden edges",
                    move || spec.get().show_hidden,
                    move |on| spec.update(|s| s.show_hidden = on),
                    || false,
                )}
                <div class="panel-stack" hidden=move || !spec.get().show_hidden>
                    {slider_row(
                        "Opacity",
                        10.0,
                        90.0,
                        "%",
                        move || (spec.get().hidden_opacity * 100.0) as f64,
                        move |v| spec.update(|s| s.hidden_opacity = v as f32 / 100.0),
                    )}
                    <div class="field field-seg">
                        <span class="field-label">{t("Style")}</span>
                        <div class="segmented">
                            {dash_buttons(
                                move || spec.get().hidden_dash,
                                move |d| spec.update(|s| s.hidden_dash = d),
                            )}
                        </div>
                    </div>
                </div>
                <div hidden=move || !spec.get().kind.has_height_line()>
                    {flag_row(
                        "Show height line",
                        move || spec.get().show_height,
                        move |on| spec.update(|s| s.show_height = on),
                        || false,
                    )}
                </div>

                <div class="poly-section">{t("Look")}</div>
                {color_row(
                    "Line color",
                    move || style.get().color,
                    move |c| style.update(|st| st.color = c),
                )}
                {slider_row(
                    "Width",
                    1.0,
                    12.0,
                    " px",
                    move || style.get().width as f64,
                    move |v| style.update(|st| st.width = v as f32),
                )}
                {flag_row(
                    "Fill faces",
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

                <div class="poly-section">{t("Vertex labels")}</div>
                {flag_row(
                    "Show labels",
                    move || spec.get().show_labels,
                    move |on| spec.update(|s| s.show_labels = on),
                    || false,
                )}
                <p class="panel-note">{t("Leave a label empty for automatic letters.")}</p>
                <div class="label-grid">{label_rows}</div>
            </div>
        </div>

        <div class="dialog-actions">
            <button class="action-btn" on:click=move |_| state.dialog.set(None)>{t("Cancel")}</button>
            <button class="action-btn primary" on:click=move |_| commands::create_solid(&app)>
                {move || if state.solid_editing.get() { t("Update shape") } else { t("Create shape") }}
            </button>
        </div>
    }
}

pub fn is_wide(dialog: Dialog) -> bool {
    matches!(dialog, Dialog::Solid)
}
