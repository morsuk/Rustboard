//! Text / sticky note dialog.

use leptos::html;
use leptos::prelude::*;

use crate::app::{commands, ApplicationContext};
use crate::i18n::t;
use crate::ui_components::polygon_dialog::{color_row, flag_row, slider_row};
use crate::whiteboard::objects::text::{FontFamily, TextAlign};

#[component]
pub fn TextDialog() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    let spec = state.text_spec;
    let style = state.text_style;

    // Start typing right away.
    let input = NodeRef::<html::Textarea>::new();
    Effect::new(move |_| {
        if let Some(element) = input.get() {
            let _ = element.focus();
        }
    });

    let font_buttons = FontFamily::ALL
        .iter()
        .map(|font| {
            let font = *font;
            view! {
                <button
                    class="seg-btn"
                    class:active=move || spec.get().font == font
                    on:click=move |_| spec.update(|s| s.font = font)
                >
                    {t(font.label())}
                </button>
            }
        })
        .collect_view();

    let align_buttons = TextAlign::ALL
        .iter()
        .map(|align| {
            let align = *align;
            view! {
                <button
                    class="seg-btn"
                    class:active=move || spec.get().align == align
                    on:click=move |_| spec.update(|s| s.align = align)
                >
                    {t(align.label())}
                </button>
            }
        })
        .collect_view();

    let preview_style = move || {
        let s = spec.get();
        let st = style.get();
        format!(
            "font:{}; color:{}; background:{}; text-align:{};",
            s.css_font(s.size.min(56.0)),
            st.color.to_hex_rgb(),
            st.fill.map(|c| c.to_hex_rgb()).unwrap_or_else(|| "transparent".to_string()),
            match s.align {
                TextAlign::Left => "left",
                TextAlign::Center => "center",
                TextAlign::Right => "right",
            }
        )
    };

    view! {
        <div class="share">
            <textarea
                class="text-input"
                node_ref=input
                rows="4"
                placeholder=t("Type your text here")
                prop:value=move || spec.get().text
                on:input:target=move |ev| {
                    let text = ev.target().value();
                    spec.update(|s| s.text = text);
                }
            ></textarea>

            <div class="field field-seg">
                <span class="field-label">{t("Font")}</span>
                <div class="segmented">{font_buttons}</div>
            </div>
            <div class="field field-seg">
                <span class="field-label">{t("Align")}</span>
                <div class="segmented">{align_buttons}</div>
            </div>
            {slider_row(
                "Size",
                8.0,
                160.0,
                " px",
                move || spec.get().size as f64,
                move |v| spec.update(|s| s.size = v as f32),
            )}
            {flag_row("Bold", move || spec.get().bold, move |on| spec.update(|s| s.bold = on), || false)}
            {flag_row("Italic", move || spec.get().italic, move |on| spec.update(|s| s.italic = on), || false)}
            {color_row("Text color", move || style.get().color, move |c| style.update(|st| st.color = c))}
            {flag_row(
                "Background",
                move || style.get().fill.is_some(),
                move |on| {
                    style.update(|st| {
                        st.fill = if on { Some(st.fill.unwrap_or(crate::core::color::Color::rgb(0xff, 0xe0, 0x66))) } else { None }
                    })
                },
                || false,
            )}
            <div class="panel-stack" hidden=move || style.get().fill.is_none()>
                {color_row(
                    "Background color",
                    move || style.get().fill.unwrap_or(crate::core::color::Color::rgb(0xff, 0xe0, 0x66)),
                    move |c| style.update(|st| st.fill = Some(c)),
                )}
            </div>

            <div class="text-preview" style=preview_style>
                {move || {
                    let text = spec.get().text;
                    if text.trim().is_empty() { t("Preview") } else { text }
                }}
            </div>
        </div>

        <div class="dialog-actions">
            <button class="action-btn" on:click=move |_| state.dialog.set(None)>{t("Cancel")}</button>
            <button
                class="action-btn primary"
                disabled=move || spec.get().text.trim().is_empty()
                on:click=move |_| commands::create_text(&app)
            >
                {move || if state.text_editing.get() { t("Update text") } else { t("Add text") }}
            </button>
        </div>
    }
}
